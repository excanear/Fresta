//! Where inference runs: this computer or another machine on the user's network.

use std::net::{IpAddr, Ipv4Addr};

use serde::{Deserialize, Serialize};
use url::{Host, Url};

use crate::error::{AppError, ErrorCode, Result};

pub const DEFAULT_PORT: u16 = 11434;

/// A validated Ollama base address. Always `scheme://host:port`, nothing else.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct Endpoint {
    url: Url,
    port: u16,
}

impl Default for Endpoint {
    fn default() -> Self {
        Self::parse("127.0.0.1").expect("the built-in address is valid")
    }
}

impl Endpoint {
    /// Accepts what people type: `192.168.0.20`, `pc-sala:11434`, `http://…`.
    pub fn parse(input: &str) -> Result<Self> {
        let input = input.trim();
        let invalid = |message: &str| {
            AppError::new(ErrorCode::InvalidAddress, message)
                .hint("Use o nome ou o IP da máquina, por exemplo 192.168.0.20.")
        };
        if input.is_empty() {
            return Err(invalid("Informe o endereço da máquina."));
        }
        let text = if input.contains("://") {
            input.to_owned()
        } else {
            format!("http://{input}")
        };
        let mut url = Url::parse(&text).map_err(|_| invalid("Este endereço não é válido."))?;
        if !matches!(url.scheme(), "http" | "https") {
            return Err(invalid(
                "O endereço precisa começar com http:// ou https://.",
            ));
        }
        if !url.username().is_empty() || url.password().is_some() {
            return Err(invalid("Não inclua usuário ou senha no endereço."));
        }
        if !matches!(url.path(), "" | "/") || url.query().is_some() || url.fragment().is_some() {
            return Err(invalid("Informe só a máquina e a porta, sem caminho."));
        }
        match url.host() {
            Some(Host::Ipv4(ip)) => check_address(IpAddr::V4(ip))?,
            Some(Host::Ipv6(ip)) => check_address(IpAddr::V6(ip))?,
            Some(Host::Domain(_)) => {}
            None => return Err(invalid("Informe o endereço da máquina.")),
        }
        // `Url` drops a scheme's default port, so ":80" must be read from the text.
        let explicit_80 = text.trim_end_matches('/').ends_with(":80");
        let port = match (url.port(), url.scheme()) {
            (Some(0), _) => return Err(invalid("A porta não é válida.")),
            (Some(port), _) => port,
            (None, "https") => 443,
            (None, _) if explicit_80 => 80,
            (None, _) => DEFAULT_PORT,
        };
        url.set_port(Some(port))
            .map_err(|()| invalid("A porta não é válida."))?;
        Ok(Self { url, port })
    }

    /// Host name still to be resolved, or `None` when the address is an IP.
    pub fn domain(&self) -> Option<&str> {
        self.url.domain()
    }

    pub fn port(&self) -> u16 {
        self.port
    }

    pub fn is_https(&self) -> bool {
        self.url.scheme() == "https"
    }

    pub fn is_this_computer(&self) -> bool {
        match self.url.host() {
            Some(Host::Ipv4(ip)) => ip.is_loopback(),
            Some(Host::Ipv6(ip)) => ip.is_loopback(),
            Some(Host::Domain(name)) => name.eq_ignore_ascii_case("localhost"),
            None => false,
        }
    }

    /// Builds an API URL. `path` is always a literal from our own code.
    pub fn api(&self, path: &'static str) -> Url {
        let mut url = self.url.clone();
        url.set_path(path);
        url
    }
}

impl std::fmt::Display for Endpoint {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.url.as_str().trim_end_matches('/'))
    }
}

impl TryFrom<String> for Endpoint {
    type Error = AppError;
    fn try_from(value: String) -> Result<Self> {
        Self::parse(&value)
    }
}

impl From<Endpoint> for String {
    fn from(value: Endpoint) -> Self {
        value.to_string()
    }
}

/// Only this computer and private networks are allowed. Resolved names must
/// pass this too, otherwise a hosted service could be used as if it were local.
pub fn check_address(ip: IpAddr) -> Result<()> {
    if ip.is_unspecified() {
        return Err(AppError::new(
            ErrorCode::InvalidAddress,
            "0.0.0.0 não identifica uma máquina.",
        )
        .hint("Para este computador, use 127.0.0.1."));
    }
    let allowed = match ip {
        IpAddr::V4(ip) => is_private_v4(ip),
        IpAddr::V6(ip) => match ip.to_ipv4_mapped() {
            Some(ip) => is_private_v4(ip),
            None => ip.is_loopback() || ip.is_unique_local(),
        },
    };
    if allowed {
        Ok(())
    } else {
        Err(AppError::new(
            ErrorCode::PublicAddress,
            "Este endereço fica fora da sua rede.",
        )
        .hint("Use este computador, outra máquina da rede local ou uma VPN privada."))
    }
}

fn is_private_v4(ip: Ipv4Addr) -> bool {
    let [a, b, ..] = ip.octets();
    // 100.64.0.0/10 is the shared range private mesh VPNs hand out.
    ip.is_loopback() || ip.is_private() || (a == 100 && (64..128).contains(&b))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fills_in_what_people_leave_out() {
        for (input, expected) in [
            ("127.0.0.1", "http://127.0.0.1:11434"),
            (" 192.168.0.20 ", "http://192.168.0.20:11434"),
            ("pc-sala:9000", "http://pc-sala:9000"),
            ("http://10.0.0.5/", "http://10.0.0.5:11434"),
            ("[::1]", "http://[::1]:11434"),
            ("100.100.1.2", "http://100.100.1.2:11434"),
        ] {
            assert_eq!(Endpoint::parse(input).unwrap().to_string(), expected);
        }
        assert_eq!(Endpoint::parse("https://pc-sala").unwrap().port(), 443);
        assert_eq!(Endpoint::parse("http://pc-sala:80").unwrap().port(), 80);
    }

    #[test]
    fn rejects_malformed_or_loaded_addresses() {
        for input in [
            "",
            "ftp://pc-sala",
            "http://user:pass@10.0.0.5",
            "http://10.0.0.5/api",
            "10.0.0.5?x=1",
            "pc sala",
            "0.0.0.0",
            "pc-sala:0",
            "pc-sala:99999",
        ] {
            let error = Endpoint::parse(input).unwrap_err();
            assert_eq!(error.code, ErrorCode::InvalidAddress, "{input}");
        }
    }

    #[test]
    fn rejects_addresses_outside_the_network() {
        for input in [
            "8.8.8.8",
            "172.32.0.1",
            "100.128.0.1",
            "169.254.169.254",
            "[2606:4700::1111]",
            "[::ffff:8.8.8.8]",
        ] {
            let error = Endpoint::parse(input).unwrap_err();
            assert_eq!(error.code, ErrorCode::PublicAddress, "{input}");
        }
    }

    #[test]
    fn knows_this_computer() {
        assert!(Endpoint::default().is_this_computer());
        assert!(Endpoint::parse("localhost").unwrap().is_this_computer());
        assert!(!Endpoint::parse("192.168.0.20").unwrap().is_this_computer());
    }

    #[test]
    fn stored_addresses_are_validated_again() {
        let endpoint = Endpoint::parse("pc-sala").unwrap();
        let json = serde_json::to_string(&endpoint).unwrap();
        assert_eq!(serde_json::from_str::<Endpoint>(&json).unwrap(), endpoint);
        assert!(serde_json::from_str::<Endpoint>("\"http://8.8.8.8\"").is_err());
    }
}
