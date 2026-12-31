//! OpenRouter: checks the person's key and lists the models that can run Strix.

use std::time::Duration;

use fresta_core::error::{AppError, ErrorCode, Result};
use fresta_core::external::{HostedModel, check_model_id};
use reqwest::{Client, StatusCode, redirect};
use serde::{Deserialize, Serialize, de::DeserializeOwned};

use crate::wsl;

const BASE: &str = "https://openrouter.ai/api/v1";
const REQUEST_TIMEOUT: Duration = Duration::from_secs(30);
const MAX_RESPONSE_BYTES: usize = 32 * 1024 * 1024;

/// Without a key the right answer is a refusal, and it proves the way is open.
const REACH: &str = r#"
import urllib.error, urllib.request
try:
    urllib.request.urlopen("https://openrouter.ai/api/v1/key", timeout=20)
except urllib.error.HTTPError as error:
    print("ok" if error.code == 401 else "error")
"#;

pub struct OpenRouter {
    base: String,
    client: Client,
    key: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Hosted {
    pub models: Vec<HostedModel>,
    /// What the key may still spend, when it has a limit of its own.
    pub remaining_usd: Option<f64>,
    /// Requests to free models left today, for the whole account.
    pub free_requests: Option<FreeRequests>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct FreeRequests {
    pub limit: u64,
    pub remaining: u64,
}

#[derive(Deserialize)]
struct Data<T> {
    data: T,
}

#[derive(Deserialize)]
struct Key {
    limit_remaining: Option<f64>,
    free_model_daily_requests: Option<FreeRequests>,
}

#[derive(Deserialize)]
struct Listed {
    id: String,
    #[serde(default)]
    name: String,
    context_length: Option<f64>,
    #[serde(default)]
    pricing: Pricing,
    #[serde(default)]
    supported_parameters: Option<Vec<String>>,
}

/// Dollars per token, as text.
#[derive(Default, Deserialize)]
#[serde(default)]
struct Pricing {
    prompt: String,
    completion: String,
}

impl Listed {
    fn read(self) -> Option<HostedModel> {
        let price = |text: &str| text.parse::<f64>().ok().map(|each| each * 1e6);
        let tools = self
            .supported_parameters
            .is_some_and(|all| all.iter().any(|name| name == "tools"));
        HostedModel::new(
            &self.id,
            &self.name,
            self.context_length? as u64,
            tools,
            (
                price(&self.pricing.prompt)?,
                price(&self.pricing.completion)?,
            ),
        )
    }
}

impl OpenRouter {
    pub fn new(key: String) -> Result<Self> {
        Self::at(BASE.into(), key)
    }

    fn at(base: String, key: String) -> Result<Self> {
        let client = Client::builder()
            // The key must never follow a redirect to another place.
            .redirect(redirect::Policy::none())
            .connect_timeout(Duration::from_secs(10))
            .timeout(REQUEST_TIMEOUT)
            .build()
            .map_err(|_| unreachable())?;
        Ok(Self { base, client, key })
    }

    pub fn key(&self) -> &str {
        &self.key
    }

    /// Confirms the key and lists the models. Costs nothing.
    pub async fn inventory(&self) -> Result<Hosted> {
        let key: Data<Key> = self.get("/key").await?;
        let listed: Data<Vec<Listed>> = self.get("/models").await?;
        let mut models: Vec<_> = listed.data.into_iter().filter_map(Listed::read).collect();
        models.sort_by(|a, b| {
            b.recommended
                .cmp(&a.recommended)
                .then_with(|| a.warning.is_some().cmp(&b.warning.is_some()))
                .then_with(|| a.id.cmp(&b.id))
        });
        Ok(Hosted {
            models,
            remaining_usd: key.data.limit_remaining,
            free_requests: key.data.free_model_daily_requests,
        })
    }

    pub async fn require_usable(&self, id: &str) -> Result<HostedModel> {
        check_model_id(id)?;
        find(self.inventory().await?.models, id)
    }

    /// Like `require_usable`, and also refuses a free model with no requests left today.
    pub async fn require_ready(&self, id: &str) -> Result<HostedModel> {
        check_model_id(id)?;
        let hosted = self.inventory().await?;
        let model = find(hosted.models, id)?;
        if model.free && hosted.free_requests.is_some_and(|left| left.remaining == 0) {
            return Err(AppError::new(
                ErrorCode::NotReady,
                "Os pedidos gratuitos de hoje acabaram.",
            )
            .hint("O OpenRouter libera mais às 21h, no horário de Brasília."));
        }
        Ok(model)
    }

    async fn get<T: DeserializeOwned>(&self, path: &str) -> Result<T> {
        let request = self
            .client
            .get(format!("{}{path}", self.base))
            .bearer_auth(&self.key);
        let mut response = request.send().await.map_err(|_| unreachable())?;
        match response.status() {
            StatusCode::OK => {}
            StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN => {
                return Err(AppError::new(
                    ErrorCode::InvalidKey,
                    "O OpenRouter recusou a chave.",
                )
                .hint("Ela pode ter sido apagada ou desativada. Crie outra em openrouter.ai, em Keys."));
            }
            _ => return Err(unreachable()),
        }
        let mut body = Vec::new();
        while let Some(chunk) = response.chunk().await.map_err(|_| unreachable())? {
            if body.len() + chunk.len() > MAX_RESPONSE_BYTES {
                return Err(unexpected());
            }
            body.extend_from_slice(&chunk);
        }
        serde_json::from_slice(&body).map_err(|_| unexpected())
    }
}

fn find(models: Vec<HostedModel>, id: &str) -> Result<HostedModel> {
    models
        .into_iter()
        .find(|model| model.id == id)
        .ok_or_else(|| {
            AppError::new(
                ErrorCode::ModelNotFound,
                "O OpenRouter não oferece mais este modelo para o Strix.",
            )
            .hint("Escolha outro em Modelos de IA.")
        })
}

/// Whether Strix, inside the distribution, can get to OpenRouter.
pub async fn reaches(distribution: &str) -> bool {
    wsl::run(
        distribution,
        "python3",
        &["-c", REACH],
        Duration::from_secs(40),
    )
    .await
    .is_ok_and(|finished| finished.stdout.trim() == "ok")
}

fn unreachable() -> AppError {
    AppError::new(ErrorCode::Unreachable, "O OpenRouter não respondeu.")
        .hint("Confira a internet e tente de novo.")
}

fn unexpected() -> AppError {
    AppError::new(
        ErrorCode::UnexpectedResponse,
        "O OpenRouter respondeu de um jeito que o aplicativo não entende.",
    )
    .hint("Tente de novo mais tarde.")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ollama::tests::serve;
    use serde_json::json;

    fn hosted(path: &str, _: &str) -> (u16, String) {
        let model = |id: &str, context: u64, tools: bool| {
            json!({"id": id, "name": id, "context_length": context,
                "pricing": {"prompt": "0.0000001", "completion": "0.0000015"},
                "supported_parameters": if tools { vec!["tools"] } else { vec![] }})
        };
        let reply = match path {
            "/key" => json!({"data": {"label": "x", "limit_remaining": 7.5,
                "free_model_daily_requests": {"limit": 50, "remaining": 0, "used": 50}}}),
            _ => json!({"data": [
                model("anthropic/claude", 1_000_000, true),
                model("a/pequeno", 8_192, true),
                model("a/sem-ferramentas", 1_000_000, false),
                model("deepseek/grande", 1_000_000, true),
                model("z-ai/glm-5.3", 1_048_576, true),
                {"id": "z-ai/glm-5.3:free", "context_length": 1_048_576,
                    "pricing": {"prompt": "0", "completion": "0"}, "supported_parameters": ["tools"]},
                {"id": "a/incompleto", "context_length": null}
            ]}),
        };
        (200, reply.to_string())
    }

    async fn client(answer: fn(&str, &str) -> (u16, String)) -> OpenRouter {
        OpenRouter::at(serve(answer).await.to_string(), "sk-or-teste".into()).unwrap()
    }

    #[tokio::test]
    async fn lists_usable_models_with_the_recommended_first() {
        let found = client(hosted).await.inventory().await.unwrap();
        let ids: Vec<_> = found.models.iter().map(|model| model.id.as_str()).collect();
        assert_eq!(
            ids,
            [
                "z-ai/glm-5.3",
                "deepseek/grande",
                "z-ai/glm-5.3:free",
                "anthropic/claude"
            ]
        );
        assert_eq!(found.remaining_usd, Some(7.5));
        assert!((found.models[0].output_price - 1.5).abs() < 1e-9);
    }

    #[tokio::test]
    async fn does_not_start_without_free_requests() {
        let client = client(hosted).await;
        let empty = client.require_ready("z-ai/glm-5.3:free").await;
        assert_eq!(empty.unwrap_err().code, ErrorCode::NotReady);
        assert!(client.require_ready("z-ai/glm-5.3").await.is_ok());
        assert!(client.require_usable("z-ai/glm-5.3:free").await.is_ok());
    }

    #[tokio::test]
    async fn explains_a_refused_key_and_a_missing_model() {
        let refused = client(|_, _| (401, "{}".into())).await.inventory().await;
        assert_eq!(refused.unwrap_err().code, ErrorCode::InvalidKey);
        let moved = client(|_, _| (302, "{}".into())).await.inventory().await;
        assert_eq!(moved.unwrap_err().code, ErrorCode::Unreachable);
        let missing = client(hosted).await.require_usable("a/pequeno").await;
        assert_eq!(missing.unwrap_err().code, ErrorCode::ModelNotFound);
    }
}
