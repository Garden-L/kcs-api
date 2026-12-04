# kcs-api

`kcs-api-client`는 관세청 공공데이터 API의 인증, 요청 매개변수, XML 응답 검증과 파싱을 담당하는 Rust 라이브러리입니다. 수집 작업 계획, 원문 보관, 데이터베이스 저장은 사용하는 쪽에서 처리합니다.

## 사용

`trade-collectors`와 같은 디렉터리에 이 저장소를 `kcs-api`라는 이름으로 배치하고 Cargo 경로 의존성으로 참조합니다.

```toml
kcs-api-client = { path = "../kcs-api" }
```

`Client::new(service_key, delay_ms)`로 클라이언트를 만들고 `Client::fetch(&partition).await`로 응답을 가져옵니다. `Partition`은 데이터셋, 시작 월(`YYYY-MM`), 선택적인 종료 월, 국가·분류·수출입 방향을 담습니다. 응답의 `Page`에는 인증키를 제외한 요청 매개변수, 원본 XML, 파싱된 항목이 있습니다. 요청 기간은 최대 12개월입니다.

품목별 데이터셋에서는 수출입 방향을 지정하지 않습니다. 신성질별 데이터셋은 `direction`에 `IMPORT` 또는 `EXPORT`를 지정해야 합니다. 국가별 데이터셋에는 `country`가 필요하며, 신성질별 국가별 데이터셋에는 `category`도 필요합니다. 지원하지 않는 필터나 잘못된 방향 값은 요청 전에 오류로 반환합니다.

```sh
cargo check
```
