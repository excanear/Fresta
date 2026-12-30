//! Ollama: a read-only client, plus starting the copy on this computer.

use std::ffi::OsStr;
use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::time::{Duration, Instant};

use reqwest::{Client, Response, StatusCode, redirect};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use serde_json::{Map, Value, json};
use strix_desktop_core::endpoint::{Endpoint, check_address};
use strix_desktop_core::error::{AppError, ErrorCode, Result};
use strix_desktop_core::model::{Assessment, MIN_CONTEXT_TOKENS, ModelFacts, assess};
use strix_desktop_platform::{installed, process};

const CONNECT_TIMEOUT: Duration = Duration::from_secs(4);
const REQUEST_TIMEOUT: Duration = Duration::from_secs(15);
const START_LIMIT: Duration = Duration::from_secs(60);
/// Reading a large model from a slow disk takes minutes.
const LOAD_LIMIT: Duration = Duration::from_secs(15 * 60);
/// More context means longer work between summaries, but also more memory.
const PREFERRED_CONTEXT: u64 = 131_072;
const MAX_RESPONSE_BYTES: usize = 32 * 1024 * 1024;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Inventory {
    pub version: String,
    pub models: Vec<Assessment>,
}

pub struct Ollama {
    endpoint: Endpoint,
    /// The checked address behind a host name.
    address: Option<SocketAddr>,
    client: Client,
}

#[derive(Deserialize)]
struct Version {
    version: String,
}

#[derive(Deserialize)]
struct Tags {
    #[serde(default)]
    models: Vec<Tag>,
}

#[derive(Deserialize)]
struct Tag {
    name: String,
    #[serde(default)]
    size: u64,
    #[serde(default)]
    remote_host: String,
}

#[derive(Deserialize)]
struct Running {
    #[serde(default)]
    models: Vec<Loaded>,
}

#[derive(Deserialize)]
struct Loaded {
    name: String,
    context_length: Option<u64>,
}

#[derive(Deserialize)]
struct Show {
    #[serde(default)]
    model_info: Map<String, Value>,
    capabilities: Option<Vec<String>>,
    #[serde(default)]
    remote_host: String,
}

impl Ollama {
    /// Resolves the name once and pins the result, so the address that was
    /// checked is the address that gets used.
    pub async fn connect(endpoint: Endpoint) -> Result<Self> {
        let mut builder = Client::builder()
            .no_proxy()
            .redirect(redirect::Policy::none())
            .connect_timeout(CONNECT_TIMEOUT)
            .timeout(REQUEST_TIMEOUT);
        let mut address = None;
        if let Some(domain) = endpoint.domain() {
            let not_found = || {
                AppError::new(
                    ErrorCode::AddressNotFound,
                    format!("Nenhuma máquina chamada {domain} foi encontrada."),
                )
                .hint("Confira o nome ou use o IP da máquina.")
            };
            let lookup = tokio::net::lookup_host((domain, endpoint.port()));
            let addresses: Vec<SocketAddr> = tokio::time::timeout(CONNECT_TIMEOUT, lookup)
                .await
                .map_err(|_| not_found())?
                .map_err(|_| not_found())?
                .collect();
            if addresses.is_empty() {
                return Err(not_found());
            }
            for address in &addresses {
                check_address(address.ip())?;
            }
            address = addresses
                .iter()
                .copied()
                .find(SocketAddr::is_ipv4)
                .or(addresses.first().copied());
            builder = builder.resolve_to_addrs(domain, &addresses);
        }
        let client = builder.build().map_err(|_| {
            AppError::new(
                ErrorCode::Unreachable,
                "Não foi possível preparar a conexão com o Ollama.",
            )
        })?;
        Ok(Self {
            endpoint,
            address,
            client,
        })
    }

    /// Whether an Ollama answers, without listing its models.
    pub async fn responds(&self) -> bool {
        self.get::<Version>("/api/version").await.is_ok()
    }

    /// An address that also works inside WSL, which may not know Windows host
    /// names. HTTPS keeps the name because the certificate depends on it.
    pub fn portable_url(&self) -> String {
        match self.address {
            Some(address) if !self.endpoint.is_https() => format!("http://{address}"),
            _ => self.endpoint.to_string(),
        }
    }

    pub async fn inventory(&self) -> Result<Inventory> {
        let version: Version = self.get("/api/version").await?;
        let tags: Tags = self.get("/api/tags").await?;
        let mut models = Vec::with_capacity(tags.models.len());
        for tag in tags.models {
            match self.describe(&tag).await {
                Ok(assessment) => models.push(assessment),
                // Removed between the two calls.
                Err(error) if error.code == ErrorCode::ModelNotFound => {}
                Err(error) => return Err(error),
            }
        }
        models.sort_by(|a, b| {
            b.usable
                .cmp(&a.usable)
                .then_with(|| a.model.name.cmp(&b.model.name))
        });
        Ok(Inventory {
            version: version.version,
            models,
        })
    }

    /// Fails unless `name` is installed and can run Strix.
    pub async fn require_usable(&self, name: &str) -> Result<Assessment> {
        let tags: Tags = self.get("/api/tags").await?;
        let tag = tags
            .models
            .into_iter()
            .find(|tag| tag.name == name)
            .ok_or_else(model_not_found)?;
        let assessment = self.describe(&tag).await?;
        if assessment.usable {
            Ok(assessment)
        } else {
            Err(AppError::new(
                ErrorCode::ModelUnsuitable,
                "Este modelo não consegue executar o Strix.",
            )
            .hint(assessment.blockers.join(" ")))
        }
    }

    /// Loads the model with room for Strix and returns the context Ollama
    /// actually gave it, which can be less than what was asked.
    pub async fn load(&self, model: &Assessment) -> Result<u64> {
        let name = &model.model.name;
        let most = model.model.context_tokens.unwrap_or(MIN_CONTEXT_TOKENS);
        for context in [PREFERRED_CONTEXT.min(most), MIN_CONTEXT_TOKENS] {
            let request = self
                .client
                .post(self.endpoint.api("/api/generate"))
                .timeout(LOAD_LIMIT)
                .json(&json!({
                    "model": name, "stream": false, "keep_alive": "30m",
                    "options": { "num_ctx": context }
                }));
            let response = request.send().await.map_err(|e| self.transport(&e))?;
            if response.status() == StatusCode::NOT_FOUND {
                return Err(model_not_found());
            }
            if !response.status().is_success() {
                continue;
            }
            self.read_limited(response).await?;
            let running: Running = self.get("/api/ps").await?;
            let given = running
                .models
                .iter()
                .find(|loaded| loaded.name == *name)
                .and_then(|loaded| loaded.context_length);
            if let Some(given) = given.filter(|given| *given >= MIN_CONTEXT_TOKENS) {
                return Ok(given.min(context));
            }
        }
        Err(AppError::new(
            ErrorCode::ModelLoadFailed,
            format!(
                "O Ollama não conseguiu abrir o modelo com {} mil tokens de contexto.",
                MIN_CONTEXT_TOKENS / 1024
            ),
        )
        .hint("Provavelmente falta memória. Feche outros programas, escolha um modelo menor ou use outra máquina."))
    }

    async fn describe(&self, tag: &Tag) -> Result<Assessment> {
        let request = self
            .client
            .post(self.endpoint.api("/api/show"))
            .json(&json!({ "model": tag.name }));
        let show: Show = self.send(request).await?;
        let architecture = show
            .model_info
            .get("general.architecture")
            .and_then(Value::as_str)
            .unwrap_or_default();
        let number = |key: &str| show.model_info.get(key).and_then(Value::as_u64);
        Ok(assess(ModelFacts {
            name: tag.name.clone(),
            size_bytes: tag.size,
            parameters: number("general.parameter_count"),
            context_tokens: number(&format!("{architecture}.context_length")),
            supports_tools: show
                .capabilities
                .as_ref()
                .map(|list| list.iter().any(|item| item == "tools")),
            runs_in_cloud: !tag.remote_host.is_empty() || !show.remote_host.is_empty(),
        }))
    }

    async fn get<T: DeserializeOwned>(&self, path: &'static str) -> Result<T> {
        self.send(self.client.get(self.endpoint.api(path))).await
    }

    async fn send<T: DeserializeOwned>(&self, request: reqwest::RequestBuilder) -> Result<T> {
        let response = request.send().await.map_err(|e| self.transport(&e))?;
        match response.status() {
            StatusCode::OK => {}
            StatusCode::NOT_FOUND => return Err(model_not_found()),
            _ => return Err(unexpected()),
        }
        let body = self.read_limited(response).await?;
        serde_json::from_slice(&body).map_err(|_| unexpected())
    }

    async fn read_limited(&self, mut response: Response) -> Result<Vec<u8>> {
        let mut body = Vec::new();
        while let Some(chunk) = response.chunk().await.map_err(|e| self.transport(&e))? {
            if body.len() + chunk.len() > MAX_RESPONSE_BYTES {
                return Err(unexpected());
            }
            body.extend_from_slice(&chunk);
        }
        Ok(body)
    }

    fn transport(&self, error: &reqwest::Error) -> AppError {
        let hint = if self.endpoint.is_this_computer() {
            "Abra o Ollama neste computador e tente de novo."
        } else {
            "Confirme que a máquina está ligada, que o Ollama aceita conexões da rede e que o firewall dela permite este computador."
        };
        if error.is_timeout() {
            AppError::new(
                ErrorCode::Timeout,
                "O Ollama demorou demais para responder.",
            )
            .hint(hint)
        } else {
            AppError::new(
                ErrorCode::Unreachable,
                format!("O Ollama não respondeu em {}.", self.endpoint),
            )
            .hint(hint)
        }
    }
}

/// Opens the Ollama app unless it already answers, and waits for it. It is told
/// to listen on this computer only, whatever `OLLAMA_HOST` says in Windows.
pub async fn start(endpoint: &Endpoint) -> Result<()> {
    if !endpoint.is_this_computer() {
        return Err(AppError::new(
            ErrorCode::StartFailed,
            "O aplicativo só inicia o Ollama deste computador.",
        ));
    }
    let client = Ollama::connect(endpoint.clone()).await?;
    if client.responds().await {
        return Ok(());
    }
    let app = installed::ollama_app().ok_or_else(|| {
        AppError::new(ErrorCode::NotInstalled, "O Ollama não está instalado.")
            .hint("Esta versão ainda não instala o Ollama.")
    })?;
    let failed = || {
        AppError::new(ErrorCode::StartFailed, "O Ollama não iniciou.")
            .hint("Abra o Ollama pelo Menu Iniciar e verifique de novo.")
    };
    let host = format!("{}:{}", Ipv4Addr::LOCALHOST, endpoint.port());
    process::launch(&app, &[("OLLAMA_HOST", OsStr::new(&host))]).map_err(|_| failed())?;
    let deadline = Instant::now() + START_LIMIT;
    while Instant::now() < deadline {
        if client.responds().await {
            return Ok(());
        }
        tokio::time::sleep(Duration::from_millis(500)).await;
    }
    Err(failed())
}

/// Whether the local Ollama also listens on this computer's network address.
pub async fn is_exposed(port: u16) -> bool {
    match network_address().await {
        Some(ip) => {
            let connection = tokio::net::TcpStream::connect((ip, port));
            matches!(
                tokio::time::timeout(Duration::from_secs(2), connection).await,
                Ok(Ok(_))
            )
        }
        None => false,
    }
}

/// Connecting a UDP socket picks a route and sends nothing.
async fn network_address() -> Option<IpAddr> {
    let socket = tokio::net::UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0))
        .await
        .ok()?;
    socket
        .connect((Ipv4Addr::new(192, 0, 2, 1), 9))
        .await
        .ok()?;
    let ip = socket.local_addr().ok()?.ip();
    (!ip.is_loopback() && !ip.is_unspecified()).then_some(ip)
}

fn unexpected() -> AppError {
    AppError::new(
        ErrorCode::UnexpectedResponse,
        "A máquina respondeu, mas não como um Ollama.",
    )
    .hint("Confira a porta. O padrão do Ollama é 11434.")
}

fn model_not_found() -> AppError {
    AppError::new(
        ErrorCode::ModelNotFound,
        "O modelo não está instalado nesta máquina.",
    )
    .hint("Verifique a conexão de novo para atualizar a lista.")
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::TcpListener;

    /// Minimal HTTP server that answers by path and requested model.
    async fn serve(answer: fn(&str, &str) -> (u16, String)) -> Endpoint {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = listener.local_addr().unwrap().port();
        tokio::spawn(async move {
            while let Ok((mut stream, _)) = listener.accept().await {
                let mut data = Vec::new();
                let mut buffer = [0; 4096];
                loop {
                    let read = stream.read(&mut buffer).await.unwrap();
                    data.extend_from_slice(&buffer[..read]);
                    let text = String::from_utf8_lossy(&data);
                    let Some((head, body)) = text.split_once("\r\n\r\n") else {
                        continue;
                    };
                    let length = head
                        .lines()
                        .filter_map(|line| line.split_once(": "))
                        .find(|(name, _)| name.eq_ignore_ascii_case("content-length"))
                        .map_or(0, |(_, value)| value.parse().unwrap());
                    if body.len() < length {
                        continue;
                    }
                    let path = head.split(' ').nth(1).unwrap();
                    let (status, reply) = answer(path, body);
                    let reply = format!(
                        "HTTP/1.1 {status} X\r\nLocation: /api/elsewhere\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{reply}",
                        reply.len()
                    );
                    stream.write_all(reply.as_bytes()).await.unwrap();
                    break;
                }
            }
        });
        Endpoint::parse(&format!("127.0.0.1:{port}")).unwrap()
    }

    fn ollama(path: &str, body: &str) -> (u16, String) {
        let reply = match path {
            "/api/version" => json!({"version": "0.40.26"}),
            "/api/tags" => json!({"models": [
                {"name": "qwen2.5:3b", "size": 10},
                {"name": "grande:32b", "size": 20},
                {"name": "nuvem:cloud", "remote_host": "https://ollama.com:443"},
                {"name": "sumiu"}
            ]}),
            "/api/show" if body.contains("sumiu") => return (404, "{}".into()),
            "/api/show" if body.contains("qwen2.5") => json!({
                "capabilities": ["completion", "tools"],
                "model_info": {"general.architecture": "qwen2", "qwen2.context_length": 32768,
                    "general.parameter_count": 3_085_938_688_u64}
            }),
            _ => json!({
                "capabilities": ["completion", "tools"],
                "model_info": {"general.architecture": "x", "x.context_length": 131_072,
                    "general.parameter_count": 32_000_000_000_u64}
            }),
        };
        (200, reply.to_string())
    }

    #[tokio::test]
    async fn lists_and_assesses_models() {
        let client = Ollama::connect(serve(ollama).await).await.unwrap();
        let inventory = client.inventory().await.unwrap();
        assert_eq!(inventory.version, "0.40.26");
        let result: Vec<_> = inventory
            .models
            .iter()
            .map(|m| (m.model.name.as_str(), m.usable))
            .collect();
        assert_eq!(
            result,
            [
                ("grande:32b", true),
                ("nuvem:cloud", false),
                ("qwen2.5:3b", false)
            ]
        );
    }

    #[tokio::test]
    async fn only_usable_installed_models_can_be_chosen() {
        let client = Ollama::connect(serve(ollama).await).await.unwrap();
        assert!(client.require_usable("grande:32b").await.is_ok());
        for (name, code) in [
            ("qwen2.5:3b", ErrorCode::ModelUnsuitable),
            ("nuvem:cloud", ErrorCode::ModelUnsuitable),
            ("outro", ErrorCode::ModelNotFound),
        ] {
            assert_eq!(client.require_usable(name).await.unwrap_err().code, code);
        }
    }

    #[tokio::test]
    async fn a_model_counts_as_loaded_only_with_the_context_it_really_got() {
        fn small(path: &str, body: &str) -> (u16, String) {
            match path {
                "/api/generate" => (200, "{}".into()),
                "/api/ps" => (
                    200,
                    json!({"models": [{"name": "grande:32b", "context_length": 32768}]})
                        .to_string(),
                ),
                _ => ollama(path, body),
            }
        }
        /// Too little memory for the larger context.
        fn tight(path: &str, body: &str) -> (u16, String) {
            match path {
                "/api/generate" if body.contains("131072") => (500, "{}".into()),
                "/api/ps" => (
                    200,
                    json!({"models": [{"name": "grande:32b", "context_length": 98304}]})
                        .to_string(),
                ),
                _ => small(path, body),
            }
        }
        let client = Ollama::connect(serve(small).await).await.unwrap();
        let model = client.require_usable("grande:32b").await.unwrap();
        assert_eq!(
            client.load(&model).await.unwrap_err().code,
            ErrorCode::ModelLoadFailed
        );
        let client = Ollama::connect(serve(tight).await).await.unwrap();
        assert_eq!(client.load(&model).await.unwrap(), 98_304);
    }

    #[tokio::test]
    async fn redirects_and_foreign_servers_are_refused() {
        for answer in [
            (|_, _| (302, String::new())) as fn(&str, &str) -> (u16, String),
            |_, _| (200, "<html>".into()),
        ] {
            let client = Ollama::connect(serve(answer).await).await.unwrap();
            let error = client.inventory().await.unwrap_err();
            assert_eq!(error.code, ErrorCode::UnexpectedResponse);
        }
    }

    #[tokio::test]
    async fn notices_when_ollama_is_open_to_the_network() {
        let Some(ip) = network_address().await else {
            return;
        };
        let open = TcpListener::bind("0.0.0.0:0").await.unwrap();
        assert!(is_exposed(open.local_addr().unwrap().port()).await, "{ip}");
        let closed = TcpListener::bind("127.0.0.1:0").await.unwrap();
        assert!(!is_exposed(closed.local_addr().unwrap().port()).await);
    }

    #[tokio::test]
    async fn never_starts_anything_for_another_machine() {
        let other = Endpoint::parse("192.168.0.20").unwrap();
        assert_eq!(
            start(&other).await.unwrap_err().code,
            ErrorCode::StartFailed
        );
    }

    #[tokio::test]
    async fn gives_wsl_an_address_instead_of_a_windows_name() {
        let by_name = Ollama::connect(Endpoint::parse("localhost:9").unwrap())
            .await
            .unwrap();
        assert_eq!(by_name.portable_url(), "http://127.0.0.1:9");
        let secure = Ollama::connect(Endpoint::parse("https://localhost:9").unwrap())
            .await
            .unwrap();
        assert_eq!(secure.portable_url(), "https://localhost:9");
    }

    #[tokio::test]
    async fn explains_when_nothing_is_listening() {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = listener.local_addr().unwrap().port();
        drop(listener);
        let endpoint = Endpoint::parse(&format!("127.0.0.1:{port}")).unwrap();
        let error = Ollama::connect(endpoint)
            .await
            .unwrap()
            .inventory()
            .await
            .unwrap_err();
        assert!(matches!(
            error.code,
            ErrorCode::Unreachable | ErrorCode::Timeout
        ));
        assert!(error.hint.unwrap().contains("Abra o Ollama"));
    }
}
