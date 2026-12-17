const BASE: &str = "https://api.nasa.gov";

pub async fn picture(client: &reqwest::Client, day: &str) -> reqwest::Result<reqwest::Response> {
    client
        .get(format!("{BASE}/planetary/apod?date={day}"))
        .send()
        .await
}
