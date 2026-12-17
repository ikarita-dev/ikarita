pub fn send(region: &str, key: &str) -> Result<String, ureq::Error> {
    let (url, token) = match region {
        "eu" => ("https://api.zeptomail.eu/v1.1/email", key),
        _ => ("https://api.zeptomail.com/v1.1/email", key),
    };
    Ok(ureq::post(url)
        .set("Authorization", token)
        .call()?
        .into_string()?)
}
