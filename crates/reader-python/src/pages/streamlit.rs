use ikarita_model::{Page, Place};

use crate::look::Look;
use crate::parse::{Expr, PyFile};
use crate::paths::{Repo, file_name, folder_of, in_folder, join};

const STREAMLIT: &str = "streamlit-page";

fn uses(file: &PyFile) -> bool {
    let first = |module: &str| module.split('.').next() == Some("streamlit");
    file.imports
        .iter()
        .any(|import| import.level == 0 && first(&import.module))
}

/// The address of a page: `/Sales` of `1_Sales.py`.
fn address(path: &str) -> String {
    let name = file_name(path).trim_end_matches(".py");
    let rest = name.trim_start_matches(|c: char| c.is_ascii_digit());
    let rest = rest.trim_start_matches(['_', '-', ' ']);
    // A name with only digits stays as it is.
    let name = if rest.is_empty() { name } else { rest };
    format!("/{}", name.replace(' ', "_"))
}

fn page(path: &str, label: String) -> (String, Page) {
    let page = Page {
        label,
        pattern: STREAMLIT.to_owned(),
        place: Place::file(path),
    };
    (path.to_owned(), page)
}

/// The pages of Streamlit, each on its own file: a file of `pages/` beside a program of
/// Streamlit, or a file that a program names with `st.Page`.
pub(super) fn pages(
    look: &Look<'_>,
    repo: &Repo<'_>,
    path: &str,
    file: &PyFile,
) -> Vec<(String, Page)> {
    let folder = folder_of(path);
    let above = folder_of(folder);
    let mut found = Vec::new();
    if file_name(folder) == "pages" && folder != "." {
        let program = repo
            .files
            .iter()
            .any(|other| folder_of(other) == above && look.file(other).is_some_and(uses));
        if program {
            found.push(page(path, address(path)));
        }
    }
    if !uses(file) {
        return found;
    }
    for act in &file.web.acts {
        let call = &act.call;
        if call.name != "streamlit.Page" {
            continue;
        }
        if let Some(Expr::Text(name)) = call.at(0, &["page"])
            && let Some(to) = join(folder, name)
            && repo.has(&to)
        {
            let label = match call.of(&["url_path"]) {
                Some(Expr::Text(own)) => in_folder("", own),
                _ => address(&to),
            };
            let first = matches!(call.of(&["default"]), Some(Expr::Name(yes)) if yes == "True");
            found.push(page(&to, if first { "/".to_owned() } else { label }));
        }
    }
    found
}
