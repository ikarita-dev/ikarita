pub struct Http;

impl Http {
    pub fn get(url: String) -> String {
        url
    }
}

fn with_query(base: &str, pairs: &[(&str, &str)]) -> String {
    let query: Vec<String> = pairs.iter().map(|(k, v)| format!("{k}={v}")).collect();
    format!("{base}?{}", query.join("&"))
}

pub fn guess(name: &str) -> String {
    let key = std::env::var("AGIFY_API_KEY").unwrap_or_default();
    let pairs = [("name", name), ("apikey", key.as_str())];
    let endpoint = with_query("https://api.agify.io/v1", &pairs);
    Http::get(endpoint)
}
