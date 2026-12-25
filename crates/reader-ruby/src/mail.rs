//! The e-mails of a Rails app (33f, D885): which class sends them, and which
//! service the settings of production name.

use ikarita_model::{Place, ReaderError};

use crate::child::{Kind, RbFiles, Read};
use crate::parse::{Decl, SettingKind};
use crate::paths::{at_or_below, in_folder, is_rb};

/// The gem of the e-mails of Rails.
pub(crate) const ACTION_MAILER: &str = "actionmailer";

/// A class directly below `ActionMailer::Base`. Code that only names it
/// (`ActionMailer::Base.default_url_options`) sends nothing.
pub(crate) fn is_mailer(decl: &Decl) -> bool {
    let base = decl.superclass.as_deref().unwrap_or("");
    base.trim_start_matches("::") == "ActionMailer::Base"
}

/// How a Rails app sends its e-mails in production, with the line that says
/// it: the names of `delivery_method`, else `smtp` when the app has the
/// settings of a server. The files of the other environments do not count:
/// `:test`, `:file` and `letter_opener` send nothing.
pub(crate) fn deliveries(
    repo: &[String],
    folder: &str,
    files: &mut RbFiles,
) -> Result<(Vec<String>, Option<Place>), ReaderError> {
    let config = in_folder(folder, "config");
    let production = in_folder(&config, "environments/production.rb");
    let application = in_folder(&config, "application.rb");
    let initializers = in_folder(&config, "initializers");
    let rest = repo
        .iter()
        .filter(|path| **path == application || at_or_below(&initializers, path));
    let first = repo.iter().filter(|path| **path == production);
    let mut server = None;
    for path in first.chain(rest).filter(|path| is_rb(path)) {
        let Read::Code { file, .. } = files.read(path, Kind::Code)? else {
            continue;
        };
        for setting in &file.settings {
            match &setting.kind {
                SettingKind::Delivery(Some(name)) => {
                    return Ok((vec![name.clone()], Some(Place::line(path, setting.line))));
                }
                SettingKind::Smtp => {
                    server.get_or_insert_with(|| Place::line(path, setting.line));
                }
                _ => {}
            }
        }
    }
    Ok(match server {
        Some(place) => (vec!["smtp".to_owned()], Some(place)),
        None => (Vec::new(), None),
    })
}
