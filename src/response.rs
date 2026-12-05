use std::collections::BTreeMap;

use crate::Error;

pub type Records = Vec<BTreeMap<String, String>>;

#[derive(Debug, Clone)]
pub struct Page {
    pub request_json: String,
    pub raw: Vec<u8>,
    pub records: Records,
    /// 제공자가 알려준 전체 항목 수. 응답에 없으면 `None`입니다.
    pub total_count: Option<usize>,
}

pub fn parse(raw: &[u8]) -> Result<(Records, Option<usize>), Error> {
    let text = std::str::from_utf8(raw).map_err(|error| Error::Xml(error.to_string()))?;
    let document =
        roxmltree::Document::parse(text).map_err(|error| Error::Xml(error.to_string()))?;
    check_result_code(&document)?;
    let total = element_text(&document, "totalCount").and_then(|value| value.parse().ok());
    Ok((extract_items(&document), total))
}

fn element_text<'a>(document: &'a roxmltree::Document<'a>, name: &str) -> Option<&'a str> {
    document
        .descendants()
        .find(|node| node.is_element() && node.tag_name().name() == name)
        .and_then(|node| node.text())
}

fn check_result_code(document: &roxmltree::Document<'_>) -> Result<(), Error> {
    let code = element_text(document, "resultCode")
        .or_else(|| element_text(document, "returnReasonCode"))
        .ok_or_else(|| Error::Xml("missing result code".into()))?;
    if !matches!(code.trim(), "00" | "0000") {
        return Err(Error::Provider(code.trim().into()));
    }
    Ok(())
}

fn extract_items(document: &roxmltree::Document<'_>) -> Records {
    document
        .descendants()
        .filter(|node| node.is_element() && node.tag_name().name() == "item")
        .map(|item| {
            item.children()
                .filter(|node| node.is_element())
                .map(|field| {
                    (
                        field.tag_name().name().to_owned(),
                        field.text().unwrap_or("").trim().to_owned(),
                    )
                })
                .collect()
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::parse;
    use crate::Error;

    #[test]
    fn parses_successful_response() {
        let xml = br#"<response><resultCode>00</resultCode><totalCount>1</totalCount><items><item><hsSgn>0101</hsSgn><amount> 42 </amount></item></items></response>"#;
        let (records, total) = parse(xml).unwrap();

        assert_eq!(total, Some(1));
        assert_eq!(records.len(), 1);
        assert_eq!(records[0]["hsSgn"], "0101");
        assert_eq!(records[0]["amount"], "42");
    }

    #[test]
    fn reports_provider_result_code() {
        let xml = br#"<response><returnReasonCode>22</returnReasonCode></response>"#;
        assert!(matches!(parse(xml), Err(Error::Provider(code)) if code == "22"));
    }

    #[test]
    fn preserves_empty_and_multiple_item_results() {
        let empty =
            br#"<response><resultCode>0000</resultCode><totalCount>0</totalCount></response>"#;
        let (records, total) = parse(empty).unwrap();
        assert!(records.is_empty());
        assert_eq!(total, Some(0));

        let multiple = br#"<response><resultCode>00</resultCode><items><item><code>A</code></item><item><code>B</code><amount> 2 </amount></item></items></response>"#;
        let (records, total) = parse(multiple).unwrap();
        assert_eq!(total, None);
        assert_eq!(records.len(), 2);
        assert_eq!(records[0]["code"], "A");
        assert_eq!(records[1]["code"], "B");
        assert_eq!(records[1]["amount"], "2");
    }
}
