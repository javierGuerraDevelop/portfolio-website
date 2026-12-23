use std::collections::HashMap;
use std::fmt;

use axum::http::HeaderValue;
use thiserror::Error;

const DEFAULT_PORT: u16 = 8080;

/// Errors returned when validating process environment configuration.
#[derive(Debug, Error)]
pub enum ConfigError {
    #[error("Invalid environment configuration: {0}")]
    InvalidFields(String),
    #[error(
        "Invalid environment configuration: set RESEND_API_KEY, CONTACT_TO, and CONTACT_FROM together"
    )]
    PartialContactConfig,
    #[error("Failed to initialize HTTP client: {0}")]
    HttpClient(String),
}

/// Resend email delivery credentials and addresses.
#[derive(Clone, PartialEq, Eq)]
pub struct ContactConfig {
    pub api_key: String,
    pub to: String,
    pub from: String,
}

impl fmt::Debug for ContactConfig {
    /// Formats contact config while redacting the Resend API key.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ContactConfig")
            .field("api_key", &"[REDACTED]")
            .field("to", &self.to)
            .field("from", &self.from)
            .finish()
    }
}

/// Validated runtime configuration for the portfolio backend.
#[derive(Clone, PartialEq, Eq)]
pub struct Config {
    pub port: u16,
    pub frontend_origins: Vec<String>,
    pub github_username: String,
    pub github_token: Option<String>,
    pub contact: Option<ContactConfig>,
}

impl fmt::Debug for Config {
    /// Formats runtime config while redacting secret tokens.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Config")
            .field("port", &self.port)
            .field("frontend_origins", &self.frontend_origins)
            .field("github_username", &self.github_username)
            .field(
                "github_token",
                &self.github_token.as_ref().map(|_| "[REDACTED]"),
            )
            .field("contact", &self.contact)
            .finish()
    }
}

impl Config {
    /// Reads and validates configuration from the current process environment.
    pub fn from_env() -> Result<Self, ConfigError> {
        let vars: HashMap<String, String> = std::env::vars().collect();
        Self::from_map(&vars)
    }

    /// Parses and validates configuration from a key-value map, treating empty strings as unset.
    pub fn from_map(vars: &HashMap<String, String>) -> Result<Self, ConfigError> {
        let mut invalid_fields = Vec::new();

        let port = match non_empty(vars, "PORT") {
            Some(raw) => match raw.parse::<u16>() {
                Ok(value) if value > 0 => value,
                _ => {
                    invalid_fields.push("PORT");
                    DEFAULT_PORT
                }
            },
            None => DEFAULT_PORT,
        };

        let frontend_origins = match non_empty(vars, "FRONTEND_ORIGIN") {
            Some(raw) => {
                let parsed: Vec<String> = raw
                    .split(',')
                    .map(str::trim)
                    .filter(|origin| !origin.is_empty())
                    .map(ToOwned::to_owned)
                    .collect();

                let all_valid_headers = parsed
                    .iter()
                    .all(|origin| HeaderValue::from_str(origin).is_ok());

                if parsed.is_empty() || !all_valid_headers {
                    invalid_fields.push("FRONTEND_ORIGIN");
                }
                parsed
            }
            None => {
                invalid_fields.push("FRONTEND_ORIGIN");
                Vec::new()
            }
        };

        let github_username = match non_empty(vars, "GITHUB_USERNAME") {
            Some(raw) if !raw.trim().is_empty() => raw,
            _ => {
                invalid_fields.push("GITHUB_USERNAME");
                String::new()
            }
        };

        if !invalid_fields.is_empty() {
            return Err(ConfigError::InvalidFields(invalid_fields.join(", ")));
        }

        let github_token = non_empty(vars, "GITHUB_TOKEN");

        let resend_api_key = non_empty(vars, "RESEND_API_KEY");
        let contact_to = non_empty(vars, "CONTACT_TO");
        let contact_from = non_empty(vars, "CONTACT_FROM");

        let contact = match (resend_api_key, contact_to, contact_from) {
            (Some(api_key), Some(to), Some(from)) => Some(ContactConfig { api_key, to, from }),
            (None, None, None) => None,
            _ => return Err(ConfigError::PartialContactConfig),
        };

        Ok(Self {
            port,
            frontend_origins,
            github_username,
            github_token,
            contact,
        })
    }
}

/// Returns the environment variable value when present and non-empty.
fn non_empty(vars: &HashMap<String, String>, key: &str) -> Option<String> {
    vars.get(key).filter(|value| !value.is_empty()).cloned()
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use super::{Config, ContactConfig};

    /// Builds a minimal valid environment map for configuration tests.
    fn base_env() -> HashMap<String, String> {
        HashMap::from([
            (
                "FRONTEND_ORIGIN".to_owned(),
                "http://localhost:5173, http://localhost:3000".to_owned(),
            ),
            ("GITHUB_USERNAME".to_owned(), "test-user".to_owned()),
        ])
    }

    #[test]
    fn parses_required_values_with_defaults() {
        let config = Config::from_map(&base_env()).expect("base env should parse");

        assert_eq!(config.port, 8080);
        assert_eq!(
            config.frontend_origins,
            vec!["http://localhost:5173", "http://localhost:3000"]
        );
        assert_eq!(config.github_username, "test-user");
        assert_eq!(config.github_token, None);
        assert_eq!(config.contact, None);
    }

    #[test]
    fn treats_empty_optional_values_as_unset() {
        let mut env = base_env();
        env.insert("PORT".to_owned(), String::new());
        env.insert("GITHUB_TOKEN".to_owned(), String::new());
        env.insert("RESEND_API_KEY".to_owned(), String::new());
        env.insert("CONTACT_TO".to_owned(), String::new());
        env.insert("CONTACT_FROM".to_owned(), String::new());

        let config = Config::from_map(&env).expect("empty optionals should parse");

        assert_eq!(config.port, 8080);
        assert_eq!(config.github_token, None);
        assert_eq!(config.contact, None);
    }

    #[test]
    fn parses_custom_port_and_rejects_invalid_port() {
        let mut valid_env = base_env();
        valid_env.insert("PORT".to_owned(), "3001".to_owned());
        let config = Config::from_map(&valid_env).expect("custom port should parse");
        assert_eq!(config.port, 3001);

        let mut zero_port = base_env();
        zero_port.insert("PORT".to_owned(), "0".to_owned());
        let err = Config::from_map(&zero_port).expect_err("port zero must fail");
        assert!(err.to_string().contains("PORT"));

        let mut bad_port = base_env();
        bad_port.insert("PORT".to_owned(), "not-a-port".to_owned());
        let err = Config::from_map(&bad_port).expect_err("non-numeric port must fail");
        assert!(err.to_string().contains("PORT"));
    }

    #[test]
    fn builds_contact_config_when_all_three_values_are_present() {
        let mut env = base_env();
        env.insert("RESEND_API_KEY".to_owned(), "key".to_owned());
        env.insert("CONTACT_TO".to_owned(), "to@example.com".to_owned());
        env.insert("CONTACT_FROM".to_owned(), "from@example.com".to_owned());

        let config = Config::from_map(&env).expect("full contact config should parse");

        assert_eq!(
            config.contact,
            Some(ContactConfig {
                api_key: "key".to_owned(),
                to: "to@example.com".to_owned(),
                from: "from@example.com".to_owned(),
            })
        );
    }

    #[test]
    fn fails_fast_when_required_values_are_missing() {
        let missing_origin =
            HashMap::from([("GITHUB_USERNAME".to_owned(), "test-user".to_owned())]);
        let err = Config::from_map(&missing_origin).expect_err("missing origin must fail");
        assert!(err.to_string().contains("FRONTEND_ORIGIN"));

        let missing_user = HashMap::from([(
            "FRONTEND_ORIGIN".to_owned(),
            "http://localhost:5173".to_owned(),
        )]);
        let err = Config::from_map(&missing_user).expect_err("missing username must fail");
        assert!(err.to_string().contains("GITHUB_USERNAME"));

        let blank_origins = HashMap::from([
            ("FRONTEND_ORIGIN".to_owned(), " , , ".to_owned()),
            ("GITHUB_USERNAME".to_owned(), "test-user".to_owned()),
        ]);
        let err = Config::from_map(&blank_origins).expect_err("blank origins must fail");
        assert!(err.to_string().contains("FRONTEND_ORIGIN"));
    }

    #[test]
    fn fails_fast_on_partially_configured_contact_delivery() {
        let mut env = base_env();
        env.insert("RESEND_API_KEY".to_owned(), "key".to_owned());

        let err = Config::from_map(&env).expect_err("partial contact config must fail");
        assert!(err.to_string().contains("together"));
    }

    #[test]
    fn redacts_secrets_in_debug_output() {
        let mut env = base_env();
        env.insert("GITHUB_TOKEN".to_owned(), "ghp_super_secret".to_owned());
        env.insert("RESEND_API_KEY".to_owned(), "re_super_secret".to_owned());
        env.insert("CONTACT_TO".to_owned(), "to@example.com".to_owned());
        env.insert("CONTACT_FROM".to_owned(), "from@example.com".to_owned());

        let config = Config::from_map(&env).expect("config should parse");
        let rendered = format!("{config:?}");

        assert!(!rendered.contains("ghp_super_secret"));
        assert!(!rendered.contains("re_super_secret"));
        assert!(rendered.contains("[REDACTED]"));
    }
}
