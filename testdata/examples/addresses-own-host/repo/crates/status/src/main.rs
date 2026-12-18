//! Reads the news of the shop.

#[tokio::main]
async fn main() {
    let _ = reqwest::get("https://blog.example.com/feed").await;
}
