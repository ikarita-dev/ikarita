//! The views of a Rails app as pages (27e, "The views as pages"; D416):
//! each template `app/views/<folder>/<name>.<handler>` whose folder names
//! a kept controller or mailer file is a page of that file. A partial
//! (`_form`) and a layout are no page, and the content of a template is
//! not read.

use std::collections::BTreeSet;

use ikarita_model::{Page, Place};

use crate::paths::{at_or_below, below, file_name, folder_of, in_folder};

/// The pattern of a view (03c).
pub(crate) const VIEW: &str = "rails-view";
/// The template handlers of Rails and its common gems.
const HANDLERS: [&str; 5] = ["erb", "haml", "slim", "jbuilder", "builder"];

/// True for the name of a template that is a page: a handler at its end,
/// a name before it, and no `_` at its start.
fn is_template(name: &str) -> bool {
    !name.starts_with('_')
        && name
            .split_once('.')
            .is_some_and(|(stem, _)| !stem.is_empty())
        && name
            .rsplit_once('.')
            .is_some_and(|(_, handler)| HANDLERS.contains(&handler))
}

/// The pages of the views of the App folder, each with the path of the
/// kept file that owns it.
pub(crate) fn pages(repo: &[String], folder: &str, kept: &BTreeSet<&str>) -> Vec<(String, Page)> {
    let views = in_folder(folder, "app/views");
    let start = repo.partition_point(|path| path.as_str() < views.as_str());
    let mut found = Vec::new();
    for path in repo[start..]
        .iter()
        .take_while(|path| path.starts_with(&views))
    {
        if !at_or_below(&views, path) || !is_template(file_name(path)) {
            continue;
        }
        let label = below(&views, path);
        let owner_folder = folder_of(label);
        let layout = owner_folder == "." || owner_folder.split('/').next() == Some("layouts");
        if layout {
            continue;
        }
        let controller = in_folder(
            folder,
            &format!("app/controllers/{owner_folder}_controller.rb"),
        );
        let mailer = in_folder(folder, &format!("app/mailers/{owner_folder}.rb"));
        let Some(owner) = [controller, mailer]
            .into_iter()
            .find(|owner| kept.contains(owner.as_str()))
        else {
            continue;
        };
        found.push((
            owner,
            Page {
                label: label.to_owned(),
                pattern: VIEW.to_owned(),
                place: Place::file(path),
            },
        ));
    }
    found
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::pages;

    #[test]
    fn the_views_of_a_controller_or_a_mailer_are_its_pages() {
        let mut repo: Vec<String> = [
            "web/app/views/orders/show.html.erb",
            "web/app/views/orders/index.json.jbuilder",
            "web/app/views/orders/_form.html.erb",
            "web/app/views/orders/notes.txt",
            "web/app/views/admin/users/edit.html.haml",
            "web/app/views/layouts/application.html.erb",
            "web/app/views/order_mailer/receipt.text.erb",
            "web/app/views/pages/about.html.erb",
            "web/app/views/home.html.erb",
        ]
        .map(str::to_owned)
        .to_vec();
        repo.sort();
        let kept: BTreeSet<&str> = [
            "web/app/controllers/orders_controller.rb",
            "web/app/controllers/admin/users_controller.rb",
            "web/app/mailers/order_mailer.rb",
        ]
        .into_iter()
        .collect();
        let found: Vec<(String, String)> = pages(&repo, "web", &kept)
            .into_iter()
            .map(|(owner, page)| (owner, page.label))
            .collect();
        let pair = |a: &str, b: &str| (a.to_owned(), b.to_owned());
        assert_eq!(
            found,
            [
                pair(
                    "web/app/controllers/admin/users_controller.rb",
                    "admin/users/edit.html.haml"
                ),
                pair(
                    "web/app/mailers/order_mailer.rb",
                    "order_mailer/receipt.text.erb"
                ),
                pair(
                    "web/app/controllers/orders_controller.rb",
                    "orders/index.json.jbuilder"
                ),
                pair(
                    "web/app/controllers/orders_controller.rb",
                    "orders/show.html.erb"
                ),
            ]
        );
    }
}
