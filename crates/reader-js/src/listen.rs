//! The ports of the programs (27c, "Local addresses", D441): a start
//! script of a `package.json` with `--port N`, `--port=N`, `-p N` or
//! `PORT=N` listens on port N.

/// The ports that a script names.
pub(crate) fn ports(script: &str) -> Vec<u16> {
    let words: Vec<&str> = script.split_whitespace().collect();
    let mut found = Vec::new();
    for (at, word) in words.iter().enumerate() {
        let value = if let Some(value) = word.strip_prefix("--port=") {
            Some(value)
        } else if let Some(value) = word.strip_prefix("PORT=") {
            Some(value)
        } else if matches!(*word, "--port" | "-p") {
            words.get(at + 1).copied()
        } else {
            None
        };
        if let Some(port) = value.and_then(|value| value.parse::<u16>().ok())
            && port > 0
            && !found.contains(&port)
        {
            found.push(port);
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::ports;

    #[test]
    fn a_start_script_names_its_port() {
        assert_eq!(ports("node server.js --host 127.0.0.1 --port 3301"), [3301]);
        assert_eq!(ports("PORT=4000 node server.js"), [4000]);
        assert_eq!(ports("vite --port=5173"), [5173]);
        assert_eq!(ports("serve -p 8080 dist"), [8080]);
        assert!(ports("node server.js -p $PORT").is_empty());
        assert!(ports("node server.js").is_empty());
    }
}
