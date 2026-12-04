//! Layer 8: Optional AI Integration (configuration contract only in M001).
//!
//! Hard rules for this layer:
//! - Disabled unless the user explicitly opts in.
//! - No network call exists in Mission 001.
//! - No API key is stored in the repository, in config files, in logs or in
//!   serialized state. Only the *name* of an environment variable is held here.
//! - Source code is never sent automatically; any future feature must show an
//!   explicit, per-request user confirmation.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AiSettings {
    pub enabled: bool,
    /// User-supplied endpoint. Must be an explicit opt-in value.
    pub endpoint: Option<String>,
    pub model: Option<String>,
    /// Name of an env var holding the key; the value itself is never retained.
    pub api_key_env: Option<String>,
}

impl Default for AiSettings {
    fn default() -> Self {
        Self {
            enabled: false,
            endpoint: None,
            model: None,
            api_key_env: None,
        }
    }
}

impl AiSettings {
    /// Read opt-in configuration from the process environment.
    /// Values are returned to the caller but are never logged or persisted.
    pub fn from_env() -> Self {
        let enabled = std::env::var("CODEATLAS_AI_ENABLED")
            .is_ok_and(|value| value.eq_ignore_ascii_case("true") || value == "1");
        if !enabled {
            return Self::default();
        }
        Self {
            enabled: true,
            endpoint: std::env::var("CODEATLAS_AI_ENDPOINT").ok(),
            model: std::env::var("CODEATLAS_AI_MODEL").ok(),
            api_key_env: std::env::var("CODEATLAS_AI_KEY_ENV").ok(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn disabled_by_default() {
        let settings = AiSettings::default();
        assert!(!settings.enabled);
        assert!(settings.endpoint.is_none());
        assert!(settings.api_key_env.is_none());
    }
}
