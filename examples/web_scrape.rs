//! 환경변수 APICK_API_KEY 에 키를 넣고 실행한다: cargo run --example web_scrape -- https://example.com
use apick_api::{Body, Client, Error};
use serde_json::json;

fn main() -> Result<(), Error> {
    let client = Client::from_env()?;
    let url = std::env::args().nth(1).unwrap_or_else(|| "https://example.com".to_string());
    match client.web_scrape(&Body::json(&json!({ "url": url }))) {
        Ok(response) => {
            println!("{}", response.data);
            if let Some(cost) = response.cost {
                println!("cost: {}P", cost);
            }
            Ok(())
        }
        Err(Error::Api(e)) => {
            eprintln!("{} (HTTP {}): {}", e.code, e.status, e.message);
            std::process::exit(1);
        }
        Err(e) => Err(e),
    }
}
