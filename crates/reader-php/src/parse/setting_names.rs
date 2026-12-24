use tree_sitter::Node;

use super::{PhpFile, fixed_text, line_of, text};

/// The methods of `Config` and of `Configure` that read a setting.
const READS: [&str; 11] = [
    "get",
    "string",
    "integer",
    "float",
    "boolean",
    "array",
    "has",
    "read",
    "readOrFail",
    "consume",
    "check",
];

/// Adds the first word of the key of `config('mail.from')`,
/// `Config::get('mail.from')` or `Configure::read('Mail.from')`.
pub(super) fn read(kind: &str, node: Node<'_>, source: &str, file: &mut PhpFile) {
    let field = |name: &str| {
        node.child_by_field_name(name)
            .map_or("", |node| text(node, source))
    };
    let is_read = match kind {
        "function_call_expression" => field("function").trim_start_matches('\\') == "config",
        "scoped_call_expression" => {
            let class = field("scope").rsplit('\\').next().unwrap_or_default();
            matches!(class, "Config" | "Configure") && READS.contains(&field("name"))
        }
        _ => false,
    };
    if !is_read {
        return;
    }
    let argument = node
        .child_by_field_name("arguments")
        .and_then(|list| list.named_child(0)?.named_child(0));
    // `'mail.' . $name` names the file too.
    let start = argument.map(|node| match node.kind() {
        "binary_expression" => node.child_by_field_name("left").unwrap_or(node),
        _ => node,
    });
    let Some(key) = start.and_then(|node| fixed_text(node, source)) else {
        return;
    };
    let word = key.split('.').next().unwrap_or_default();
    if !word.is_empty() && !file.uses_settings.iter().any(|(known, _)| known == word) {
        file.uses_settings.push((word.to_owned(), line_of(node)));
    }
}

/// The name of `define('NAME', …)`, with any value.
pub(super) fn defined(call: Node<'_>, source: &str) -> Option<String> {
    let list = call.child_by_field_name("arguments")?;
    fixed_text(list.named_child(0)?.named_child(0)?, source)
}

/// Adds a constant that an expression names. The grammar gives the same
/// node for each name: only a name in capital letters that is no part of a
/// class, a call or a member counts.
pub(super) fn constant(node: Node<'_>, parent: Node<'_>, source: &str, file: &mut PhpFile) {
    let inside = [
        "scoped_call_expression",
        "scoped_property_access_expression",
        "class_constant_access_expression",
        "member_access_expression",
        "member_call_expression",
        "nullsafe_member_access_expression",
        "nullsafe_member_call_expression",
        "object_creation_expression",
        "function_call_expression",
        "named_type",
        "attribute",
        "base_clause",
        "const_element",
        "class_declaration",
        "enum_case",
        "variable_name",
    ];
    if inside.contains(&parent.kind()) {
        return;
    }
    let name = text(node, source).trim_start_matches('\\');
    let is_constant = name.len() > 2
        && name.starts_with(|c: char| c.is_ascii_uppercase())
        && name
            .bytes()
            .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit() || b == b'_');
    if is_constant && !file.constants.iter().any(|(known, _)| known == name) {
        file.constants.push((name.to_owned(), line_of(node)));
    }
}

#[cfg(test)]
mod tests {
    use crate::parse::PhpParser;

    #[test]
    fn the_settings_and_the_constants_of_a_file() {
        let code = "<?php\nnamespace App;\nuse Cake\\Core\\Configure;\ndefine('MAX', env('A'));\nconst LOW = 1;\nclass A {\n const OWN = 1;\n function b() {\n  config('mail.from.name');\n  Configure::read('Shop');\n  config(['x.y' => 1]);\n  return PAGE_SIZE + self::OWN + A::OTHER + config('mail.x');\n }\n}\n";
        let file = PhpParser::new().expect("a parser").code(code);
        let settings = [("mail".to_owned(), 9), ("Shop".to_owned(), 10)];
        assert_eq!(file.uses_settings, settings);
        assert_eq!(file.constants, [("PAGE_SIZE".to_owned(), 12)]);
        assert_eq!(file.defines, ["MAX", "LOW"]);
    }
}
