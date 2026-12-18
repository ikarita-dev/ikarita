//! The rules of the text of a custom template (23a, "Custom"; D353). The
//! page checks the same rules while the person types (`template.js`).

use ikarita_reader_js::{Custom, PLACE};

/// The most lines of a custom template.
pub const MAX_LINES: usize = 12;
/// The most bytes of a custom template.
pub const MAX_BYTES: usize = 600;

/// `Ok` when the text follows the rules; else the first rule that fails,
/// as one sentence.
///
/// # Errors
///
/// The sentence of the first rule that fails.
pub fn custom_rule(text: &str) -> Result<(), &'static str> {
    if text.matches(PLACE).count() != 1 {
        return Err("Write {description} exactly one time.");
    }
    let text = text.trim();
    let block = text.starts_with("/*")
        && text.len() >= 4
        && text.ends_with("*/")
        && !text[2..text.len() - 2].contains("*/");
    let lines = text.lines().all(|line| line.trim_start().starts_with("//"));
    if !block && !lines {
        return Err("Write a comment: start with /* and end with */, or start each line with //.");
    }
    if text.lines().count() > MAX_LINES || text.len() > MAX_BYTES {
        return Err("Use at most 12 lines and 600 bytes.");
    }
    if Custom::new(text).is_none() {
        return Err("Put {description} before each line that starts with @.");
    }
    Ok(())
}
