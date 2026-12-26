//! The three deliveries of the page, and the script files that each one leaves out (12a, 16a, D335).

use crate::served;

/// The three deliveries of the view (12a, 16a). Each holds the same source
/// files, without the script files that it can never run (D335).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    /// The local page of `open`: its button `Share` sends to its share
    /// service (D192).
    Local,
    /// The page of `open --out`: its button `Share position` copies the
    /// link (D168). It has no share service.
    File,
    /// The view of the share service: a shared page, with no data block
    /// (14e), and the live map of the site, with a data block (16a).
    Shared,
}

impl Mode {
    /// The three modes.
    pub const ALL: [Self; 3] = [Self::Local, Self::File, Self::Shared];

    /// The script files that a page of this mode can never run (D335).
    #[must_use]
    pub fn left_out(self) -> &'static [&'static str] {
        match self {
            // No shared page, and `Share` in place of the copy.
            Self::Local => &[
                "js/unlock.js",
                "js/shared.js",
                "js/copy.js",
                served::ONLY_SERVED,
            ],
            // No share service and no shared page: no lock and no unlock.
            Self::File => &[
                "js/lock.js",
                "js/unlock.js",
                "js/shared.js",
                "js/sendshare.js",
                served::ONLY_SERVED,
            ],
            // Its own start, and the button `Share` is not active (D195).
            Self::Shared => &["js/start.js", "js/sendshare.js", served::ONLY_SERVED],
        }
    }
}
