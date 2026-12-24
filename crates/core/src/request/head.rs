//! The head of the frame of an App with a request (33a, "The head of the
//! frame"): how many folders are drawn, and the names of the others, so
//! that a person knows that no folder is forgotten.

use std::collections::BTreeSet;

use super::{Request, all_items};
use crate::levels::LevelPicture;
use crate::tree::TreeFacts;

impl LevelPicture {
    /// The picture with its folders counted, for an App with a request.
    /// The other pictures do not change.
    #[must_use]
    pub fn with_folders(mut self, tree: &TreeFacts) -> Self {
        if let (Some(open), Some(request)) = (&self.open, &mut self.request) {
            let folder = tree.folders.get(open).map_or(".", String::as_str);
            request.head = Some(words(request, tree, folder));
        }
        if let (Some(head), Some((drawn, _))) = (
            &mut self.head,
            self.request
                .as_ref()
                .and_then(|request| request.head.as_ref()),
        ) && let Some(at) = head.rfind(" · ")
        {
            head.truncate(at);
            head.push_str(" · ");
            head.push_str(drawn);
        }
        self
    }
}

fn words(request: &Request, tree: &TreeFacts, folder: &str) -> (String, String) {
    let below = |path: &str| -> Option<String> {
        let rest = if folder == "." {
            path
        } else {
            path.strip_prefix(folder)?.strip_prefix('/')?
        };
        Some(rest.to_owned())
    };
    let mut folders: BTreeSet<String> = BTreeSet::new();
    let mut files = false;
    for path in tree.reasons.keys() {
        match below(path).as_deref().and_then(|rest| rest.split_once('/')) {
            Some((name, _)) => {
                folders.insert(name.to_owned());
            }
            None => files |= below(path).is_some(),
        }
    }
    let drawn: BTreeSet<String> = all_items(&request.items)
        .into_iter()
        .filter_map(|item| {
            let rest = below(item.part.key())?;
            Some(rest.split('/').next().unwrap_or(&rest).to_owned())
        })
        .filter(|name| folders.contains(name))
        .collect();
    let mut others: Vec<String> = folders.difference(&drawn).cloned().collect();
    if files {
        others.push("the files at the top".to_owned());
    }
    let count = format!("{} of {} folders drawn", drawn.len(), folders.len());
    let list = match others.split_last() {
        None => String::new(),
        Some((last, [])) => format!("not drawn: {last}"),
        Some((last, rest)) => format!("not drawn: {}, and {last}", rest.join(", ")),
    };
    (count, list)
}
