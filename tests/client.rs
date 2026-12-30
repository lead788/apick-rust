//! 가짜 전송으로 요청 모양과 오류 처리를 검증한다. 네트워크가 필요 없다.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use apick_api::services::{self, ALL};
use apick_api::{
    Body, BodyKind, Client, ClientOptions, Error, HttpRequest, HttpResponse, Method, OutputKind, ServiceDef,
    Transport, TransportError,
};

type Handler = Box<dyn Fn(&HttpRequest) -> Result<HttpResponse, TransportError> + Send + Sync>;

struct Mock {
    last: Mutex<Option<HttpRequest>>,
    handler: Handler,
}

impl Transport for Mock {
    fn send(&self, request: &HttpRequest) -> Result<HttpResponse, TransportError> {
        *self.last.lock().unwrap() = Some(request.clone());
        (self.handler)(request)
    }
}

fn mock(handler: Handler) -> Arc<Mock> {
    Arc::new(Mock { last: Mutex::new(None), handler })
}

fn client_with(mock: &Arc<Mock>, key: &str) -> Client {
    let transport: Arc<dyn Transport> = mock.clone();
    Client::with_options(ClientOptions {
        api_key: key.to_string(),
        transport: Some(transport),
        ..ClientOptions::default()
    })
    .unwrap()
}

fn json_response(status: u16, body: &str, extra: &[(&str, &str)]) -> HttpResponse {
    let mut headers = BTreeMap::new();
    headers.insert("content-type".to_string(), "application/json; charset=utf-8".to_string());
    for (k, v) in extra {
        headers.insert(k.to_string(), v.to_string());
    }
    HttpResponse { status, headers, body: body.as_bytes().to_vec() }
}

fn ok_handler() -> Handler {
    Box::new(|_| Ok(json_response(200, r#"{"data":{"ok":true},"api":{"success":true}}"#, &[])))
}

fn find(pred: impl Fn(&ServiceDef) -> bool) -> &'static ServiceDef {
    ALL.iter().copied().find(|s| pred(s)).expect("조건에 맞는 서비스가 없다")
}

fn last(mock: &Arc<Mock>) -> HttpRequest {
    mock.last.lock().unwrap().clone().expect("요청이 없다")
}

fn header(req: &HttpRequest, name: &str) -> Option<String> {
    req.headers.iter().find(|(k, _)| k == name).map(|(_, v)| v.clone())
}

fn api_code(e: Error) -> String {
    e.code().unwrap_or("INVALID_ARGUMENT").to_string()
}

#[test]
fn service_list_is_complete_and_unique() {
    assert_eq!(ALL.len(), 730);
    let mut names: Vec<&str> = ALL.iter().map(|s| s.name).collect();
    names.sort_unstable();
    names.dedup();
    assert_eq!(names.len(), 730);
}

#[test]
fn constructor_validation() {
    let t: Arc<dyn Transport> = mock(ok_handler());
    let opts = |key: &str, base: Option<&str>| ClientOptions {
        api_key: key.to_string(),
        base_url: base.map(String::from),
        transport: Some(t.clone()),
        ..ClientOptions::default()
    };
    std::env::remove_var("APICK_API_KEY");
    assert!(matches!(Client::with_options(opts("", None)), Err(Error::InvalidArgument(_))));
    assert!(matches!(Client::with_options(opts("k", Some("http://apick.app"))), Err(Error::InvalidArgument(_))));
    assert!(matches!(Client::with_options(opts("k", Some("https://user:pw@apick.app"))), Err(Error::InvalidArgument(_))));
    assert!(matches!(Client::with_options(opts("k\nx", None)), Err(Error::InvalidArgument(_))));
    assert!(Client::with_options(opts("k", Some("https://apick.app/"))).is_ok());
}

#[test]
fn json_service_request_and_response() {
    let m = mock(Box::new(|_| {
        Ok(json_response(
            200,
            r#"{"data":{"title":"안녕","n":[1,2]},"api":{"success":true,"cost":30,"ms":123}}"#,
            &[],
        ))
    }));
    let client = client_with(&m, "test-key-123");
    let r = client.web_scrape(&Body::json_str(r#"{"url":"https://example.com"}"#)).unwrap();

    let req = last(&m);
    assert_eq!(req.method, Method::Post);
    assert_eq!(req.url, "https://apick.app/rest/web_scrape");
    assert_eq!(header(&req, "Authorization").as_deref(), Some("Bearer test-key-123"));
    assert_eq!(header(&req, "Content-Type").as_deref(), Some("application/json"));
    assert_eq!(req.body, br#"{"url":"https://example.com"}"#.to_vec());
    assert_eq!(r.status, 200);
    assert_eq!(r.cost, Some(30.0));
    assert_eq!(r.duration_ms, Some(123.0));
    assert_eq!(r.data["title"], "안녕");
    assert_eq!(r.data["n"][1], 2);

    client.web_scrape(&Body::none()).unwrap();
    assert_eq!(last(&m).body, b"{}".to_vec());
}

#[test]
fn form_service_builds_multipart() {
    let form = find(|s| s.body == BodyKind::Form && s.method == Method::Post && s.output == OutputKind::Json);
    let m = mock(ok_handler());
    let client = client_with(&m, "k1");
    let body = Body::form()
        .field("a", "1")
        .field("list[0][name]", "값")
        .file("image", "a.png", b"BYTES".to_vec(), "image/png");
    client.call(form, &body).unwrap();

    let req = last(&m);
    let ct = header(&req, "Content-Type").unwrap();
    assert!(ct.starts_with("multipart/form-data; boundary="));
    let text = String::from_utf8(req.body.clone()).unwrap();
    assert!(text.contains("name=\"a\"\r\n\r\n1\r\n"));
    assert!(text.contains("name=\"list[0][name]\"\r\n\r\n값\r\n"));
    assert!(text.contains("name=\"image\"; filename=\"a.png\"\r\nContent-Type: image/png\r\n\r\nBYTES\r\n"));

    // 종류가 맞지 않으면 보내지 않고 오류
    assert!(matches!(client.call(form, &Body::json_str("{}")), Err(Error::InvalidArgument(_))));
    let json_service = find(|s| s.body == BodyKind::Json && s.method == Method::Post);
    assert!(matches!(client.call(json_service, &Body::form().field("a", "b")), Err(Error::InvalidArgument(_))));
}

#[test]
fn get_service_uses_query_string() {
    let get = find(|s| s.method == Method::Get && s.output == OutputKind::Json && !s.endpoint.contains('{'));
    let m = mock(ok_handler());
    let client = client_with(&m, "k1");
    client.call(get, &Body::form().field("job_id", "a b&c")).unwrap();
    let req = last(&m);
    assert_eq!(req.method, Method::Get);
    assert!(req.body.is_empty());
    assert!(req.url.contains("?job_id=a%20b%26c"));
}

#[test]
fn idempotency_key_header() {
    let json_service = find(|s| s.body == BodyKind::Json && s.method == Method::Post);
    let m = mock(ok_handler());
    let client = client_with(&m, "k1");
    client.call(json_service, &Body::json_str("{}").idempotency_key("job-1")).unwrap();
    assert_eq!(header(&last(&m), "X-Idempotency-Key").as_deref(), Some("job-1"));
    let too_long = "x".repeat(129);
    assert!(client.call(json_service, &Body::json_str("{}").idempotency_key(&too_long)).is_err());
}

#[test]
fn error_classification() {
    let m = mock(Box::new(|_| Ok(json_response(401, r#"{"message":"bad key"}"#, &[]))));
    let client = client_with(&m, "k1");
    assert_eq!(api_code(client.web_scrape(&Body::none()).unwrap_err()), "APICK_AUTH_ERROR");

    let m = mock(Box::new(|_| {
        Ok(json_response(
            200,
            r#"{"data":{"error":"대상 없음","error_code":"NOT_FOUND","maintenance_window":"03:00-05:00","maintenance_start":"03:00","maintenance_end":"05:00"},"api":{"success":false}}"#,
            &[("retry-after", "7")],
        ))
    }));
    let client = client_with(&m, "k1");
    match client.web_scrape(&Body::none()).unwrap_err() {
        Error::Api(e) => {
            assert_eq!(e.code, "APICK_API_ERROR");
            assert_eq!(e.message, "대상 없음");
            assert_eq!(e.service_code.as_deref(), Some("NOT_FOUND"));
            assert_eq!(e.retry_after, Some(7));
            let maintenance = e.maintenance.unwrap();
            assert_eq!(maintenance.window, "03:00-05:00");
            assert_eq!(maintenance.end_at.as_deref(), Some("05:00"));
        }
        other => panic!("API 오류여야 한다: {:?}", other),
    }

    let m = mock(Box::new(|_| Ok(json_response(200, r#"{"data":{},"api":{"success":false}}"#, &[]))));
    assert_eq!(api_code(client_with(&m, "k1").web_scrape(&Body::none()).unwrap_err()), "APICK_API_ERROR");

    let m = mock(Box::new(|_| Ok(json_response(200, "not json", &[]))));
    assert_eq!(api_code(client_with(&m, "k1").web_scrape(&Body::none()).unwrap_err()), "APICK_INVALID_RESPONSE");
}

#[test]
fn network_errors_and_key_redaction() {
    let m = mock(Box::new(|_| Err(TransportError::new("connect failed for SECRET-KEY-XYZ"))));
    let client = client_with(&m, "SECRET-KEY-XYZ");
    match client.web_scrape(&Body::none()).unwrap_err() {
        Error::Api(e) => {
            assert_eq!(e.code, "APICK_NETWORK_ERROR");
            assert!(!e.message.contains("SECRET-KEY-XYZ"));
        }
        other => panic!("API 오류여야 한다: {:?}", other),
    }
    let m = mock(Box::new(|_| Err(TransportError::timeout("slow"))));
    assert_eq!(api_code(client_with(&m, "k1").web_scrape(&Body::none()).unwrap_err()), "APICK_TIMEOUT");
}

#[test]
fn binary_response_and_pdf_preparing() {
    let bin = find(|s| s.output == OutputKind::Binary && s.method == Method::Post);
    let body = if bin.body == BodyKind::Json { Body::json_str("{}") } else { Body::form().field("a", "b") };

    let m = mock(Box::new(|_| {
        let mut headers = BTreeMap::new();
        headers.insert("content-type".to_string(), "application/pdf".to_string());
        headers.insert(
            "content-disposition".to_string(),
            "attachment; filename*=UTF-8''%ED%8C%8C%EC%9D%BC.pdf".to_string(),
        );
        Ok(HttpResponse { status: 200, headers, body: b"%PDF-1.4".to_vec() })
    }));
    let r = client_with(&m, "k1").call(bin, &body).unwrap();
    assert!(r.binary);
    assert_eq!(r.body, b"%PDF-1.4".to_vec());
    assert_eq!(r.filename, "파일.pdf");
    assert_eq!(r.content_type, "application/pdf");

    let m = mock(Box::new(|_| {
        Ok(json_response(200, r#"{"data":{"pdf":"preparing","job_id":"j1"},"api":{"success":true}}"#, &[]))
    }));
    match client_with(&m, "k1").call(bin, &body).unwrap_err() {
        Error::Api(e) => {
            assert_eq!(e.code, "APICK_PDF_PREPARING");
            assert_eq!(e.service_code.as_deref(), Some("REGISTRY_PDF_PREPARING"));
        }
        other => panic!("API 오류여야 한다: {:?}", other),
    }
}

#[test]
fn call_by_name() {
    let m = mock(ok_handler());
    let client = client_with(&m, "k1");
    let r = client.call_by_name("webScrape", &Body::json_str("{}")).unwrap();
    assert_eq!(r.data["ok"], true);
    assert!(matches!(client.call_by_name("noSuchService", &Body::none()), Err(Error::InvalidArgument(_))));
    // 정의 상수로도 호출할 수 있다
    client.call(&services::WEB_SCRAPE, &Body::none()).unwrap();
}
