use std::collections::BTreeMap;

use crate::apps::{App, Source};
use crate::child::PhpFiles;
use crate::paths::{below, file_name};

/// The file of the settings of each name that the code can use.
#[derive(Default)]
pub(super) struct Settings {
    /// The first word of the key of a setting.
    words: BTreeMap<String, String>,
    constants: BTreeMap<String, String>,
}

impl Settings {
    /// The names in the files of the folder of the settings. A name of two
    /// files belongs to the first one.
    pub(super) fn of(app: &App, own: &[String], files: &PhpFiles) -> Self {
        let mut found = Settings::default();
        for path in own {
            let Some(file) = files.code(path) else {
                continue;
            };
            let mut add = |word: &str| {
                let known = found.words.entry(word.to_owned());
                known.or_insert_with(|| path.clone());
            };
            if app.source == Source::Laravel {
                // `config('mail.from')` reads `config/mail.php`.
                if below(&app.folder, path).split('/').count() == 2 {
                    add(file_name(path).trim_end_matches(".php"));
                }
            } else {
                for setting in &file.settings {
                    if let Some(word) = setting.keys.first() {
                        add(word);
                    }
                }
            }
            for name in &file.defines {
                let known = found.constants.entry(name.clone());
                known.or_insert_with(|| path.clone());
            }
        }
        found
    }

    /// The files of the settings that a code file uses, each with the
    /// lowest line.
    pub(super) fn used<'s>(
        &'s self,
        words: &[(String, u32)],
        constants: &[(String, u32)],
    ) -> BTreeMap<&'s str, u32> {
        let mut used: BTreeMap<&str, u32> = BTreeMap::new();
        let words = words.iter().map(|name| (&self.words, name));
        let constants = constants.iter().map(|name| (&self.constants, name));
        for (known, (name, line)) in words.chain(constants) {
            if let Some(path) = known.get(name) {
                let lowest = used.entry(path).or_insert(*line);
                *lowest = (*lowest).min(*line);
            }
        }
        used
    }
}
