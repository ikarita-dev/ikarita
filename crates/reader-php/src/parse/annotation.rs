use super::members::Attribute;
use super::names::Names;
use super::value::{Arg, HOLE, Item, Value};

/// The routes of a doc comment, from before the attributes of PHP 8:
/// `@Route("/orders/{id}", name="x", methods={"GET"})` and `@Method("GET")`
/// (31e, D655). Each one is an attribute of the method or of the class below
/// the comment.
pub(super) fn routes(
    block: &str,
    line: u32,
    method: Option<&str>,
    names: &Names,
) -> Vec<Attribute> {
    let mut found: Vec<Attribute> = Vec::new();
    let mut verbs = None;
    for (at, _) in block.match_indices('@') {
        // An annotation starts its line.
        let before = block[..at].rsplit('\n').next().unwrap_or_default();
        if !before.trim_matches([' ', '\t', '*', '/']).is_empty() {
            continue;
        }
        let rest = &block[at + 1..];
        let end = rest
            .find(|c: char| !(c.is_alphanumeric() || c == '\\' || c == '_'))
            .unwrap_or(rest.len());
        let (name, after) = rest.split_at(end);
        let (true, Some(inside)) = (is_known(name), after.strip_prefix('(')) else {
            continue;
        };
        let args = arguments(inside);
        if name == "Method" {
            verbs = args.into_iter().next().map(|arg| arg.value);
            continue;
        }
        let row = block[..at].matches('\n').count();
        found.push(Attribute {
            name: names.class(name),
            method: method.map(str::to_owned),
            args,
            line: line.saturating_add(u32::try_from(row).unwrap_or(0)),
        });
    }
    if let Some(value) = verbs {
        for route in &mut found {
            route.args.push(Arg {
                name: Some("methods".to_owned()),
                value: value.clone(),
            });
        }
    }
    found
}

fn is_known(name: &str) -> bool {
    matches!(
        name.rsplit('\\').next().unwrap_or(name),
        "Route"
            | "Method"
            | "Template"
            | "Get"
            | "Post"
            | "Put"
            | "Patch"
            | "Delete"
            | "Head"
            | "Options"
    )
}

/// The arguments up to the end of the annotation.
fn arguments(inside: &str) -> Vec<Arg> {
    let mut args = Vec::new();
    for (key, value) in list(inside, ')').0 {
        // `value=` is the first argument.
        let name = key.filter(|key| key != "value");
        args.push(Arg { name, value });
    }
    args
}

type Pairs = Vec<(Option<String>, Value)>;

/// The values up to the closing sign, and the bytes that they take.
fn list(text: &str, close: char) -> (Pairs, usize) {
    let mut found = Pairs::new();
    let mut key: Option<String> = None;
    let mut word = String::new();
    let mut at = 0;
    while let Some(c) = text[at..].chars().next() {
        let next = at + c.len_utf8();
        match c {
            _ if c == close => {
                at = next;
                break;
            }
            '"' => {
                let end = text[next..].find('"').unwrap_or(text.len() - next);
                let value = text[next..next + end].to_owned();
                at = (next + end + 1).min(text.len());
                let after = text[at..].trim_start();
                // `"en": "/x"`: a key of a map.
                if key.is_none() && after.starts_with([':', '=']) {
                    key = Some(value);
                    at = text.len() - after.len() + 1;
                } else {
                    found.push((key.take(), Value::Text(value)));
                }
                continue;
            }
            '{' | '(' => {
                let sign = if c == '{' { '}' } else { ')' };
                // One level only: a deeper list is no list of a route.
                let (inner, end) = if close == ')' && c == '{' {
                    list(&text[next..], sign)
                } else {
                    let end = text[next..].find(sign).map_or(text.len() - next, |e| e + 1);
                    (Pairs::new(), end)
                };
                let items = inner
                    .into_iter()
                    .map(|(key, value)| Item {
                        key,
                        value,
                        line: 0,
                    })
                    .collect();
                found.push((key.take(), Value::List(items)));
                at = next + end;
                continue;
            }
            '=' => key = Some(std::mem::take(&mut word)),
            ',' => {
                // A constant or a number: its value is not in the text.
                if !word.is_empty() {
                    found.push((key.take(), Value::Text(HOLE.to_string())));
                    word.clear();
                }
                key = None;
            }
            c if c.is_alphanumeric() || matches!(c, '_' | '\\' | ':') => word.push(c),
            _ => {}
        }
        at = next;
    }
    (found, at)
}

#[cfg(test)]
mod tests {
    use super::routes;
    use crate::parse::names::Names;

    #[test]
    fn the_annotations_of_a_comment() {
        let mut names = Names::default();
        names.import(
            false,
            "Symfony\\Component\\Routing\\Annotation\\Route",
            None,
        );
        let block = "/**\n * Shows. See @Route(\"/no\").\n * @Route(\"/orders/{id}\", name=\"x\", requirements={\"id\"=\"\\d+\"},\n *     methods={\"GET\", \"POST\"})\n * @Route({\"en\": \"/a\", \"fr\": \"/b\"})\n * @Route(X::Y, defaults={\"a\": {\"b\"}})\n */";
        let found = routes(block, 10, Some("show"), &names);
        let lines: Vec<String> = found
            .iter()
            .map(|route| {
                let args: Vec<String> = route
                    .args
                    .iter()
                    .map(|arg| {
                        let name = arg.name.as_deref().unwrap_or("-");
                        format!("{name}={}", arg.value.texts().join("|"))
                    })
                    .collect();
                format!("{} {}", route.line, args.join(" "))
            })
            .collect();
        assert_eq!(
            lines,
            [
                "12 -=/orders/{id} name=x requirements=\\d+ methods=GET|POST",
                "14 -=/a|/b",
                "15 -= defaults="
            ]
        );
        assert_eq!(
            found[0].name,
            "Symfony\\Component\\Routing\\Annotation\\Route"
        );
        let old = "/** @Route(\"/x\")\n * @Method({\"PUT\"}) */";
        let found = routes(old, 1, None, &names);
        assert_eq!(found[0].args[1].name.as_deref(), Some("methods"));
        // A comment that ends before its sign does not stop the reader.
        assert_eq!(routes("/** @Route(\"/x", 1, None, &names).len(), 1);
        assert_eq!(routes("/** @Route({\"/x\"", 1, None, &names).len(), 1);
    }
}
