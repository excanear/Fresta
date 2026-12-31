//! AI on someone else's servers, paid by the person with their own key.

use serde::{Deserialize, Serialize};

use crate::error::{AppError, ErrorCode, Result};
use crate::model::MIN_CONTEXT_TOKENS;

/// The model Strix's own documentation recommends.
pub const RECOMMENDED_MODEL: &str = "z-ai/glm-5.3";
pub const DEFAULT_BUDGET_USD: u32 = 5;
const MAX_BUDGET_USD: u32 = 1_000;
/// These refuse most security testing unless the account joined a special program.
const GUARDED: [&str; 3] = ["openai/", "anthropic/", "google/"];

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Provider {
    /// This computer or another machine of the person.
    #[default]
    Ollama,
    OpenRouter,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HostedModel {
    pub id: String,
    pub name: String,
    pub context_tokens: u64,
    /// US dollars per million tokens.
    pub input_price: f64,
    pub output_price: f64,
    pub recommended: bool,
    /// Costs nothing, but has a daily limit and the data may be used for training.
    pub free: bool,
    pub warning: Option<&'static str>,
}

impl HostedModel {
    /// `None` when it cannot run Strix. `:batch` answers hours later.
    pub fn new(
        id: &str,
        name: &str,
        context_tokens: u64,
        supports_tools: bool,
        (input_price, output_price): (f64, f64),
    ) -> Option<Self> {
        let free = id.ends_with(":free");
        // A model without a price that does not say it is free could charge anything.
        let known_price = if free {
            input_price == 0.0 && output_price == 0.0
        } else {
            input_price > 0.0 && output_price > 0.0
        };
        if id.ends_with(":batch")
            || !known_price
            || !supports_tools
            || context_tokens < MIN_CONTEXT_TOKENS
        {
            return None;
        }
        check_model_id(id).ok()?;
        Some(Self {
            id: id.into(),
            name: name.into(),
            context_tokens,
            input_price,
            output_price,
            recommended: id == RECOMMENDED_MODEL,
            free,
            warning: GUARDED.iter().any(|maker| id.starts_with(maker)).then_some(
                "Costuma recusar testes de segurança sem um cadastro especial no fabricante.",
            ),
        })
    }
}

pub fn check_model_id(id: &str) -> Result<()> {
    let valid = id.len() <= 200
        && id.contains('/')
        && id.starts_with(|c: char| c.is_ascii_alphanumeric())
        && id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || "._-:/".contains(c));
    if valid {
        Ok(())
    } else {
        Err(AppError::new(
            ErrorCode::InvalidModelName,
            "Este nome de modelo não é válido.",
        ))
    }
}

/// The message never repeats the text, which may be a real secret.
pub fn check_key(text: &str) -> Result<String> {
    let key = text.trim();
    if key.starts_with("sk-or-")
        && (20..=300).contains(&key.len())
        && key.chars().all(|c| c.is_ascii_graphic())
    {
        Ok(key.into())
    } else {
        Err(AppError::new(
            ErrorCode::InvalidKey,
            "Isto não parece uma chave do OpenRouter.",
        )
        .hint("Ela começa com sk-or- e é criada em openrouter.ai, em Keys."))
    }
}

pub fn check_budget(dollars: u32) -> Result<u32> {
    if (1..=MAX_BUDGET_USD).contains(&dollars) {
        Ok(dollars)
    } else {
        Err(AppError::new(
            ErrorCode::InvalidBudget,
            format!("O limite precisa ficar entre 1 e {MAX_BUDGET_USD} dólares."),
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_only_models_that_can_run_strix() {
        let model = |id: &str, context, tools, price| {
            HostedModel::new(id, "Nome", context, tools, (price, price))
        };
        assert!(
            model("z-ai/glm-5.3", 1_048_576, true, 0.1)
                .unwrap()
                .recommended
        );
        assert!(
            model("openai/gpt-x", 400_000, true, 1.0)
                .unwrap()
                .warning
                .is_some()
        );
        assert!(model("z-ai/glm-5.3", 32_768, true, 0.1).is_none());
        assert!(model("z-ai/glm-5.3", 1_048_576, false, 0.1).is_none());
        let free = model("z-ai/glm-5.3:free", 1_048_576, true, 0.0).unwrap();
        assert!(free.free && !free.recommended);
        assert!(model("z-ai/glm-5.3:free", 1_048_576, true, 0.1).is_none());
        assert!(model("z-ai/glm-5.3", 1_048_576, true, 0.0).is_none());
        assert!(model("z-ai/glm-5.3:batch", 1_048_576, true, 0.1).is_none());
        // Without a price the spending limit would never be reached.
        assert!(model("openrouter/auto", 1_048_576, true, -1.0).is_none());
        assert!(model("a/b --resume", 1_048_576, true, 0.1).is_none());
    }

    #[test]
    fn a_refused_key_is_never_repeated() {
        let good = format!(" sk-or-v1-{} \n", "a".repeat(64));
        assert_eq!(check_key(&good).unwrap(), good.trim());
        for bad in ["", "sk-or-", "sk-or-v1-com espaço no meio"] {
            assert!(check_key(bad).is_err());
        }
        let error = check_key("sk-ant-segredo-de-outro-lugar").unwrap_err();
        assert!(!format!("{error:?}").contains("segredo"));
    }

    #[test]
    fn a_spending_limit_always_exists() {
        assert!(check_budget(DEFAULT_BUDGET_USD).is_ok());
        assert!(check_budget(0).is_err());
        assert!(check_budget(1_001).is_err());
    }
}
