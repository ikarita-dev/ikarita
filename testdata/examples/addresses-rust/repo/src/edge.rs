use worker::{Fetch, Url};

pub async fn notify() -> worker::Result<()> {
    Fetch::Url(Url::parse("https://api.telegram.org/bot")?)
        .send()
        .await?;
    let _ = hyper::Request::builder()
        .uri("https://hooks.slack.com/services")
        .body(());
    Ok(())
}
