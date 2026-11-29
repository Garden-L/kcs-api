use std::{collections::BTreeMap, time::Duration};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub enum Dataset { HsTotal, HsCountry, NatureTotal, NatureCountry }
impl Dataset {
    pub fn source_id(self) -> &'static str { match self { Self::HsTotal => "kcs.hs.total", Self::HsCountry => "kcs.hs.country", Self::NatureTotal => "kcs.nature.total", Self::NatureCountry => "kcs.nature.country" } }
    pub fn is_nature(self) -> bool { matches!(self, Self::NatureTotal | Self::NatureCountry) }
    pub fn is_country(self) -> bool { matches!(self, Self::HsCountry | Self::NatureCountry) }
    fn endpoint(self) -> &'static str { match self { Self::HsTotal => "Itemtrade/getItemtradeList", Self::HsCountry => "nitemtrade/getNitemtradeList", Self::NatureTotal => "newtempertrade/getNewtempertradeList", Self::NatureCountry => "nnewtempertrade/getNnewtempertradeList" } }
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Partition { pub dataset: Dataset, pub period: String, #[serde(default)] pub end_period: Option<String>, pub category: Option<String>, pub country: Option<String>, pub direction: Option<String> }
#[derive(Debug, Clone)]
pub struct Page { pub request_json: String, pub raw: Vec<u8>, pub records: Vec<BTreeMap<String,String>> }
#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("invalid request: {0}")] Invalid(String),
    #[error("provider transport failed")] Transport,
    #[error("provider HTTP status {0}")] Http(u16),
    #[error("provider result code {0}")] Provider(String),
    #[error("invalid provider XML: {0}")] Xml(String),
}
impl Error { pub fn retryable(&self) -> bool { matches!(self, Self::Transport | Self::Http(429) | Self::Http(500..=599)) || matches!(self, Self::Provider(code) if ["04", "05", "22", "23"].contains(&code.as_str())) } }
pub struct Client { http: reqwest::Client, key: String, delay: Duration }
impl Client {
    pub fn new(key: String, delay_ms: u64) -> Result<Self, Error> {
        if key.trim().is_empty() { return Err(Error::Invalid("PUBLIC_DATA_SERVICE_KEY is empty".into())); }
        Ok(Self { http: reqwest::Client::builder().timeout(Duration::from_secs(90)).build().map_err(|_| Error::Transport)?, key, delay: Duration::from_millis(delay_ms.max(9000)) })
    }
    pub async fn fetch(&self, partition: &Partition) -> Result<Vec<Page>, Error> {
        let p = partition;
        let month_index=|value:&str|->Result<i32,Error>{
            let parts=value.split_once('-').ok_or_else(||Error::Invalid("period must be YYYY-MM".into()))?;
            if parts.0.len()!=4 || parts.1.len()!=2 || !parts.0.bytes().chain(parts.1.bytes()).all(|v|v.is_ascii_digit()) { return Err(Error::Invalid("period must be YYYY-MM".into())); }
            let year=parts.0.parse::<i32>().map_err(|_|Error::Invalid("invalid year".into()))?;
            let month=parts.1.parse::<i32>().map_err(|_|Error::Invalid("invalid month".into()))?;
            if !(1..=12).contains(&month) { return Err(Error::Invalid("month must be between 01 and 12".into())); }
            Ok(year*12+month-1)
        };
        let start=month_index(&p.period)?;
        let end_period=p.end_period.as_deref().unwrap_or(p.period.as_str());
        let end=month_index(end_period)?;
        if end<start || end-start>11 { return Err(Error::Invalid("request period must be within one year".into())); }
        if p.dataset.is_country() && p.country.is_none() { return Err(Error::Invalid("country required".into())); }
        if p.dataset.is_nature() && !matches!(p.direction.as_deref(),Some("IMPORT" | "EXPORT")) { return Err(Error::Invalid("direction required".into())); }
        if matches!(p.dataset,Dataset::NatureCountry) && p.category.is_none() { return Err(Error::Invalid("category required".into())); }
        let mut params=BTreeMap::from([("strtYymm".to_owned(),p.period.replace('-',"")),("endYymm".to_owned(),end_period.replace('-',""))]);
        if let Some(c)=&p.category { params.insert(if p.dataset.is_nature(){"imexTmprUnfcClsfCd"}else{"hsSgn"}.into(),c.clone()); }
        if let Some(c)=&p.country { params.insert("cntyCd".into(),c.clone()); }
        if let Some(d)=&p.direction { params.insert("imexTpcd".into(),if d=="IMPORT"{"2"}else{"1"}.into()); }
        tokio::time::sleep(self.delay).await;
        let response=self.http.get(format!("https://apis.data.go.kr/1220000/{}",p.dataset.endpoint())).query(&params).query(&[("serviceKey",&self.key)]).send().await.map_err(|_|Error::Transport)?;
        if !response.status().is_success() { return Err(Error::Http(response.status().as_u16())); }
        let raw=response.bytes().await.map_err(|_|Error::Transport)?.to_vec();
        let (records,_)=parse(&raw)?;
        Ok(vec![Page{request_json:serde_json::to_string(&params).map_err(|e|Error::Invalid(e.to_string()))?,raw,records}])
    }
}
pub fn parse(raw:&[u8])->Result<(Vec<BTreeMap<String,String>>,Option<usize>),Error>{
    let text=std::str::from_utf8(raw).map_err(|e|Error::Xml(e.to_string()))?;
    let doc=roxmltree::Document::parse(text).map_err(|e|Error::Xml(e.to_string()))?;
    let field=|name:&str|doc.descendants().find(|n|n.is_element()&&n.tag_name().name()==name).and_then(|n|n.text());
    let code=field("resultCode").or_else(||field("returnReasonCode")).ok_or_else(||Error::Xml("missing result code".into()))?;
    if !matches!(code.trim(),"00"|"0000") { return Err(Error::Provider(code.trim().into())); }
    let total=field("totalCount").and_then(|v|v.parse().ok());
    let records=doc.descendants().filter(|n|n.is_element()&&n.tag_name().name()=="item").map(|item|item.children().filter(|n|n.is_element()).map(|n|(n.tag_name().name().to_owned(),n.text().unwrap_or("").trim().to_owned())).collect()).collect();
    Ok((records,total))
}
