use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::Error;

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub enum Dataset {
    HsTotal,
    HsCountry,
    NatureTotal,
    NatureCountry,
}

impl Dataset {
    pub fn source_id(self) -> &'static str {
        match self {
            Self::HsTotal => "kcs.hs.total",
            Self::HsCountry => "kcs.hs.country",
            Self::NatureTotal => "kcs.nature.total",
            Self::NatureCountry => "kcs.nature.country",
        }
    }

    pub fn is_nature(self) -> bool {
        matches!(self, Self::NatureTotal | Self::NatureCountry)
    }

    pub fn is_country(self) -> bool {
        matches!(self, Self::HsCountry | Self::NatureCountry)
    }

    pub(crate) fn endpoint(self) -> &'static str {
        match self {
            Self::HsTotal => "Itemtrade/getItemtradeList",
            Self::HsCountry => "nitemtrade/getNitemtradeList",
            Self::NatureTotal => "newtempertrade/getNewtempertradeList",
            Self::NatureCountry => "nnewtempertrade/getNnewtempertradeList",
        }
    }

    pub(crate) fn category_param(self) -> &'static str {
        if self.is_nature() {
            "imexTmprUnfcClsfCd"
        } else {
            "hsSgn"
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Partition {
    pub dataset: Dataset,
    pub period: String,
    #[serde(default)]
    pub end_period: Option<String>,
    pub category: Option<String>,
    pub country: Option<String>,
    pub direction: Option<String>,
}

impl Partition {
    pub(crate) fn parameters(&self) -> Result<BTreeMap<String, String>, Error> {
        let (start, end) = self.period_range()?;
        let country = self.validated_country()?;
        if matches!(self.dataset, Dataset::NatureCountry)
            && self.category.as_deref().is_none_or(str::is_empty)
        {
            return Err(Error::Invalid("category required".into()));
        }
        let direction_code = self.validated_direction()?;

        let mut params = BTreeMap::from([
            ("strtYymm".to_owned(), start.api_value()),
            ("endYymm".to_owned(), end.api_value()),
        ]);
        if let Some(category) = &self.category {
            params.insert(self.dataset.category_param().into(), category.clone());
        }
        if let Some(country) = country {
            params.insert("cntyCd".into(), country.to_owned());
        }
        if let Some(code) = direction_code {
            params.insert("imexTpcd".into(), code.into());
        }
        Ok(params)
    }

    fn period_range(&self) -> Result<(YearMonth, YearMonth), Error> {
        let start = YearMonth::parse(&self.period)?;
        let end = match self.end_period.as_deref() {
            Some(value) => YearMonth::parse(value)?,
            None => start,
        };
        if !(0..=11).contains(&end.months_since(start)) {
            return Err(Error::Invalid(
                "request period must be within one year".into(),
            ));
        }
        Ok((start, end))
    }

    fn validated_country(&self) -> Result<Option<&str>, Error> {
        match (self.dataset.is_country(), self.country.as_deref()) {
            (true, None | Some("")) => Err(Error::Invalid("country required".into())),
            (true, Some(country)) => Ok(Some(country)),
            (false, Some(_)) => Err(Error::Invalid(
                "country is not supported by this dataset".into(),
            )),
            (false, None) => Ok(None),
        }
    }

    fn validated_direction(&self) -> Result<Option<&'static str>, Error> {
        match (self.dataset.is_nature(), self.direction.as_deref()) {
            (true, Some("EXPORT")) => Ok(Some("1")),
            (true, Some("IMPORT")) => Ok(Some("2")),
            (true, _) => Err(Error::Invalid("direction must be IMPORT or EXPORT".into())),
            (false, None) => Ok(None),
            (false, Some(_)) => Err(Error::Invalid(
                "direction is not supported by this dataset".into(),
            )),
        }
    }
}

#[derive(Clone, Copy)]
struct YearMonth {
    year: u16,
    month: u8,
}

impl YearMonth {
    fn api_value(self) -> String {
        format!("{:04}{:02}", self.year, self.month)
    }

    fn parse(value: &str) -> Result<Self, Error> {
        let (year, month) = value
            .split_once('-')
            .ok_or_else(|| Error::Invalid("period must be YYYY-MM".into()))?;
        if year.len() != 4
            || month.len() != 2
            || !year
                .bytes()
                .chain(month.bytes())
                .all(|digit| digit.is_ascii_digit())
        {
            return Err(Error::Invalid("period must be YYYY-MM".into()));
        }
        let year = year
            .parse()
            .map_err(|_| Error::Invalid("invalid year".into()))?;
        let month = month
            .parse()
            .map_err(|_| Error::Invalid("invalid month".into()))?;
        if !(1..=12).contains(&month) {
            return Err(Error::Invalid("month must be between 01 and 12".into()));
        }
        Ok(Self { year, month })
    }

    fn months_since(self, earlier: Self) -> i32 {
        (i32::from(self.year) - i32::from(earlier.year)) * 12 + i32::from(self.month)
            - i32::from(earlier.month)
    }
}

#[cfg(test)]
mod tests {
    use super::{Dataset, Partition};

    fn partition(dataset: Dataset) -> Partition {
        Partition {
            dataset,
            period: "2025-01".into(),
            end_period: Some("2025-12".into()),
            category: None,
            country: None,
            direction: None,
        }
    }

    #[test]
    fn maps_hs_request_parameters() {
        let mut request = partition(Dataset::HsCountry);
        request.category = Some("0101".into());
        request.country = Some("US".into());

        let params = request.parameters().unwrap();
        assert_eq!(params["strtYymm"], "202501");
        assert_eq!(params["endYymm"], "202512");
        assert_eq!(params["hsSgn"], "0101");
        assert_eq!(params["cntyCd"], "US");
    }

    #[test]
    fn rejects_periods_longer_than_twelve_months() {
        let mut request = partition(Dataset::HsTotal);
        request.end_period = Some("2026-01".into());

        assert!(request.parameters().is_err());
    }

    #[test]
    fn requires_nature_country_fields() {
        let mut request = partition(Dataset::NatureCountry);
        request.country = Some("US".into());
        request.direction = Some("IMPORT".into());
        assert!(request.parameters().is_err());

        request.category = Some("01".into());
        let params = request.parameters().unwrap();
        assert_eq!(params["imexTmprUnfcClsfCd"], "01");
        assert_eq!(params["imexTpcd"], "2");
    }

    #[test]
    fn rejects_unsupported_or_invalid_filters() {
        let mut hs = partition(Dataset::HsTotal);
        hs.direction = Some("INVALID".into());
        assert!(hs.parameters().is_err());

        let mut nature = partition(Dataset::NatureTotal);
        nature.direction = Some("INVALID".into());
        assert!(nature.parameters().is_err());

        nature.direction = Some("EXPORT".into());
        assert_eq!(nature.parameters().unwrap()["imexTpcd"], "1");
    }

    #[test]
    fn preserves_direction_validation_messages() {
        let mut hs = partition(Dataset::HsTotal);
        hs.direction = Some("EXPORT".into());
        assert_eq!(
            hs.parameters().unwrap_err().to_string(),
            "invalid request: direction is not supported by this dataset"
        );

        let mut nature = partition(Dataset::NatureTotal);
        assert_eq!(
            nature.parameters().unwrap_err().to_string(),
            "invalid request: direction must be IMPORT or EXPORT"
        );
        nature.direction = Some("INVALID".into());
        assert_eq!(
            nature.parameters().unwrap_err().to_string(),
            "invalid request: direction must be IMPORT or EXPORT"
        );
    }

    #[test]
    fn preserves_validation_errors_and_optional_parameters() {
        let mut request = partition(Dataset::HsTotal);
        request.country = Some("US".into());
        assert_eq!(
            request.parameters().unwrap_err().to_string(),
            "invalid request: country is not supported by this dataset"
        );

        request.country = None;
        let params = request.parameters().unwrap();
        assert_eq!(params.len(), 2);
        assert_eq!(params["strtYymm"], "202501");
        assert_eq!(params["endYymm"], "202512");
    }

    #[test]
    fn dataset_routes_and_direction_rules() {
        let cases = [
            (Dataset::HsTotal, "Itemtrade/getItemtradeList", false, false),
            (
                Dataset::HsCountry,
                "nitemtrade/getNitemtradeList",
                true,
                false,
            ),
            (
                Dataset::NatureTotal,
                "newtempertrade/getNewtempertradeList",
                false,
                true,
            ),
            (
                Dataset::NatureCountry,
                "nnewtempertrade/getNnewtempertradeList",
                true,
                true,
            ),
        ];

        for (dataset, endpoint, needs_country, needs_direction) in cases {
            assert_eq!(dataset.endpoint(), endpoint);
            let mut request = partition(dataset);
            if needs_country {
                request.country = Some("US".into());
            }
            if needs_direction {
                request.direction = Some("EXPORT".into());
            }
            if matches!(dataset, Dataset::NatureCountry) {
                request.category = Some("01".into());
            }

            let params = request.parameters().unwrap();
            assert_eq!(params.contains_key("cntyCd"), needs_country);
            assert_eq!(params.contains_key("imexTpcd"), needs_direction);
        }
    }

    #[test]
    fn preserves_month_format_and_range_boundaries() {
        let mut request = partition(Dataset::HsTotal);
        request.period = "0000-01".into();
        request.end_period = Some("0000-12".into());
        let params = request.parameters().unwrap();
        assert_eq!(params["strtYymm"], "000001");
        assert_eq!(params["endYymm"], "000012");

        request.end_period = Some("0001-01".into());
        assert_eq!(
            request.parameters().unwrap_err().to_string(),
            "invalid request: request period must be within one year"
        );

        request.end_period = Some("0000-00".into());
        assert_eq!(
            request.parameters().unwrap_err().to_string(),
            "invalid request: month must be between 01 and 12"
        );

        request.end_period = Some("0000-1".into());
        assert_eq!(
            request.parameters().unwrap_err().to_string(),
            "invalid request: period must be YYYY-MM"
        );
    }

    #[test]
    fn accepts_cross_year_and_single_month_periods() {
        let mut request = partition(Dataset::HsTotal);
        request.period = "2025-12".into();
        request.end_period = Some("2026-01".into());
        let params = request.parameters().unwrap();
        assert_eq!(params["strtYymm"], "202512");
        assert_eq!(params["endYymm"], "202601");

        request.end_period = None;
        let params = request.parameters().unwrap();
        assert_eq!(params["strtYymm"], "202512");
        assert_eq!(params["endYymm"], "202512");

        request.end_period = Some("2025-11".into());
        assert_eq!(
            request.parameters().unwrap_err().to_string(),
            "invalid request: request period must be within one year"
        );
    }
}
