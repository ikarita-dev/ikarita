//! The five roles (02a, D204): the core, the committed pages and the
//! interactive page know a part by its role and its word, never by a kind
//! of a language. A new language needs a new reader only.

/// The modules of this test, in the folder `tests/roles/`.
mod roles {
    pub mod kinds;
    pub mod later_language;
    pub mod later_reader;
}
