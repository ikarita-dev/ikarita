//! What the steps of a Rails app leave out (33h): a person who reads the
//! addresses of a class must know that one can be missing.

use ikarita_model::{NotFollowed, ReaderError};

use super::Context;
use crate::kinds::RUBY_APP;
use crate::parts::name;
use crate::word::is_rails;

const TEXT: &str = "An address that uses it only through a gem, or through an object that the code does not name, is not in this list.";

/// One sentence for each Rails app.
///
/// # Errors
///
/// `Internal` for a path that gives no stable name.
pub(super) fn not_followed(context: &Context<'_>) -> Result<Vec<NotFollowed>, ReaderError> {
    let apps = context.run.apps.list.iter().zip(&context.run.words);
    apps.filter(|(_, words)| is_rails(words.word))
        .map(|(app, _)| {
            Ok(NotFollowed {
                app: name(&RUBY_APP, &app.folder)?,
                ending: ".rb".to_owned(),
                text: TEXT.to_owned(),
                gaps: Vec::new(),
                unread: Vec::new(),
            })
        })
        .collect()
}
