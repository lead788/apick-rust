//! HTTP 전송 계층. 기본 구현은 ureq(rustls)이고, 시험이나 다른 HTTP 라이브러리는 [`Transport`] 를 구현해 끼운다.

use std::collections::BTreeMap;
use std::fmt;
use std::time::Duration;

use crate::Method;

/// 보낼 요청. URL 은 항상 https 이다.
#[derive(Clone, Debug)]
pub struct HttpRequest {
    pub method: Method,
    pub url: String,
    pub headers: Vec<(String, String)>,
    pub body: Vec<u8>,
    pub timeout: Duration,
}

/// 받은 응답. 헤더 이름은 소문자이다.
#[derive(Clone, Debug, Default)]
pub struct HttpResponse {
    pub status: u16,
    pub headers: BTreeMap<String, String>,
    pub body: Vec<u8>,
}

/// HTTP 응답을 받지 못한 경우(연결 실패·시간 초과).
#[derive(Clone, Debug)]
pub struct TransportError {
    pub message: String,
    pub timed_out: bool,
}

impl TransportError {
    pub fn new(message: impl Into<String>) -> Self {
        TransportError { message: message.into(), timed_out: false }
    }

    pub fn timeout(message: impl Into<String>) -> Self {
        TransportError { message: message.into(), timed_out: true }
    }
}

impl fmt::Display for TransportError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for TransportError {}

/// 요청 하나를 보내고 응답을 돌려주는 전송 계층.
pub trait Transport: Send + Sync {
    fn send(&self, request: &HttpRequest) -> Result<HttpResponse, TransportError>;
}

#[cfg(feature = "ureq-transport")]
pub use ureq_transport::UreqTransport;

#[cfg(feature = "ureq-transport")]
mod ureq_transport {
    use super::{HttpRequest, HttpResponse, Transport, TransportError};
    use crate::Method;
    use std::collections::BTreeMap;
    use std::io::Read;

    /// 응답 본문 상한(256MiB).
    const MAX_BODY_BYTES: u64 = 256 * 1024 * 1024;

    /// ureq 기반 전송. 리다이렉트를 따라가지 않는다.
    pub struct UreqTransport {
        agent: ureq::Agent,
    }

    impl UreqTransport {
        pub fn new() -> Self {
            UreqTransport { agent: ureq::AgentBuilder::new().redirects(0).build() }
        }
    }

    impl Default for UreqTransport {
        fn default() -> Self {
            Self::new()
        }
    }

    fn is_timeout(err: &(dyn std::error::Error + 'static)) -> bool {
        let mut current: Option<&(dyn std::error::Error + 'static)> = Some(err);
        while let Some(e) = current {
            if let Some(io) = e.downcast_ref::<std::io::Error>() {
                if matches!(io.kind(), std::io::ErrorKind::TimedOut | std::io::ErrorKind::WouldBlock) {
                    return true;
                }
            }
            current = e.source();
        }
        false
    }

    impl Transport for UreqTransport {
        fn send(&self, request: &HttpRequest) -> Result<HttpResponse, TransportError> {
            let verb = match request.method {
                Method::Get => "GET",
                Method::Post => "POST",
            };
            let mut builder = self.agent.request(verb, &request.url).timeout(request.timeout);
            for (name, value) in &request.headers {
                builder = builder.set(name, value);
            }
            let result = match request.method {
                Method::Get => builder.call(),
                Method::Post => builder.send_bytes(&request.body),
            };
            let response = match result {
                Ok(response) => response,
                Err(ureq::Error::Status(_, response)) => response,
                Err(ureq::Error::Transport(t)) => {
                    let message = t.to_string();
                    return Err(if is_timeout(&t) {
                        TransportError::timeout(message)
                    } else {
                        TransportError::new(message)
                    });
                }
            };

            let status = response.status();
            let mut headers = BTreeMap::new();
            for name in response.headers_names() {
                if let Some(value) = response.header(&name) {
                    headers.insert(name.to_lowercase(), value.to_string());
                }
            }
            let mut body = Vec::new();
            if let Err(e) = response.into_reader().take(MAX_BODY_BYTES).read_to_end(&mut body) {
                let timed_out = matches!(e.kind(), std::io::ErrorKind::TimedOut | std::io::ErrorKind::WouldBlock);
                let message = e.to_string();
                return Err(if timed_out { TransportError::timeout(message) } else { TransportError::new(message) });
            }
            Ok(HttpResponse { status, headers, body })
        }
    }
}
