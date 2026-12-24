//! The speed tests (16b, "The speed tests"; D800 to D802): they find code
//! that is slower, and not a machine that is slower. No test compares a
//! time with a number of seconds, but for the guard against a hang. They
//! have their own test binary, so that cargo runs them after the other
//! test binaries and never next to them (D495).

// The tests start the binary and git as a person does; only the code of
// the tool must start each program through `ikarita-exec` (16a).
#![allow(clippy::disallowed_types)]

#[allow(dead_code)]
#[path = "commands/harness.rs"]
mod harness;

mod speed {
    pub mod compiled;
    pub mod components;
    pub mod javascript;
    pub mod languages;
    pub mod measure;
    pub mod pages;
    pub mod php;
    pub mod python;
    pub mod reference;
    pub mod ruby;
    pub mod rules;
}

/// How many times the map names `"key":"value"`, also with a space after
/// the colon, or a text with no colon.
fn count(map: &str, word: &str) -> usize {
    let spaced = word.replacen("\":\"", "\": \"", 1);
    let more = if spaced == word {
        0
    } else {
        map.matches(&spaced).count()
    };
    map.matches(word).count() + more
}
