//! What each method of Django and of its REST framework calls and does in a
//! view that is a class: `get` of a `DetailView` runs `get_object` (D1155).

use super::super::classes::Line;

/// What a method of Django does.
#[derive(Clone, Copy)]
pub(super) enum Does {
    /// It calls these methods of the view.
    Runs(&'static [&'static str]),
    /// It reads the rows of `queryset` or of `model`.
    Rows,
    /// It makes the form or the serializer.
    Form,
    /// It checks the new data.
    Check,
    Save,
    Remove,
    /// The serializer writes a row as JSON.
    Shows,
    /// The filters and the pages of a list.
    Filters,
    /// The permissions that ask for one row.
    Allows,
}
use Does::{Allows, Check, Filters, Form, Remove, Rows, Runs, Save, Shows};

const PAGE: &[&str] = &[
    "get_context_data",
    "get_template_names",
    "render_to_response",
];

/// What `get`, `form_valid` and the others do in a class of Django.
pub(super) fn of_django(line: &Line, name: &str) -> Vec<Does> {
    let is = |all: &[&str]| line.ends(all);
    let has_row = is(&["DetailView", "UpdateView", "DeleteView"]);
    let has_form = is(&["FormView", "CreateView", "UpdateView"]);
    let list: &[&str] = &["get_queryset", "get_ordering", "get_paginate_by"];
    match name {
        "get" => {
            let mut found = Vec::new();
            if is(&["ListView", "ArchiveView", "ArchiveIndexView", "FilterView"]) {
                found.extend([Runs(list), Filters]);
            }
            if has_row {
                found.push(Runs(&["get_object"]));
            }
            if has_form {
                found.push(Runs(&["get_form"]));
            }
            if is(&["RedirectView"]) {
                found.push(Runs(&["get_redirect_url"]));
            }
            found.push(Runs(PAGE));
            found
        }
        "post" | "put" if has_form => {
            let mut found = Vec::new();
            if has_row {
                found.push(Runs(&["get_object"]));
            }
            found.extend([
                Runs(&["get_form"]),
                Check,
                Runs(&["form_valid", "form_invalid"]),
            ]);
            found
        }
        "delete" | "post" if is(&["DeleteView"]) => vec![Runs(&["get_object", "form_valid"])],
        "post" if is(&["RedirectView"]) => vec![Runs(&["get_redirect_url"])],
        "get_object" => vec![Runs(&["get_queryset"])],
        "get_queryset" => vec![Rows],
        "get_form" => vec![
            Runs(&["get_form_class", "get_form_kwargs", "get_initial"]),
            Form,
        ],
        "form_valid" => {
            let mut found = Vec::new();
            if is(&["CreateView", "UpdateView"]) {
                found.push(Save);
            }
            if is(&["DeleteView"]) {
                found.push(Remove);
            }
            found.push(Runs(&["get_success_url", "get_success_message"]));
            found
        }
        "form_invalid" => vec![Runs(PAGE)],
        _ => Vec::new(),
    }
}

/// The same for the REST framework.
pub(super) fn of_rest(line: &Line, name: &str) -> Vec<Does> {
    let is = |all: &[&str]| line.ends(all);
    match name {
        "get" if is(&["ListAPIView", "ListCreateAPIView"]) => vec![Runs(&["list"])],
        "get" => vec![Runs(&["retrieve"])],
        "post" if is(&["CreateAPIView"]) => vec![Runs(&["create"])],
        "put" => vec![Runs(&["update"])],
        "patch" => vec![Runs(&["partial_update"])],
        "delete" => vec![Runs(&["destroy"])],
        "list" => vec![
            Runs(&[
                "get_queryset",
                "filter_queryset",
                "paginate_queryset",
                "get_serializer",
                "get_paginated_response",
            ]),
            Shows,
        ],
        "retrieve" => vec![Runs(&["get_object", "get_serializer"]), Shows],
        "create" => vec![
            Runs(&["get_serializer"]),
            Check,
            Runs(&["perform_create", "get_success_headers"]),
            Shows,
        ],
        "partial_update" => vec![Runs(&["update"])],
        "update" => vec![
            Runs(&["get_object", "get_serializer"]),
            Check,
            Runs(&["perform_update"]),
            Shows,
        ],
        "destroy" => vec![Runs(&["get_object", "perform_destroy"])],
        "perform_create" | "perform_update" => vec![Save],
        "perform_destroy" => vec![Remove],
        "get_object" => vec![
            Runs(&[
                "get_queryset",
                "filter_queryset",
                "check_object_permissions",
            ]),
            Allows,
        ],
        "get_queryset" => vec![Rows],
        "filter_queryset" | "paginate_queryset" | "get_paginated_response" => vec![Filters],
        "get_serializer" => vec![
            Runs(&["get_serializer_class", "get_serializer_context"]),
            Form,
        ],
        _ => Vec::new(),
    }
}

pub(super) fn is_rest(line: &Line) -> bool {
    line.outside.iter().any(|own| {
        own.starts_with("rest_framework") || own.ends_with("ViewSet") || own.ends_with("APIView")
    })
}
