# 변경 이력 / Changelog

## 1.0.0

- 최초 공개. 에이픽 RESTful API 220개 서비스를 호출하는 Rust 클라이언트 / First release: Rust client for 220 APICK REST services.
- `Authorization: Bearer` 인증, JSON·multipart 폼·GET 요청, 바이너리(PDF 등) 응답, 멱등키, 오류 분류(`APICK_AUTH_ERROR` 등).
- 전송 계층 교체 가능(`Transport`), 기본 구현은 ureq(rustls).
