use thiserror::Error;

const DEFAULT_BIND_ADDR: &str = "0.0.0.0:3000";

#[derive(Debug, Clone)]
pub struct AppConfig {
    pub bind_addr: String,
    pub jwt_secret: String,
}

#[derive(Debug, Error)]
pub enum ConfigError {
    #[error("missing required env var EMS_JWT_SECRET")]
    MissingJwtSecret,
}

impl AppConfig {
    pub fn from_env() -> Result<Self, ConfigError> {
        Self::from_env_with(|key| std::env::var(key).ok())
    }

    fn from_env_with<F>(get: F) -> Result<Self, ConfigError>
    where
        F: Fn(&str) -> Option<String>,
    {
        let bind_addr = get("EMS_BIND_ADDR").unwrap_or_else(|| DEFAULT_BIND_ADDR.to_string());
        let jwt_secret = get("EMS_JWT_SECRET")
            .map(|value| value.trim().to_string())
            .filter(|value| !value.is_empty())
            .ok_or(ConfigError::MissingJwtSecret)?;

        Ok(Self {
            bind_addr,
            jwt_secret,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    #[test]
    fn uses_default_bind_addr_when_env_missing() {
        let env: HashMap<&str, String> = HashMap::from([("EMS_JWT_SECRET", "secret".to_string())]);
        let cfg =
            AppConfig::from_env_with(|key| env.get(key).cloned()).expect("config should load");
        assert_eq!(cfg.bind_addr, "0.0.0.0:3000");
        assert_eq!(cfg.jwt_secret, "secret");
    }

    #[test]
    fn requires_non_empty_jwt_secret() {
        let env: HashMap<&str, String> = HashMap::from([("EMS_JWT_SECRET", "   ".to_string())]);
        let err = AppConfig::from_env_with(|key| env.get(key).cloned())
            .expect_err("empty secret must fail");
        assert!(matches!(err, ConfigError::MissingJwtSecret));
    }
}
