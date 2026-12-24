//! The plants of the garden.

use axum::extract::Path;

const MONTHS: &str = include_str!("../data/months.json");

pub async fn show(Path(name): Path<String>) -> String {
    let text = tokio::fs::read_to_string(format!("content/plants/{name}.md")).await;
    text.unwrap_or_else(|_| MONTHS.to_owned())
}

pub fn load(path: &str) -> Vec<u8> {
    std::fs::read(path).unwrap_or_default()
}

pub fn shared() -> String {
    std::fs::read_to_string("notes/a.md").unwrap_or_default()
}

#[cfg(test)]
mod tests {
    #[test]
    fn reads_a_sample() {
        std::fs::read_to_string("samples/a.md").unwrap();
    }
}
