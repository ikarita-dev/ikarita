//! The pages that the app shows.

use askama::Template;

/// The title of each page.
pub const TITLE: &str = "The app";

/// The home page.
#[derive(Template)]
#[template(path = "home.html")]
pub struct Home {
    pub title: String,
}
