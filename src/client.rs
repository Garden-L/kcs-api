use std::collections::BTreeMap;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use crate::{
    Error, ItemtradeRequest, NewtempertradeRequest, NitemtradeRequest, NnewtempertradeRequest,
    Page, Partition, parse,
};

const BASE_URL: &str = "https://apis.data.go.kr/1220000";
const REQUEST_TIMEOUT: Duration = Duration::from_secs(90);
const MIN_DELAY_MS: u64 = 9000;

pub struct Client {
    http: reqwest::Client,
    key: String,
    delay: Duration,
    next_request_at: Mutex<Option<Instant>>,
}

impl Client {
    /// 기본 호출 간격(9초)을 사용하는 클라이언트를 만듭니다.
    pub fn with_key(key: impl Into<String>) -> Result<Self, Error> {
        Self::new(key.into(), MIN_DELAY_MS)
    }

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
            next_request_at: Mutex::new(None),
        })
    }

    pub async fn fetch(&self, partition: &Partition) -> Result<Vec<Page>, Error> {
        Ok(vec![self.fetch_page(partition).await?])
    }

    /// `Itemtrade/getItemtradeList`를 호출합니다.
    pub async fn get_itemtrade_list(&self, request: &ItemtradeRequest) -> Result<Page, Error> {
        self.fetch_page(&request.partition()).await
    }

    /// `nitemtrade/getNitemtradeList`를 호출합니다.
    pub async fn get_nitemtrade_list(&self, request: &NitemtradeRequest) -> Result<Page, Error> {
        self.fetch_page(&request.partition()).await
    }

    /// `newtempertrade/getNewtempertradeList`를 호출합니다.
    pub async fn get_newtempertrade_list(
        &self,
        request: &NewtempertradeRequest,
    ) -> Result<Page, Error> {
        self.fetch_page(&request.partition()).await
    }

    /// `nnewtempertrade/getNnewtempertradeList`를 호출합니다.
    pub async fn get_nnewtempertrade_list(
        &self,
        request: &NnewtempertradeRequest,
    ) -> Result<Page, Error> {
        self.fetch_page(&request.partition()).await
    }

    async fn fetch_page(&self, partition: &Partition) -> Result<Page, Error> {
        let params = partition.parameters()?;
        let raw = self
            .get_bytes(partition.dataset.endpoint(), &params)
            .await?;
        let (records, total_count) = parse(&raw)?;
        let request_json =
            serde_json::to_string(&params).map_err(|error| Error::Invalid(error.to_string()))?;
        Ok(Page {
            request_json,
            raw,
            records,
            total_count,
        })
    }

    pub(crate) async fn get_bytes(
        &self,
        endpoint: &str,
        params: &BTreeMap<String, String>,
    ) -> Result<Vec<u8>, Error> {
        tokio::time::sleep(self.reserve_delay()?).await;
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

    fn reserve_delay(&self) -> Result<Duration, Error> {
        let mut next = self.next_request_at.lock().map_err(|_| Error::Transport)?;
        let now = Instant::now();
        let start = next.map_or(now, |scheduled| scheduled.max(now));
        *next = Some(start + self.delay);
        Ok(start.saturating_duration_since(now))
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

    #[test]
    fn first_request_starts_immediately_and_following_requests_are_spaced() {
        let client = Client::with_key("test-key").unwrap();
        assert_eq!(client.reserve_delay().unwrap(), Duration::ZERO);
        let second = client.reserve_delay().unwrap();
        assert!(second >= Duration::from_millis(8990));
        assert!(second <= Duration::from_millis(9000));
    }
}
