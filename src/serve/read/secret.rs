//! The files that usually hold a secret, by their name (34a, "Files that the
//! page does not show"). The page never shows them, also when git has
//! them: a person can show the page to others.

/// The endings of keys, of stores of keys and of files with values.
const ENDINGS: &[&str] = &[
    ".pem",
    ".key",
    ".p12",
    ".pfx",
    ".p8",
    ".jks",
    ".keystore",
    ".ppk",
    ".kdbx",
    ".env",
    ".tfvars",
    ".tfstate",
];

/// Complete names.
const NAMES: &[&str] = &[
    ".envrc",
    ".dev.vars",
    ".netrc",
    "_netrc",
    ".pgpass",
    ".pypirc",
    ".htpasswd",
    ".git-credentials",
    "id_rsa",
    "id_dsa",
    "id_ecdsa",
    "id_ed25519",
];

/// The first word of a file of credentials, before one of `DATA`.
const WORDS: &[&str] = &["credentials", "secrets", "service-account", "client_secret"];
const DATA: &[&str] = &[
    "", ".json", ".yml", ".yaml", ".yml.enc", ".toml", ".ini", ".csv", ".xml", ".txt",
];

/// True when a file with this path usually holds a secret. The case of the
/// letters does not count.
pub fn is_secret(path: &str) -> bool {
    let name = path.rsplit('/').next().unwrap_or(path).to_lowercase();
    if name == ".env.example" || name == ".env.sample" {
        return false;
    }
    name.starts_with(".env.")
        || name.starts_with(".dev.vars.") && !name.ends_with(".example")
        || NAMES.contains(&name.as_str())
        || ENDINGS.iter().any(|end| name.ends_with(end))
        || WORDS.iter().any(|word| {
            name.strip_prefix(word)
                .is_some_and(|rest| DATA.contains(&rest))
        })
}

#[cfg(test)]
mod tests {
    use super::is_secret;

    #[test]
    fn files_that_usually_hold_a_secret() {
        for path in [
            ".env",
            "app/.env",
            ".ENV",
            ".env.local",
            ".env.production",
            ".env.example.local",
            "prod.env",
            "certs/server.pem",
            "config/master.key",
            "id_rsa",
            ".ssh/ID_ED25519",
            "a.p12",
            "credentials",
            ".aws/credentials",
            "credentials.json",
            "config/credentials.yml.enc",
            "secrets.toml",
            ".dev.vars",
            ".netrc",
        ] {
            assert!(is_secret(path), "{path}");
        }
        for path in [
            ".env.example",
            "app/.env.sample",
            "src/env.rs",
            "src/credentials.rs",
            "docs/secrets.md",
            "id_rsa.pub",
            "keys.ts",
            ".env/readme.md",
            "environment.ts",
        ] {
            assert!(!is_secret(path), "{path}");
        }
    }
}
