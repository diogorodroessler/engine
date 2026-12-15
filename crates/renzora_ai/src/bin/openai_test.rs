use serde_json::json;
use std::env;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let api_key = env::var("OPENAI_API_KEY")?;

    let client = reqwest::Client::new();

    let response = client
        .post("https://api.openai.com/v1/responses")
        .bearer_auth(api_key)
        .json(&json!({
            "model": "gpt-5.1",
            "input": "Hello! Introduce yourself as the AI assistant of Renzora Engine."
        }))
        .send()
        .await?;

    let status = response.status();
    let body: serde_json::Value = response.json().await?;

    if !status.is_success() {
        eprintln!("OpenAI API error ({status}):");
        eprintln!("{}", serde_json::to_string_pretty(&body)?);
        return Ok(());
    }

    if let Some(output) = body["output"].as_array() {
        for item in output {
            if let Some(content) = item["content"].as_array() {
                for block in content {
                    if let Some(text) = block["text"].as_str() {
                        println!("{text}");
                    }
                }
            }
        }
    }

    Ok(())
}
