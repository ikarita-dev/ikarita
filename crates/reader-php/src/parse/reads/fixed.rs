use super::ReadFrom;

/// The parameter of Symfony with the folder of the app.
pub(super) const PROJECT: &str = "kernel.project_dir";

/// A path as far as the code fixes it.
pub(super) struct Fixed {
    pub from: ReadFrom,
    pub path: String,
    pub open: bool,
}

impl Fixed {
    pub(super) fn new(from: ReadFrom, path: &str) -> Self {
        Fixed {
            from,
            path: path.to_owned(),
            open: false,
        }
    }

    /// A text; `%kernel.project_dir%/content` starts at the App folder.
    pub(super) fn text(path: &str) -> Self {
        match path.strip_prefix("%kernel.project_dir%") {
            Some(rest) => Fixed::new(ReadFrom::App, rest),
            None if path == PROJECT => Fixed::new(ReadFrom::App, ""),
            None => Fixed::new(ReadFrom::Plain, path),
        }
    }

    /// Adds the next piece, or ends the fixed part: a name that the code can
    /// still make longer does not count.
    pub(super) fn add(&mut self, piece: Option<Fixed>) {
        if self.open {
            return;
        }
        if let Some(piece) = piece {
            self.path.push_str(&piece.path);
            self.open = piece.open;
        } else {
            self.path.truncate(self.path.rfind('/').unwrap_or(0));
            self.open = true;
        }
    }
}
