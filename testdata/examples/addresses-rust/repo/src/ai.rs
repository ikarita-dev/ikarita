/// Asks a model, see https://platform.openai.com/docs.
pub async fn ask() -> reqwest::Result<reqwest::Response> {
    reqwest::Client::new()
        .post("https://api.openai.com/v1/chat/completions")
        .send()
        .await
}
