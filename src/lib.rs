mod client;
mod config;
mod endpoints;
mod request;
mod response;

pub use client::Client;
pub use endpoints::{
    ItemtradeRequest, NewtempertradeRequest, NitemtradeRequest, NnewtempertradeRequest,
};
pub use request::{Dataset, Direction, Partition};
pub use response::{Page, Records, parse};

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("invalid request: {0}")]
    Invalid(String),
    #[error("provider transport failed")]
    Transport,
    #[error("provider HTTP status {0}")]
    Http(u16),
    #[error("provider result code {0}")]
    Provider(String),
    #[error("invalid provider XML: {0}")]
    Xml(String),
}

impl Error {
    pub fn retryable(&self) -> bool {
        match self {
            Self::Transport | Self::Http(429 | 500..=599) => true,
            Self::Provider(code) => matches!(code.as_str(), "04" | "05" | "22" | "23"),
            Self::Invalid(_) | Self::Http(_) | Self::Xml(_) => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Error;

    #[test]
    fn retryable_errors_match_transport_http_and_provider_policy() {
        let cases = [
            (Error::Transport, true),
            (Error::Http(429), true),
            (Error::Http(500), true),
            (Error::Http(599), true),
            (Error::Http(400), false),
            (Error::Http(499), false),
            (Error::Http(600), false),
            (Error::Provider("04".into()), true),
            (Error::Provider("05".into()), true),
            (Error::Provider("22".into()), true),
            (Error::Provider("23".into()), true),
            (Error::Provider("00".into()), false),
            (Error::Invalid("bad request".into()), false),
            (Error::Xml("bad XML".into()), false),
        ];

        for (error, expected) in cases {
            assert_eq!(error.retryable(), expected, "{error}");
        }
    }
}
