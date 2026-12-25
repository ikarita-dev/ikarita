//! The services that only the settings of a Rails app name (33f, D898): the
//! ways to sign in, and where the files of production are.

use ikarita_model::{Ecosystem, ReaderError, catalog};

use crate::child::{Kind, RbFiles, Read};
use crate::parse::{RbFile, SettingKind};
use crate::paths::in_folder;

/// The gem of each class of Active Storage that is an outside service.
const STORES: [(&str, &str); 3] = [
    ("AzureStorage", "azure-storage-blob"),
    ("GCS", "google-cloud-storage"),
    ("S3", "aws-sdk-s3"),
];

/// The gem of the catalog with this name.
fn gem(name: &str) -> Option<&'static str> {
    let mut rows = catalog().packages().iter();
    let row = rows.find(|row| row.ecosystem == Ecosystem::Rubygems && row.package == name);
    row.map(|row| row.package)
}

/// The gem of each way to sign in, with its line. `OmniAuth` finds the
/// strategy `google_oauth2` in the gem `omniauth-google-oauth2`.
pub(crate) fn sign_ins(file: &RbFile) -> impl Iterator<Item = (&'static str, u32)> {
    file.settings.iter().filter_map(|setting| {
        let SettingKind::SignIn(name) = &setting.kind else {
            return None;
        };
        let name = format!("omniauth-{}", name.replace('_', "-"));
        Some((gem(&name)?, setting.line))
    })
}

/// Where an app keeps its files.
pub(crate) struct Store {
    /// The file that chooses the service: `config/environments/production.rb`.
    pub chooser: String,
    pub package: &'static str,
    /// The line of `config/storage.yml` with the class of the service.
    pub path: String,
    pub line: u32,
}

/// The service that production chooses in `config/storage.yml`. The ones of
/// the other environments keep nothing of the people who use the app.
pub(crate) fn store(
    repo: &[String],
    folder: &str,
    files: &mut RbFiles,
) -> Result<Option<Store>, ReaderError> {
    let has = |path: &String| repo.binary_search(path).is_ok();
    let path = in_folder(folder, "config/storage.yml");
    if !has(&path) {
        return Ok(None);
    }
    let choosers = ["config/environments/production.rb", "config/application.rb"];
    let mut chosen = None;
    for chooser in choosers.map(|path| in_folder(folder, path)) {
        if chosen.is_some() || !has(&chooser) {
            continue;
        }
        if let Read::Code { file, .. } = files.read(&chooser, Kind::Code)? {
            let found = file.settings.iter().rev().find_map(|own| match &own.kind {
                SettingKind::Storage(name) => Some(name.clone()),
                _ => None,
            });
            chosen = found.map(|name| (chooser, name));
        }
    }
    let Some((chooser, Some(name))) = chosen else {
        return Ok(None);
    };
    let Read::Stores(stores) = files.read(&path, Kind::Storage)? else {
        return Ok(None);
    };
    let Some((_, class, line)) = stores.iter().find(|(own, ..)| *own == name) else {
        return Ok(None);
    };
    let package = STORES.iter().find(|(own, _)| own == class);
    let package = package.and_then(|(_, package)| gem(package));
    Ok(package.map(|package| Store {
        chooser,
        package,
        path,
        line: *line,
    }))
}
