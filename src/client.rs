use std::collections::BTreeMap;
use std::time::Duration;

use crate::{Error, Page, Partition, parse};

const BASE_URL: &str = "https://apis.data.go.kr/1220000";
const REQUEST_TIMEOUT: Duration = Duration::from_secs(90);
const MIN_DELAY_MS: u64 = 9000;

pub struct Client {
    http: reqwest::Client,
    key: String,
    delay: Duration,
}

impl Client {
    pub fn new(key: String, delay_ms: u64) -> Result<Self, Error> {
        if key.trim().is_empty() {
            return Err(Error::Invalid("PUBLIC_DATA_SERVICE_KEY is empty".into()));
        }
        let http = reqwest::Client::builder()
            .timeout(REQUEST_TIMEOUT)
            .build()
            .map_err(|_| Error::Transport)?;
        Ok(Self {
            http,
            key,
            delay: Duration::from_millis(delay_ms.max(MIN_DELAY_MS)),
        })
    }

    pub async fn fetch(&self, partition: &Partition) -> Result<Vec<Page>, Error> {
        let params = partition.parameters()?;
        let raw = self
            .get_bytes(partition.dataset.endpoint(), &params)
            .await?;
        let (records, _) = parse(&raw)?;
        let request_json =
            serde_json::to_string(&params).map_err(|error| Error::Invalid(error.to_string()))?;
        Ok(vec![Page {
            request_json,
            raw,
            records,
        }])
    }

    pub(crate) async fn get_bytes(
        &self,
        endpoint: &str,
        params: &BTreeMap<String, String>,
    ) -> Result<Vec<u8>, Error> {
        tokio::time::sleep(self.delay).await;
        let response = self
            .http
            .get(format!("{BASE_URL}/{endpoint}"))
            .query(params)
            .query(&[("serviceKey", &self.key)])
            .send()
            .await
            .map_err(|_| Error::Transport)?;
        if !response.status().is_success() {
            return Err(Error::Http(response.status().as_u16()));
        }
        response
            .bytes()
            .await
            .map(|bytes| bytes.to_vec())
            .map_err(|_| Error::Transport)
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::Client;
    use crate::Error;

    #[test]
    fn validates_service_key_and_enforces_minimum_delay() {
        assert!(matches!(Client::new("".into(), 0), Err(Error::Invalid(_))));
        assert!(matches!(
            Client::new("   ".into(), 0),
            Err(Error::Invalid(_))
        ));

        let client = Client::new("test-key".into(), 100).unwrap();
        assert_eq!(client.delay, Duration::from_millis(9000));
    }
}
