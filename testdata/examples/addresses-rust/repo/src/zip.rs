pub fn place(zip: &str) -> Result<String, ureq::Error> {
    let url = format!("https://api.zippopotam.us/us/{zip}");
    fetch_json(&url)
}

fn fetch_json(url: &str) -> Result<String, ureq::Error> {
    Ok(ureq::get(url).call()?.into_string()?)
}

#[test]
fn a_place() {
    let _ = fetch_json("https://api.zip-test.dev/x");
}
