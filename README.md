# kcs-api-client

관세청 공공데이터포털의 수출입실적 API 네 가지를 호출하는 Rust 라이브러리입니다. 각 API 이름에 대응하는 메서드와 요청 타입을 제공합니다.

## API별 호출

| 공공데이터포털 API | 클라이언트 메서드 | 요청 타입 | 공식 문서 |
| --- | --- | --- | --- |
| 품목별 수출입실적 | `get_itemtrade_list` | `ItemtradeRequest` | [15101609](https://www.data.go.kr/data/15101609/openapi.do) |
| 품목별 국가별 수출입실적 | `get_nitemtrade_list` | `NitemtradeRequest` | [15100475](https://www.data.go.kr/data/15100475/openapi.do) |
| 신성질별 수출입실적 | `get_newtempertrade_list` | `NewtempertradeRequest` | [15101616](https://www.data.go.kr/data/15101616/openapi.do) |
| 신성질별 국가별 수출입실적 | `get_nnewtempertrade_list` | `NnewtempertradeRequest` | [15101607](https://www.data.go.kr/data/15101607/openapi.do) |

`start_month`는 `YYYY-MM` 형식입니다. `through("YYYY-MM")`으로 종료 월을 지정하지 않으면 시작 월 한 달을 조회합니다. 요청 기간은 최대 12개월입니다. 품목별 API의 HS 코드는 2·4·6·10자리 숫자입니다. 국가별 API는 두 자리 대문자 국가코드를 사용합니다. 신성질별 API는 `Direction::Export` 또는 `Direction::Import`를 받으며, 국가별 신성질 API에서는 통합분류코드도 필수입니다.

## 사용 예제

```toml
[dependencies]
kcs-api-client = { path = "../kcs-api" }
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
```

```rust,no_run
use kcs_api_client::{
    Client, Direction, ItemtradeRequest, NewtempertradeRequest,
    NitemtradeRequest, NnewtempertradeRequest,
};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let key = std::env::var("PUBLIC_DATA_SERVICE_KEY")?;
    let client = Client::with_key(key)?;

    let request = ItemtradeRequest::new("2025-01")
        .through("2025-12")
        .with_hs_code("0101");
    let page = client.get_itemtrade_list(&request).await?;
    println!("품목별: {}건", page.records.len());

    let request = NitemtradeRequest::new("2025-01", "US")
        .with_hs_code("0101");
    let page = client.get_nitemtrade_list(&request).await?;
    println!("품목별 국가별: {}건", page.records.len());

    let request = NewtempertradeRequest::new("2025-01", Direction::Export)
        .with_classification_code("11010101");
    let page = client.get_newtempertrade_list(&request).await?;
    println!("신성질별: {:?}건", page.total_count);

    let request = NnewtempertradeRequest::new(
        "2025-01", Direction::Import, "11010101", "US",
    );
    let page = client.get_nnewtempertrade_list(&request).await?;
    println!("신성질별 국가별: {}건", page.records.len());
    Ok(())
}
```

`Page.records`에는 XML의 `<item>`별 필드명과 문자열 값이 들어 있습니다. `Page.raw`는 원본 XML, `Page.request_json`은 인증키를 제외한 요청 매개변수입니다. 제공자가 `<totalCount>`를 보낸 경우 `Page.total_count`에 담깁니다.

기존 `Client::new(service_key, delay_ms)`와 `Client::fetch(&partition)`도 유지합니다. `fetch`는 기존 계약대로 단일 `Page`가 있는 벡터를 반환합니다. `Client::with_key`는 기본 최소 간격 9초를 설정합니다. 공공데이터포털에서 발급받은 일반(디코딩) 서비스 키를 사용하세요.

```sh
cargo test
cargo fmt --check
cargo clippy --all-targets -- -D warnings
```
