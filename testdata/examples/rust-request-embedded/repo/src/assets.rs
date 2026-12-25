//! The files for the browser, written by a program that builds them.

pub struct Asset {
    pub name: &'static str,
    pub url: &'static str,
    pub bytes: &'static [u8],
}

pub static ASSETS: &[Asset] = &[
    Asset {
        name: "app.js",
        url: "/assets/42f8/app.js",
        bytes: include_bytes!("../assets/generated/app.js"),
    },
    Asset {
        name: "board.css",
        url: "/assets/ae06/board.css",
        bytes: include_bytes!("../assets/static/board.css"),
    },
    Asset {
        name: "fonts/board.woff2",
        url: "/assets/21a0/fonts/board.woff2",
        bytes: include_bytes!("../assets/static/fonts/board.woff2"),
    },
];

pub fn url(name: &str) -> &'static str {
    let found = ASSETS.iter().find(|asset| asset.name == name);
    found.map_or("", |asset| asset.url)
}
