use std::time::Duration;

use crate::{Error, Page, Partition, parse};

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
            .timeout(Duration::from_secs(90))
            .build()
            .map_err(|_| Error::Transport)?;
        Ok(Self {
            http,
            key,
            delay: Duration::from_millis(delay_ms.max(9000)),
        })
    }

    pub async fn fetch(&self, partition: &Partition) -> Result<Vec<Page>, Error> {
        let params = partition.parameters()?;
        tokio::time::sleep(self.delay).await;
        let response = self
            .http
            .get(format!(
                "https://apis.data.go.kr/1220000/{}",
                partition.dataset.endpoint()
            ))
            .query(&params)
            .query(&[("serviceKey", &self.key)])
            .send()
            .await
            .map_err(|_| Error::Transport)?;
        if !response.status().is_success() {
            return Err(Error::Http(response.status().as_u16()));
        }
        let raw = response
            .bytes()
            .await
            .map_err(|_| Error::Transport)?
            .to_vec();
        let (records, _) = parse(&raw)?;
        let request_json =
            serde_json::to_string(&params).map_err(|error| Error::Invalid(error.to_string()))?;
        Ok(vec![Page {
            request_json,
            raw,
            records,
        }])
    }
}
