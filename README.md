# apick-api (Rust)

에이픽(APICK) RESTful API를 Rust에서 호출하는 클라이언트입니다. 사업자·부동산·웹 데이터·문서 변환·OCR 등 217개 서비스를 메서드 호출로 쓸 수 있습니다.

A Rust client for the [APICK](https://apick.app) REST API: 217 services for Korean business, real-estate, web data, document and OCR use cases.

- 인증키는 [apick.app](https://apick.app) 에서 발급합니다. / Get an API key at apick.app.
- 서비스 목록과 요청·응답 필드는 [개발가이드](https://apick.app/dev_guide)를 보세요. / See the developer guide for fields.

## 설치 / Install

```toml
[dependencies]
apick-api = "1"
serde_json = "1"
```

HTTP 전송은 기본으로 ureq(rustls)를 씁니다. 직접 구현하려면 `default-features = false` 로 끄고 `Transport` 를 구현해 `ClientOptions::transport` 에 넘기세요.

## 사용 / Usage

```rust
use apick_api::{Body, Client, Error};
use serde_json::json;

fn main() -> Result<(), Error> {
    let client = Client::new("YOUR_API_KEY")?; // Client::from_env() 는 APICK_API_KEY 를 읽습니다.

    // JSON 서비스: Body::json / Body::json_str
    let page = client.web_scrape(&Body::json(&json!({ "url": "https://example.com" })))?;
    println!("{}", page.data);
    if let Some(cost) = page.cost {
        println!("cost: {}P", cost);
    }

    // 폼 서비스: Body::form().field(..) (파일은 .file(..))
    let address = client.search_address(&Body::form().field("keyword", "서울시청"))?;
    println!("{}", address.data);
    Ok(())
}
```

- 서비스 메서드 이름은 snake_case 입니다(`web_scrape`, `search_address`). 서비스 정의는 `apick_api::services` 에 있습니다.
- 이름 문자열로도 호출할 수 있습니다: `client.call_by_name("webScrape", &body)`.
- 서비스가 JSON 본문인지 폼 본문인지는 `ServiceDef::body` 로 알 수 있고, 맞지 않는 본문을 넘기면 요청을 보내기 전에 `Error::InvalidArgument` 가 납니다.
- 접수형 서비스는 `Body::json_str("{}").idempotency_key("작업-1")` 로 같은 작업의 중복 접수를 막습니다.
- PDF·이미지 같은 바이너리 응답은 `response.binary == true`, 본문은 `response.body`, 파일 이름은 `response.filename` 입니다.

## 오류 / Errors

호출 실패는 `Error::Api(ApiError)` 입니다. 메시지에는 키가 들어가지 않습니다.

| `code` | 의미 |
|---|---|
| `APICK_AUTH_ERROR` | 인증키가 잘못되었거나 권한이 없음 (HTTP 401) |
| `APICK_API_ERROR` | 서비스가 오류를 돌려줌. `service_code`·`retry_after`·`maintenance` 참고 |
| `APICK_TIMEOUT` | 시간 초과 (`ClientOptions::timeout`, 기본은 서비스별 값) |
| `APICK_NETWORK_ERROR` | 연결 실패 |
| `APICK_INVALID_RESPONSE` | JSON이 아닌 응답 |
| `APICK_PDF_PREPARING` | 접수는 됐지만 PDF가 아직 준비 중 — 잠시 뒤 다시 조회 |

## FAQ

**키는 어디에 보관하나요?** 코드에 넣지 말고 환경변수 `APICK_API_KEY` 를 쓰세요. `base_url` 은 HTTPS 만 허용하고, 리다이렉트는 따라가지 않습니다.

**비동기(async)는요?** 1.0 은 동기(blocking) 클라이언트입니다. tokio 에서는 `spawn_blocking` 으로 감싸거나, `Transport` 를 구현해 원하는 HTTP 클라이언트를 끼우세요.

**서비스가 추가되면?** `data/services.json` 을 갱신하고 `node tools/generate.js` 를 실행하면 `src/services.rs`·`src/methods.rs` 가 다시 만들어집니다.

## 라이선스 / License

MIT
