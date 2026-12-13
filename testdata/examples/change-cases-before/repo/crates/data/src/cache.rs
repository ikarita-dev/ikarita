//! Keeps the sessions of the users in the cache.

/// The cache of the sessions.
pub struct Cache {
    size: usize,
}

impl Cache {
    /// The number of sessions.
    pub fn size(&self) -> usize {
        self.size
    }

    /// Reads one session from the namespace of the sessions.
    pub async fn read(env: &worker::Env, key: &str) -> worker::Result<Option<String>> {
        let sessions = env.kv("SESSIONS")?;
        Ok(sessions.get(key).text().await?)
    }
}
