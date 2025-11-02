use reqwest;
use std::env;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = env::args().collect();
    let default_url = "https://example.com".to_string();
    let url = args.get(1).unwrap_or(&default_url);

    println!("Fetching: {}", url);

    let response = reqwest::get(url).await?;
    let body = response.text().await?;

    println!("--- HTML START ---");
    println!("{}", body);
    println!("--- HTML END ---");

    Ok(())
}
