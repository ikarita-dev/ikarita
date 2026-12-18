//! Names of bindings that the map cannot know.

use worker::Env;

#[cfg(feature = "staging")]
const NAME: &str = "DB_STAGING";
#[cfg(not(feature = "staging"))]
const NAME: &str = "DB";

/// Each binding name here is not one known text.
pub fn all(env: &Env) {
    let _ = env.d1(NAME);
    let _ = env.d1(concat!("D", "B"));
    let name = "DB";
    let _ = env.d1(name);
    let _ = env.bucket(crate::REEXPORTED);
}
