//! The block of a call (33h): `bikes.each { |bike| … }`.

use tree_sitter::Node;

use super::super::chain::{Link, chain};
use super::super::text;
use super::{At, Walk, names};

impl Walk<'_> {
    /// The block of a call: its parameter is one item of the receiver.
    pub(super) fn block(&mut self, node: Node<'_>, at: At) {
        let receiver = node.child_by_field_name("receiver");
        let item = || {
            let mut own = chain(receiver?, self.source)?;
            // `create!(…).tap { |user| … }` gives the object itself.
            let method = node.child_by_field_name("method");
            let method = method.map_or("", |method| text(method, self.source));
            if !matches!(method, "tap" | "then" | "yield_self") {
                own.links.push(Link::named("[]"));
            }
            Some(own)
        };
        if let Some(arguments) = node.child_by_field_name("arguments") {
            // `each(&:take_from_stock!)`.
            let mut cursor = arguments.walk();
            let mut own = arguments.named_children(&mut cursor);
            let given = own.find(|own| own.kind() == "block_argument");
            let symbol = given
                .and_then(|given| given.named_child(0))
                .filter(|own| own.kind() == "simple_symbol");
            if let Some(symbol) = symbol
                && let Some(mut own) = item()
            {
                let name = text(symbol, self.source).trim_start_matches(':');
                own.links.push(Link::named(name));
                self.chain(at, Some(own));
            }
        }
        let Some(block) = node.child_by_field_name("block") else {
            return;
        };
        if let Some(params) = block.child_by_field_name("parameters") {
            let names = names(params, self.source);
            let mut held = item();
            for name in names {
                let own = held.take();
                self.hold(at, name, own);
            }
        }
        self.field(block, "body", at);
    }
}
