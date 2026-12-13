use shop_store::Store;

/// What each request of the API can read.
#[derive(Clone)]
pub struct AppState {
    pub store: Store,
    pub tokens: Vec<(String, &'static str)>,
}

impl AppState {
    /// The kind of caller of a token.
    pub fn token_kind(&self, token: &str) -> Option<&'static str> {
        self.tokens
            .iter()
            .find(|(known, _)| known == token)
            .map(|(_, kind)| *kind)
    }
}
