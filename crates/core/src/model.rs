//! Whether a local model can run Strix at all.

use serde::Serialize;

use crate::error::{AppError, ErrorCode, Result};

/// Strix 1.8.1 opens with a request of about 54,000 tokens (measured). What is
/// left must hold the work itself, a summary of older work and the reply.
pub const MIN_CONTEXT_TOKENS: u64 = 98_304;
/// Strix documents frequent malformed tool calls below roughly this size.
pub const RELIABLE_PARAMETERS: u64 = 30_000_000_000;

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ModelFacts {
    pub name: String,
    pub size_bytes: u64,
    pub parameters: Option<u64>,
    pub context_tokens: Option<u64>,
    /// `None` when this Ollama version does not report capabilities.
    pub supports_tools: Option<bool>,
    /// Inference happens on someone else's servers, not on this Ollama.
    pub runs_in_cloud: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Assessment {
    pub model: ModelFacts,
    pub usable: bool,
    /// Why it cannot be used. Empty when `usable`.
    pub blockers: Vec<String>,
    pub warnings: Vec<String>,
}

/// Accepts names from the public Ollama library, such as `qwen3:30b` or
/// `someone/model:tag`. A registry host would send the request elsewhere.
pub fn check_library_name(text: &str) -> Result<String> {
    let name = text.trim();
    let (path, tag) = name.split_once(':').unwrap_or((name, "latest"));
    let word = |part: &str| {
        part.starts_with(|c: char| c.is_ascii_alphanumeric())
            && part
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || "._-".contains(c))
    };
    if name.len() > 200 || path.split('/').count() > 2 || !path.split('/').all(word) || !word(tag) {
        return Err(AppError::new(
            ErrorCode::InvalidModelName,
            "Este nome de modelo não é válido.",
        )
        .hint("Use o nome que aparece em ollama.com, por exemplo qwen3:30b."));
    }
    if tag.ends_with("cloud") {
        return Err(AppError::new(
            ErrorCode::InvalidModelName,
            "Este modelo roda na nuvem do Ollama, não na sua máquina.",
        ));
    }
    Ok(format!("{path}:{tag}"))
}

pub fn assess(model: ModelFacts) -> Assessment {
    let mut blockers = Vec::new();
    let mut warnings = Vec::new();
    if model.runs_in_cloud {
        blockers.push("Processa os dados na nuvem do Ollama, não na sua máquina.".into());
    }
    match model.context_tokens {
        Some(tokens) if tokens < MIN_CONTEXT_TOKENS => blockers.push(format!(
            "Aceita {} mil tokens de contexto. O Strix precisa de pelo menos {} mil.",
            tokens / 1024,
            MIN_CONTEXT_TOKENS / 1024
        )),
        Some(_) => {}
        None => blockers.push("O Ollama não informou o tamanho do contexto.".into()),
    }
    match model.supports_tools {
        Some(true) => {}
        Some(false) => blockers.push("Não sabe usar ferramentas, e o Strix depende delas.".into()),
        None => blockers
            .push("O Ollama não informou se o modelo usa ferramentas. Atualize o Ollama.".into()),
    }
    if model.parameters.is_some_and(|n| n < RELIABLE_PARAMETERS) {
        warnings.push(
            "Modelos deste tamanho erram com frequência. Uma avaliação sem achados não significa que o alvo é seguro."
                .into(),
        );
    }
    Assessment {
        usable: blockers.is_empty(),
        model,
        blockers,
        warnings,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn capable() -> ModelFacts {
        ModelFacts {
            name: "grande".into(),
            parameters: Some(32_000_000_000),
            context_tokens: Some(131_072),
            supports_tools: Some(true),
            ..Default::default()
        }
    }

    #[test]
    fn accepts_a_capable_model() {
        let result = assess(capable());
        assert!(result.usable && result.warnings.is_empty());
    }

    #[test]
    fn context_limit_is_inclusive() {
        let at = |tokens| {
            assess(ModelFacts {
                context_tokens: Some(tokens),
                ..capable()
            })
            .usable
        };
        assert!(at(MIN_CONTEXT_TOKENS));
        assert!(!at(MIN_CONTEXT_TOKENS - 1));
        assert!(!at(32_768), "qwen2.5:3b");
    }

    #[test]
    fn blocks_cloud_toolless_and_unknown_models() {
        let cases = [
            ModelFacts {
                runs_in_cloud: true,
                ..capable()
            },
            ModelFacts {
                supports_tools: Some(false),
                ..capable()
            },
            ModelFacts {
                supports_tools: None,
                ..capable()
            },
            ModelFacts {
                context_tokens: None,
                ..capable()
            },
        ];
        for case in cases {
            assert_eq!(assess(case).blockers.len(), 1);
        }
    }

    #[test]
    fn only_library_names_can_be_downloaded() {
        assert_eq!(check_library_name(" qwen3 ").unwrap(), "qwen3:latest");
        assert!(check_library_name("alguem/modelo-1.5:30b-q4_K_M").is_ok());
        for name in [
            "",
            ":30b",
            "qwen3:",
            "../x",
            "10.0.0.5/a/b:1",
            "http://x/y",
            "a b",
            "qwen3-coder:480b-cloud",
        ] {
            assert!(check_library_name(name).is_err(), "{name}");
        }
    }

    #[test]
    fn small_models_only_warn() {
        let result = assess(ModelFacts {
            parameters: Some(4_000_000_000),
            ..capable()
        });
        assert!(result.usable);
        assert_eq!(result.warnings.len(), 1);
    }
}
