//! The expansion of a `use` tree into its paths (04c).

use syn::UseTree;

use super::{CodePath, UsePath};
use crate::attrs::line;
use crate::source::unraw;

/// The paths of a `use` tree (04c): `use a::{b, c::d, self};` gives
/// `a::b`, `a::c::d` and `a`; `use a::b::*;` gives `a::b`; `use a::b as
/// c;` gives `a::b`. The line of a path is the line of its last name.
pub(crate) fn expand(
    tree: &UseTree,
    leading_colon: bool,
    prefix: &mut Vec<String>,
    out: &mut Vec<UsePath>,
) {
    let mut push = |segments: Vec<String>, alias: Option<String>, at: usize| {
        if !segments.is_empty() {
            out.push(UsePath {
                path: CodePath {
                    leading_colon,
                    segments,
                    line: line(at),
                },
                alias: alias.filter(|alias| alias != "_"),
            });
        }
    };
    match tree {
        UseTree::Path(inner) => {
            prefix.push(unraw(&inner.ident.to_string()));
            expand(&inner.tree, leading_colon, prefix, out);
            prefix.pop();
        }
        UseTree::Name(name) => {
            let text = unraw(&name.ident.to_string());
            let at = name.ident.span().start().line;
            if text == "self" {
                push(prefix.clone(), prefix.last().cloned(), at);
            } else {
                let mut segments = prefix.clone();
                segments.push(text.clone());
                push(segments, Some(text), at);
            }
        }
        UseTree::Rename(rename) => {
            let text = unraw(&rename.ident.to_string());
            let alias = unraw(&rename.rename.to_string());
            let at = rename.ident.span().start().line;
            let mut segments = prefix.clone();
            if text != "self" {
                segments.push(text);
            }
            push(segments, Some(alias), at);
        }
        UseTree::Glob(glob) => push(prefix.clone(), None, glob.star_token.spans[0].start().line),
        UseTree::Group(group) => {
            for item in &group.items {
                expand(item, leading_colon, prefix, out);
            }
        }
    }
}
