use std::{env, net::SocketAddr, str::FromStr};

/// Runtime configuration required to start the gateway.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GatewayConfig {
    pub bind_address: SocketAddr,
}

impl GatewayConfig {
    /// Load configuration from the process environment.
    ///
    /// Defaults to loopback so a local development server is not exposed
    /// to the network unless the operator explicitly configures a bind address.
    pub fn from_env() -> Result<Self, ConfigError> {
        let raw_address =
            env::var("AEGIS_GATEWAY_BIND").unwrap_or_else(|_| "127.0.0.1:8080".to_owned());

        Self::from_bind_address(&raw_address)
    }

    /// Build configuration from an explicit socket address.
    pub fn from_bind_address(raw_address: &str) -> Result<Self, ConfigError> {
        let bind_address = SocketAddr::from_str(raw_address)
            .map_err(|_| ConfigError::InvalidBindAddress(raw_address.to_owned()))?;

        Ok(Self { bind_address })
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum ConfigError {
    InvalidBindAddress(String),
}

impl std::fmt::Display for ConfigError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidBindAddress(value) => write!(
                formatter,
                "invalid AEGIS_GATEWAY_BIND socket address: {value}"
            ),
        }
    }
}

impl std::error::Error for ConfigError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_valid_ipv4_socket_address() {
        let config = GatewayConfig::from_bind_address("127.0.0.1:8080")
            .expect("valid socket address should parse");

        assert_eq!(config.bind_address, "127.0.0.1:8080".parse().unwrap());
    }

    #[test]
    fn accepts_valid_ipv6_socket_address() {
        let config = GatewayConfig::from_bind_address("[::1]:8080")
            .expect("valid IPv6 socket address should parse");

        assert_eq!(config.bind_address, "[::1]:8080".parse().unwrap());
    }

    #[test]
    fn rejects_invalid_socket_address() {
        let result = GatewayConfig::from_bind_address("not-an-address");

        assert!(matches!(result, Err(ConfigError::InvalidBindAddress(_))));
    }
}
