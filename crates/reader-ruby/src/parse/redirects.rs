//! Whether an action always answers with a redirect, a head, data or another
//! view that it names (33h): Rails then never shows the view with its name.
//! One way without it is enough to keep the view.

use tree_sitter::Node;

use super::shown::names_own_view;
use super::text;

const ANSWERS: [&str; 6] = [
    "send_data",
    "send_file",
    "redirect_to",
    "redirect_back",
    "redirect_back_or_to",
    "head",
];

fn children(node: Node<'_>) -> Vec<Node<'_>> {
    let mut cursor = node.walk();
    let all = node.named_children(&mut cursor);
    all.filter(|own| own.kind() != "comment").collect()
}

/// True when each way through a method ends in such an answer.
pub(super) fn always(method: Node<'_>, source: &str) -> bool {
    let body = method.child_by_field_name("body");
    body.is_some_and(|body| ends(body, source) && !leaves(body, source))
}

/// True when each way through the code sends the answer.
fn ends(node: Node<'_>, source: &str) -> bool {
    let field = |name: &str| node.child_by_field_name(name);
    let has = |name: &str| field(name).is_some_and(|own| ends(own, source));
    match node.kind() {
        // Statements: one of them is enough, but each `rescue` is a way too.
        "body_statement"
        | "block_body"
        | "begin"
        | "then"
        | "else"
        | "parenthesized_statements" => {
            let all = children(node);
            let rescues = all.iter().filter(|own| own.kind() == "rescue");
            let mut own = all
                .iter()
                .filter(|own| !matches!(own.kind(), "rescue" | "ensure"));
            own.any(|own| ends(*own, source)) && rescues.into_iter().all(|own| ends(*own, source))
        }
        "if" | "unless" | "elsif" | "conditional" => has("consequence") && has("alternative"),
        "case" | "case_match" => {
            let all = children(node);
            let ways = all
                .iter()
                .filter(|own| matches!(own.kind(), "when" | "in_clause" | "else"));
            all.iter().any(|own| own.kind() == "else")
                && ways.into_iter().all(|own| ends(*own, source))
        }
        "when" | "in_clause" | "rescue" => has("body"),
        // `redirect_to root_path and return`.
        "binary" => has("left"),
        "return" | "argument_list" => children(node).first().is_some_and(|own| ends(*own, source)),
        "identifier" => ANSWERS.contains(&text(node, source)),
        "call" => {
            let name = field("method").map_or("", |own| text(own, source));
            match (field("receiver"), field("block")) {
                (None, None) if name == "render" => {
                    let arguments = field("arguments").filter(|own| own.named_child_count() > 0);
                    arguments.is_some_and(|own| !names_own_view(node, own, source))
                }
                (None, None) => ANSWERS.contains(&name),
                (None, Some(block)) if name == "respond_to" => each_format(block, source),
                _ => false,
            }
        }
        _ => false,
    }
}

/// `format.html { redirect_to … }`: each format has a block that ends.
fn each_format(block: Node<'_>, source: &str) -> bool {
    let all = block.child_by_field_name("body").map(children);
    let all = all.unwrap_or_default();
    let ends = |own: &Node<'_>| {
        let block = own.child_by_field_name("block");
        let body = block.and_then(|block| block.child_by_field_name("body"));
        own.child_by_field_name("receiver").is_some() && body.is_some_and(|own| ends(own, source))
    };
    !all.is_empty() && all.iter().all(ends)
}

/// True for a `return` before an answer: Rails then shows the view.
fn leaves(node: Node<'_>, source: &str) -> bool {
    match node.kind() {
        "method" | "singleton_method" | "lambda" => false,
        "return" | "next" | "break" => {
            let mut before = node.prev_named_sibling();
            let mut is_after = false;
            while let Some(own) = before {
                is_after |= ends(own, source);
                before = own.prev_named_sibling();
            }
            !is_after && !children(node).first().is_some_and(|own| ends(*own, source))
        }
        _ => children(node).into_iter().any(|own| leaves(own, source)),
    }
}

#[cfg(test)]
mod tests {
    use crate::parse::RbParser;

    fn is_redirect(body: &str) -> bool {
        let source = format!("class A < B\n  def show\n    {body}\n  end\nend\n");
        let file = RbParser::new().expect("parser").code(&source);
        file.defs[0].redirects
    }

    #[test]
    fn an_action_that_always_redirects_has_no_view() {
        for body in [
            "redirect_to room_url",
            "load\n redirect_to(@room)",
            "head :ok",
            "if a\n redirect_to x\n elsif b\n head :gone\n else\n redirect_back_or_to y\n end",
            "a ? redirect_to(x) : head(:ok)",
            "return redirect_to(x) if a\n redirect_to y",
            "redirect_to x and return if a\n redirect_to y",
            "if a\n redirect_to x\n return\n end\n head :ok",
            "case a\n when 1\n redirect_to x\n else\n head :ok\n end",
            "respond_to do |format|\n format.html { redirect_to x }\n format.json { head :ok }\n end",
            "save!\n redirect_to x\n rescue Failed\n head :bad",
            "render json: @room",
            "render(plain: \"ok\", status: :ok)",
            "if a\n redirect_to x\n else\n render json: errors, status: 422\n end",
            "render :edit",
            "send_data text, filename: \"a.csv\"",
        ] {
            assert!(is_redirect(body), "{body}");
        }
    }

    #[test]
    fn one_way_without_a_redirect_keeps_the_view() {
        for body in [
            "@room = find",
            "redirect_to x if a",
            "redirect_to x unless a",
            "return if a\n redirect_to x",
            "if a\n redirect_to x\n end",
            "if a\n redirect_to x\n else\n load\n end",
            "case a\n when 1\n redirect_to x\n end",
            "respond_to do |format|\n format.html\n format.json { head :ok }\n end",
            "redirect_to x\n rescue Failed\n load",
            "items.each { redirect_to x }",
            "other.redirect_to x",
            "a && redirect_to(x)",
            "render",
            "render layout: false",
            "render status: :created",
            "render locals: { a: 1 }",
            "render json: x if a",
            "respond_to do |format|\n format.html\n format.json { render json: x }\n end",
            "text = render_to_string(:a)",
        ] {
            assert!(!is_redirect(body), "{body}");
        }
    }
}
