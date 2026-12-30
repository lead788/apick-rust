//! 에이픽(APICK) RESTful API 클라이언트.
//!
//! ```no_run
//! use apick_api::{Body, Client};
//!
//! let client = Client::new("YOUR_API_KEY")?;
//! let page = client.web_scrape(&Body::json_str(r#"{"url":"https://example.com"}"#))?;
//! println!("{}", page.data);
//! # Ok::<(), apick_api::Error>(())
//! ```

use std::collections::BTreeMap;
use std::fmt;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde_json::Value;

mod methods;
pub mod services;
mod transport;

pub use transport::{HttpRequest, HttpResponse, Transport, TransportError};
#[cfg(feature = "ureq-transport")]
pub use transport::UreqTransport;

/// 크레이트 버전.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
/// 기본 서버 주소.
pub const DEFAULT_BASE_URL: &str = "https://apick.app";

const DEFAULT_TIMEOUT_MS: u64 = 30_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Method {
    Get,
    Post,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BodyKind {
    Json,
    Form,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OutputKind {
    Json,
    Binary,
    /// 응답에 따라 파일 또는 JSON 을 돌려준다.
    Auto,
}

/// 서비스 하나의 정의(자동 생성).
#[derive(Debug)]
pub struct ServiceDef {
    pub name: &'static str,
    pub endpoint: &'static str,
    pub method: Method,
    pub body: BodyKind,
    pub output: OutputKind,
    /// 서비스별 기본 시간 제한(ms). 0 이면 30초.
    pub timeout_ms: u64,
    pub filename: Option<&'static str>,
}

// ---------------------------------------------------------------- 오류

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Maintenance {
    pub window: String,
    pub start_at: Option<String>,
    pub end_at: Option<String>,
}

/// 서비스 호출이 실패했을 때의 오류. 메시지에는 키가 들어가지 않는다.
#[derive(Clone, Debug)]
pub struct ApiError {
    /// `APICK_AUTH_ERROR`, `APICK_API_ERROR`, `APICK_TIMEOUT`, `APICK_NETWORK_ERROR`,
    /// `APICK_INVALID_RESPONSE`, `APICK_PDF_PREPARING`
    pub code: String,
    pub message: String,
    pub status: u16,
    /// 서비스가 준 오류 코드.
    pub service_code: Option<String>,
    /// `Retry-After` 초.
    pub retry_after: Option<u64>,
    pub maintenance: Option<Maintenance>,
}

impl ApiError {
    fn new(code: &str, message: impl Into<String>, status: u16) -> Self {
        ApiError {
            code: code.to_string(),
            message: message.into(),
            status,
            service_code: None,
            retry_after: None,
            maintenance: None,
        }
    }
}

impl fmt::Display for ApiError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "[{}] {}", self.code, self.message)
    }
}

impl std::error::Error for ApiError {}

#[derive(Clone, Debug)]
pub enum Error {
    /// 서버 호출 결과 오류.
    Api(ApiError),
    /// 호출 전에 잡아낸 잘못된 인자(키 없음, http 주소, 서비스와 맞지 않는 본문 등).
    InvalidArgument(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Api(e) => e.fmt(f),
            Error::InvalidArgument(m) => write!(f, "invalid argument: {}", m),
        }
    }
}

impl std::error::Error for Error {}

impl From<ApiError> for Error {
    fn from(e: ApiError) -> Self {
        Error::Api(e)
    }
}

impl Error {
    /// API 오류면 코드를 돌려준다.
    pub fn code(&self) -> Option<&str> {
        match self {
            Error::Api(e) => Some(&e.code),
            Error::InvalidArgument(_) => None,
        }
    }
}

fn invalid<T>(message: impl Into<String>) -> Result<T, Error> {
    Err(Error::InvalidArgument(message.into()))
}

// ---------------------------------------------------------------- 요청 본문

#[derive(Clone, Debug)]
struct Field {
    name: String,
    value: Vec<u8>,
    /// 비어 있지 않으면 파일 필드.
    filename: String,
    content_type: String,
}

#[derive(Clone, Debug)]
enum Content {
    None,
    Json(String),
    Form(Vec<Field>),
}

/// 요청 본문. JSON 서비스에는 [`Body::json`]·[`Body::json_str`], 폼 서비스에는 [`Body::form`] 을 쓴다.
#[derive(Clone, Debug)]
pub struct Body {
    content: Content,
    idempotency: Option<String>,
    misuse: Option<String>,
}

impl Default for Body {
    fn default() -> Self {
        Body::none()
    }
}

impl Body {
    /// 본문 없음. JSON 서비스에는 `{}` 가 간다.
    pub fn none() -> Self {
        Body { content: Content::None, idempotency: None, misuse: None }
    }

    pub fn json(value: &Value) -> Self {
        Body { content: Content::Json(value.to_string()), idempotency: None, misuse: None }
    }

    pub fn json_str(text: &str) -> Self {
        Body { content: Content::Json(text.to_string()), idempotency: None, misuse: None }
    }

    /// 빈 폼. [`Body::field`]·[`Body::file`] 로 채운다. 중첩 값은 `list[0][name]` 처럼 이름에 대괄호 경로를 쓴다.
    pub fn form() -> Self {
        Body { content: Content::Form(Vec::new()), idempotency: None, misuse: None }
    }

    pub fn field(mut self, name: &str, value: &str) -> Self {
        self.push_field(Field {
            name: name.to_string(),
            value: value.as_bytes().to_vec(),
            filename: String::new(),
            content_type: String::new(),
        });
        self
    }

    /// 파일 필드(이미지·PDF 등).
    pub fn file(mut self, name: &str, filename: &str, content: Vec<u8>, content_type: &str) -> Self {
        if filename.is_empty() {
            self.misuse = Some("filename must not be empty".to_string());
            return self;
        }
        self.push_field(Field {
            name: name.to_string(),
            value: content,
            filename: filename.to_string(),
            content_type: content_type.to_string(),
        });
        self
    }

    /// 접수형 서비스에서 같은 작업을 다시 접수하지 않게 하는 멱등키(1~128자).
    pub fn idempotency_key(mut self, key: &str) -> Self {
        self.idempotency = Some(key.to_string());
        self
    }

    fn push_field(&mut self, field: Field) {
        match &mut self.content {
            Content::Form(fields) => fields.push(field),
            Content::None => self.content = Content::Form(vec![field]),
            Content::Json(_) => self.misuse = Some("a JSON body cannot take form fields".to_string()),
        }
    }
}

// ---------------------------------------------------------------- 응답

/// 성공 응답.
#[derive(Clone, Debug)]
pub struct Response {
    pub status: u16,
    pub content_type: String,
    /// 바이너리 응답의 파일 이름.
    pub filename: String,
    pub binary: bool,
    /// 원본 본문(JSON 이면 JSON 원문, 바이너리면 파일 바이트).
    pub body: Vec<u8>,
    pub headers: BTreeMap<String, String>,
    /// 응답 전체 JSON(바이너리면 `Null`).
    pub json: Value,
    /// 응답의 `data` 값(없으면 전체 JSON, 바이너리면 `Null`).
    pub data: Value,
    /// 청구 포인트.
    pub cost: Option<f64>,
    /// 처리 시간(ms).
    pub duration_ms: Option<f64>,
}

// ---------------------------------------------------------------- 클라이언트

/// 클라이언트 설정.
#[derive(Clone, Default)]
pub struct ClientOptions {
    /// 비워 두면 환경변수 `APICK_API_KEY` 를 읽는다.
    pub api_key: String,
    /// 기본 `https://apick.app`. HTTPS 만 허용한다.
    pub base_url: Option<String>,
    /// 지정하면 모든 서비스에 이 시간 제한을 쓴다.
    pub timeout: Option<Duration>,
    /// 지정하지 않으면 ureq 전송(`ureq-transport` 기능)을 쓴다.
    pub transport: Option<Arc<dyn Transport>>,
}

pub struct Client {
    api_key: String,
    base_url: String,
    timeout: Option<Duration>,
    transport: Arc<dyn Transport>,
}

impl Client {
    /// 키로 클라이언트를 만든다.
    pub fn new(api_key: &str) -> Result<Client, Error> {
        Client::with_options(ClientOptions { api_key: api_key.to_string(), ..ClientOptions::default() })
    }

    /// 환경변수 `APICK_API_KEY` 의 키를 쓴다.
    pub fn from_env() -> Result<Client, Error> {
        Client::with_options(ClientOptions::default())
    }

    pub fn with_options(options: ClientOptions) -> Result<Client, Error> {
        let mut api_key = options.api_key.trim().to_string();
        if api_key.is_empty() {
            if let Ok(env_key) = std::env::var("APICK_API_KEY") {
                api_key = env_key.trim().to_string();
            }
        }
        if api_key.is_empty() {
            return invalid("APICK API key is required (ClientOptions::api_key or APICK_API_KEY)");
        }
        if has_line_break(&api_key) {
            return invalid("API key must not contain line breaks");
        }

        let mut base = options.base_url.unwrap_or_else(|| DEFAULT_BASE_URL.to_string());
        if base.is_empty() {
            base = DEFAULT_BASE_URL.to_string();
        }
        if !base.to_ascii_lowercase().starts_with("https://") {
            return invalid("base_url must be an HTTPS URL");
        }
        let after_scheme = &base[8..];
        let authority = after_scheme.split('/').next().unwrap_or("");
        if authority.is_empty() || authority.contains('@') {
            return invalid("base_url must be an HTTPS URL without embedded credentials");
        }
        while base.ends_with('/') {
            base.pop();
        }

        let transport: Arc<dyn Transport> = match options.transport {
            Some(t) => t,
            None => default_transport()?,
        };

        Ok(Client { api_key, base_url: base, timeout: options.timeout, transport })
    }

    /// 서비스 이름(camelCase, 예 `webScrape`)으로 호출한다.
    pub fn call_by_name(&self, name: &str, body: &Body) -> Result<Response, Error> {
        for service in services::ALL.iter() {
            if service.name == name {
                return self.call(service, body);
            }
        }
        invalid(format!("unknown APICK service: {}", name))
    }

    /// 서비스 하나를 호출한다.
    pub fn call(&self, service: &ServiceDef, body: &Body) -> Result<Response, Error> {
        if let Some(m) = &body.misuse {
            return invalid(m.clone());
        }
        let is_get = service.method == Method::Get;

        let accept = if service.output == OutputKind::Json { "application/json" } else { "*/*" };
        let mut headers: Vec<(String, String)> = vec![
            ("Authorization".to_string(), format!("Bearer {}", self.api_key)),
            ("Accept".to_string(), accept.to_string()),
            ("User-Agent".to_string(), format!("apick-rust/{}", VERSION)),
        ];
        if let Some(key) = &body.idempotency {
            if key.is_empty() || key.len() > 128 || has_line_break(key) {
                return invalid("idempotency key must be 1 to 128 characters without line breaks");
            }
            if !is_get {
                headers.push(("X-Idempotency-Key".to_string(), key.clone()));
            }
        }

        let mut endpoint = service.endpoint.to_string();
        let mut query_fields: Vec<&Field> = match &body.content {
            Content::Form(fields) => fields.iter().collect(),
            _ => Vec::new(),
        };
        while let Some(open) = endpoint.find('{') {
            let close = match endpoint[open..].find('}') {
                Some(i) => open + i,
                None => break,
            };
            let name = endpoint[open + 1..close].to_string();
            let value = match query_fields.iter().position(|f| f.name == name) {
                Some(i) => String::from_utf8_lossy(&query_fields.remove(i).value).into_owned(),
                None => String::new(),
            };
            if value.is_empty() || value.len() > 128 || !value.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-') {
                return invalid(format!("{} is required and must be a plain identifier", name));
            }
            endpoint.replace_range(open..=close, &value);
        }
        let mut url = format!("{}{}", self.base_url, endpoint);
        let mut payload: Vec<u8> = Vec::new();
        if is_get {
            match &body.content {
                Content::Json(_) => return invalid(format!("{} takes query fields (Body::form)", service.name)),
                Content::Form(_) => url.push_str(&query_string(&query_fields)?),
                Content::None => {}
            }
        } else if service.body == BodyKind::Json {
            match &body.content {
                Content::Form(_) => return invalid(format!("{} expects a JSON body (Body::json)", service.name)),
                Content::Json(text) => payload = text.clone().into_bytes(),
                Content::None => payload = b"{}".to_vec(),
            }
            headers.push(("Content-Type".to_string(), "application/json".to_string()));
        } else {
            let fields: &[Field] = match &body.content {
                Content::Json(_) => return invalid(format!("{} expects form fields (Body::form)", service.name)),
                Content::Form(fields) => fields,
                Content::None => &[],
            };
            let boundary = make_boundary();
            payload = multipart(fields, &boundary)?;
            headers.push(("Content-Type".to_string(), format!("multipart/form-data; boundary={}", boundary)));
        }

        let timeout = match self.timeout {
            Some(t) => t,
            None => Duration::from_millis(if service.timeout_ms > 0 { service.timeout_ms } else { DEFAULT_TIMEOUT_MS }),
        };
        let request = HttpRequest { method: service.method, url, headers, body: payload, timeout };

        let raw = match self.transport.send(&request) {
            Ok(r) => r,
            Err(e) => {
                if e.timed_out {
                    return Err(ApiError::new(
                        "APICK_TIMEOUT",
                        format!("APICK request timed out after {} ms", timeout.as_millis()),
                        0,
                    )
                    .into());
                }
                return Err(ApiError::new("APICK_NETWORK_ERROR", self.redact(&e.message), 0).into());
            }
        };
        self.interpret(service, raw)
    }

    fn interpret(&self, service: &ServiceDef, raw: HttpResponse) -> Result<Response, Error> {
        let content_type_full = raw.headers.get("content-type").map(|v| v.to_ascii_lowercase()).unwrap_or_default();
        let is_json = content_type_full.contains("application/json") || content_type_full.contains("+json");
        let ok = (200..300).contains(&raw.status);
        let content_type = content_type_full.split(';').next().unwrap_or("").trim().to_string();

        if service.output != OutputKind::Json && !is_json && ok {
            let disposition = raw.headers.get("content-disposition").cloned().unwrap_or_default();
            return Ok(Response {
                status: raw.status,
                content_type,
                filename: parse_filename(&disposition, service.filename.unwrap_or("")),
                binary: true,
                body: raw.body,
                headers: raw.headers,
                json: Value::Null,
                data: Value::Null,
                cost: None,
                duration_ms: None,
            });
        }

        let parsed: Option<Value> = if raw.body.is_empty() { None } else { serde_json::from_slice(&raw.body).ok() };
        if !raw.body.is_empty() && parsed.is_none() {
            return Err(ApiError::new(
                "APICK_INVALID_RESPONSE",
                format!("APICK returned an unexpected response (HTTP {})", raw.status),
                raw.status,
            )
            .into());
        }

        let has_json = parsed.is_some();
        let root = parsed.unwrap_or(Value::Null);
        let api = root.get("api");
        let body_failed = truthy(path(&root, &["data", "error"]))
            || truthy(path(&root, &["result", "error"]))
            || matches!(api.and_then(|a| a.get("success")), Some(Value::Bool(false)));

        if has_json && service.output == OutputKind::Binary && ok && !body_failed {
            if path(&root, &["data", "pdf"]).and_then(Value::as_str) == Some("preparing") {
                let mut e = ApiError::new(
                    "APICK_PDF_PREPARING",
                    "APICK has accepted the job but the PDF is not ready yet",
                    raw.status,
                );
                e.service_code = Some("REGISTRY_PDF_PREPARING".to_string());
                return Err(e.into());
            }
        }

        if !ok || body_failed || service.output == OutputKind::Binary {
            let code = if raw.status == 401 { "APICK_AUTH_ERROR" } else { "APICK_API_ERROR" };
            let message = self.redact(&public_error_message(&root, "APICK request failed"));
            let mut e = ApiError::new(code, message, raw.status);
            e.service_code = ["code", "error_code"]
                .iter()
                .filter_map(|k| path(&root, &["data", *k]).and_then(Value::as_str))
                .find(|s| !s.is_empty())
                .or_else(|| path(&root, &["result", "error_code"]).and_then(Value::as_str))
                .map(|s| s.to_string());
            if let Some(window) = path(&root, &["data", "maintenance_window"]).and_then(Value::as_str) {
                if !window.is_empty() {
                    e.maintenance = Some(Maintenance {
                        window: window.to_string(),
                        start_at: path(&root, &["data", "maintenance_start"]).and_then(Value::as_str).map(String::from),
                        end_at: path(&root, &["data", "maintenance_end"]).and_then(Value::as_str).map(String::from),
                    });
                }
            }
            if let Some(retry) = raw.headers.get("retry-after").and_then(|v| v.trim().parse::<u64>().ok()) {
                if retry > 0 {
                    e.retry_after = Some(retry);
                }
            }
            return Err(e.into());
        }
        if !has_json {
            return Err(ApiError::new(
                "APICK_INVALID_RESPONSE",
                format!("APICK returned an unexpected response (HTTP {})", raw.status),
                raw.status,
            )
            .into());
        }

        let number = |key: &str| -> Option<f64> {
            api.and_then(|a| a.get(key))
                .and_then(Value::as_f64)
                .or_else(|| raw.headers.get(key).and_then(|h| h.trim().parse::<f64>().ok()))
        };
        let cost = number("cost");
        let duration_ms = number("ms");
        let data = root.get("data").cloned().unwrap_or_else(|| root.clone());
        Ok(Response {
            status: raw.status,
            content_type,
            filename: String::new(),
            binary: false,
            body: raw.body,
            headers: raw.headers,
            json: root,
            data,
            cost,
            duration_ms,
        })
    }

    fn redact(&self, text: &str) -> String {
        text.replace(&self.api_key, "***")
    }
}

#[cfg(feature = "ureq-transport")]
fn default_transport() -> Result<Arc<dyn Transport>, Error> {
    Ok(Arc::new(UreqTransport::new()))
}

#[cfg(not(feature = "ureq-transport"))]
fn default_transport() -> Result<Arc<dyn Transport>, Error> {
    invalid("no HTTP transport: enable the `ureq-transport` feature or pass ClientOptions::transport")
}

// ---------------------------------------------------------------- 도우미

fn has_line_break(s: &str) -> bool {
    s.contains('\r') || s.contains('\n')
}

fn path<'a>(root: &'a Value, keys: &[&str]) -> Option<&'a Value> {
    let mut current = root;
    for key in keys {
        current = current.get(*key)?;
    }
    Some(current)
}

fn truthy(value: Option<&Value>) -> bool {
    match value {
        None | Some(Value::Null) => false,
        Some(Value::Bool(b)) => *b,
        Some(Value::Number(n)) => n.as_f64().map(|f| f != 0.0).unwrap_or(true),
        Some(Value::String(s)) => !s.is_empty(),
        Some(_) => true,
    }
}

fn public_error_message(root: &Value, fallback: &str) -> String {
    let candidates = [
        path(root, &["data", "error"]),
        path(root, &["result", "error"]),
        root.get("error"),
        root.get("message"),
        root.get("msg"),
    ];
    for candidate in candidates.iter().flatten() {
        if let Some(text) = candidate.as_str() {
            let trimmed = text.trim();
            if !trimmed.is_empty() {
                return trimmed.to_string();
            }
        }
    }
    fallback.to_string()
}

fn percent_encode(input: &str) -> String {
    const HEX: &[u8; 16] = b"0123456789ABCDEF";
    let mut out = String::new();
    for &b in input.as_bytes() {
        if b.is_ascii_alphanumeric() || b == b'-' || b == b'_' || b == b'.' || b == b'~' {
            out.push(b as char);
        } else {
            out.push('%');
            out.push(HEX[(b >> 4) as usize] as char);
            out.push(HEX[(b & 15) as usize] as char);
        }
    }
    out
}

fn query_string(fields: &[&Field]) -> Result<String, Error> {
    let mut out = String::new();
    for f in fields {
        if !f.filename.is_empty() {
            return invalid("GET services cannot take file fields");
        }
        out.push(if out.is_empty() { '?' } else { '&' });
        out.push_str(&percent_encode(&f.name));
        out.push('=');
        out.push_str(&percent_encode(&String::from_utf8_lossy(&f.value)));
    }
    Ok(out)
}

static BOUNDARY_COUNTER: AtomicU64 = AtomicU64::new(0);

fn make_boundary() -> String {
    let nanos = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0);
    let n = BOUNDARY_COUNTER.fetch_add(1, Ordering::Relaxed);
    format!("----apick{:x}{:x}", nanos, n)
}

fn escape_quotes(s: &str) -> String {
    s.replace('"', "%22")
}

fn multipart(fields: &[Field], boundary: &str) -> Result<Vec<u8>, Error> {
    let mut out: Vec<u8> = Vec::new();
    for f in fields {
        if has_line_break(&f.name) || has_line_break(&f.filename) || has_line_break(&f.content_type) {
            return invalid("form field names, file names and content types must not contain line breaks");
        }
        out.extend_from_slice(format!("--{}\r\n", boundary).as_bytes());
        out.extend_from_slice(format!("Content-Disposition: form-data; name=\"{}\"", escape_quotes(&f.name)).as_bytes());
        if !f.filename.is_empty() {
            let ct = if f.content_type.is_empty() { "application/octet-stream" } else { f.content_type.as_str() };
            out.extend_from_slice(format!("; filename=\"{}\"\r\nContent-Type: {}", escape_quotes(&f.filename), ct).as_bytes());
        }
        out.extend_from_slice(b"\r\n\r\n");
        out.extend_from_slice(&f.value);
        out.extend_from_slice(b"\r\n");
    }
    out.extend_from_slice(format!("--{}--\r\n", boundary).as_bytes());
    Ok(out)
}

fn hex_value(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}

fn percent_decode(input: &str) -> String {
    let bytes = input.as_bytes();
    let mut out: Vec<u8> = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let (Some(hi), Some(lo)) = (hex_value(bytes[i + 1]), hex_value(bytes[i + 2])) {
                out.push(hi * 16 + lo);
                i += 3;
                continue;
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn parse_filename(disposition: &str, fallback: &str) -> String {
    let sanitize = |v: String| v.replace(['/', '\\'], "_");
    if let Some(pos) = disposition.find("filename*=UTF-8''") {
        let rest = &disposition[pos + 17..];
        let end = rest.find(';').unwrap_or(rest.len());
        return sanitize(percent_decode(&rest[..end]));
    }
    if let Some(pos) = disposition.find("filename=") {
        let mut rest = &disposition[pos + 9..];
        rest = rest.strip_prefix('"').unwrap_or(rest);
        let end = rest.find(|c: char| c == '"' || c == ';').unwrap_or(rest.len());
        return sanitize(rest[..end].trim().to_string());
    }
    fallback.to_string()
}
