//! The guide of the gardener.

use include_dir::{Dir, include_dir};
use rust_embed::RustEmbed;

static TIPS: Dir<'_> = include_dir!("$CARGO_MANIFEST_DIR/tips");

/// The pictures and the styles of the guide.
#[derive(RustEmbed)]
#[folder = "files/"]
struct Files;

pub async fn tips() -> String {
    TIPS.files().count().to_string()
}
