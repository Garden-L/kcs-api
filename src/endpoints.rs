//! 공공데이터포털의 네 API에 각각 대응하는 요청 타입.

use crate::{Dataset, Direction, Partition};

#[derive(Debug, Clone)]
struct Months {
    start: String,
    end: Option<String>,
}

impl Months {
    fn new(start: impl Into<String>) -> Self {
        Self {
            start: start.into(),
            end: None,
        }
    }

    fn through(&mut self, end: impl Into<String>) {
        self.end = Some(end.into());
    }

    fn partition(&self, dataset: Dataset) -> Partition {
        Partition {
            dataset,
            period: self.start.clone(),
            end_period: self.end.clone(),
            category: None,
            country: None,
            direction: None,
        }
    }
}

/// `Itemtrade/getItemtradeList`: 품목별 수출입실적.
#[derive(Debug, Clone)]
pub struct ItemtradeRequest {
    months: Months,
    hs_code: Option<String>,
}

impl ItemtradeRequest {
    pub fn new(start_month: impl Into<String>) -> Self {
        Self {
            months: Months::new(start_month),
            hs_code: None,
        }
    }

    pub fn through(mut self, end_month: impl Into<String>) -> Self {
        self.months.through(end_month);
        self
    }

    pub fn with_hs_code(mut self, hs_code: impl Into<String>) -> Self {
        self.hs_code = Some(hs_code.into());
        self
    }

    pub(crate) fn partition(&self) -> Partition {
        let mut partition = self.months.partition(Dataset::HsTotal);
        partition.category = self.hs_code.clone();
        partition
    }
}

/// `nitemtrade/getNitemtradeList`: 품목별 국가별 수출입실적.
#[derive(Debug, Clone)]
pub struct NitemtradeRequest {
    months: Months,
    country_code: String,
    hs_code: Option<String>,
}

impl NitemtradeRequest {
    pub fn new(start_month: impl Into<String>, country_code: impl Into<String>) -> Self {
        Self {
            months: Months::new(start_month),
            country_code: country_code.into(),
            hs_code: None,
        }
    }

    pub fn through(mut self, end_month: impl Into<String>) -> Self {
        self.months.through(end_month);
        self
    }

    pub fn with_hs_code(mut self, hs_code: impl Into<String>) -> Self {
        self.hs_code = Some(hs_code.into());
        self
    }

    pub(crate) fn partition(&self) -> Partition {
        let mut partition = self.months.partition(Dataset::HsCountry);
        partition.country = Some(self.country_code.clone());
        partition.category = self.hs_code.clone();
        partition
    }
}

/// `newtempertrade/getNewtempertradeList`: 신성질별 수출입실적.
#[derive(Debug, Clone)]
pub struct NewtempertradeRequest {
    months: Months,
    direction: Direction,
    classification_code: Option<String>,
}

impl NewtempertradeRequest {
    pub fn new(start_month: impl Into<String>, direction: Direction) -> Self {
        Self {
            months: Months::new(start_month),
            direction,
            classification_code: None,
        }
    }

    pub fn through(mut self, end_month: impl Into<String>) -> Self {
        self.months.through(end_month);
        self
    }

    pub fn with_classification_code(mut self, code: impl Into<String>) -> Self {
        self.classification_code = Some(code.into());
        self
    }

    pub(crate) fn partition(&self) -> Partition {
        let mut partition = self.months.partition(Dataset::NatureTotal);
        partition.direction = Some(self.direction.as_str().into());
        partition.category = self.classification_code.clone();
        partition
    }
}

/// `nnewtempertrade/getNnewtempertradeList`: 신성질별 국가별 수출입실적.
#[derive(Debug, Clone)]
pub struct NnewtempertradeRequest {
    months: Months,
    direction: Direction,
    classification_code: String,
    country_code: String,
}

impl NnewtempertradeRequest {
    pub fn new(
        start_month: impl Into<String>,
        direction: Direction,
        classification_code: impl Into<String>,
        country_code: impl Into<String>,
    ) -> Self {
        Self {
            months: Months::new(start_month),
            direction,
            classification_code: classification_code.into(),
            country_code: country_code.into(),
        }
    }

    pub fn through(mut self, end_month: impl Into<String>) -> Self {
        self.months.through(end_month);
        self
    }

    pub(crate) fn partition(&self) -> Partition {
        let mut partition = self.months.partition(Dataset::NatureCountry);
        partition.direction = Some(self.direction.as_str().into());
        partition.category = Some(self.classification_code.clone());
        partition.country = Some(self.country_code.clone());
        partition
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn request_types_match_their_documented_endpoint_parameters() {
        let hs = ItemtradeRequest::new("2025-01")
            .through("2025-12")
            .with_hs_code("0101");
        assert_eq!(
            hs.partition().dataset.endpoint(),
            "Itemtrade/getItemtradeList"
        );
        let params = hs.partition().parameters().unwrap();
        assert_eq!(params["strtYymm"], "202501");
        assert_eq!(params["endYymm"], "202512");
        assert_eq!(params["hsSgn"], "0101");

        let hs_country = NitemtradeRequest::new("2025-01", "US").with_hs_code("0101");
        assert_eq!(
            hs_country.partition().dataset.endpoint(),
            "nitemtrade/getNitemtradeList"
        );
        assert_eq!(hs_country.partition().parameters().unwrap()["cntyCd"], "US");

        let nature = NewtempertradeRequest::new("2025-01", Direction::Export);
        assert_eq!(
            nature.partition().dataset.endpoint(),
            "newtempertrade/getNewtempertradeList"
        );
        let params = nature.partition().parameters().unwrap();
        assert_eq!(params["imexTpcd"], "1");
        assert!(!params.contains_key("imexTmprUnfcClsfCd"));

        let nature_country =
            NnewtempertradeRequest::new("2025-01", Direction::Import, "11010101", "US");
        assert_eq!(
            nature_country.partition().dataset.endpoint(),
            "nnewtempertrade/getNnewtempertradeList"
        );
        let params = nature_country.partition().parameters().unwrap();
        assert_eq!(params["imexTpcd"], "2");
        assert_eq!(params["imexTmprUnfcClsfCd"], "11010101");
        assert_eq!(params["cntyCd"], "US");
    }

    #[test]
    fn required_nature_country_code_is_validated() {
        let request = NnewtempertradeRequest::new("2025-01", Direction::Import, "", "US");
        assert!(request.partition().parameters().is_err());
    }
}
