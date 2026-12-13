//! The syntax tree that the patterns read (04d, "A pattern does not look
//! inside test items"): the tree of the file with each test item
//! removed, at each level: the items of the file, of a module written
//! inside it, of an `impl` block, of a trait, and of a block.

use syn::visit_mut::{self, VisitMut};
use syn::{Block, File, ItemImpl, ItemMod, ItemTrait, Stmt};

use crate::attrs::is_test_item;
use crate::code::{impl_item_attrs, item_attrs, trait_item_attrs};

/// Removes each test item from the tree.
pub(crate) fn without_tests(file: &mut File) {
    Strip.visit_file_mut(file);
}

struct Strip;

impl VisitMut for Strip {
    fn visit_file_mut(&mut self, file: &mut File) {
        file.items.retain(|item| !is_test_item(item_attrs(item)));
        visit_mut::visit_file_mut(self, file);
    }

    fn visit_item_mod_mut(&mut self, item: &mut ItemMod) {
        if let Some((_, items)) = &mut item.content {
            items.retain(|item| !is_test_item(item_attrs(item)));
        }
        visit_mut::visit_item_mod_mut(self, item);
    }

    fn visit_item_impl_mut(&mut self, item: &mut ItemImpl) {
        item.items
            .retain(|item| !is_test_item(impl_item_attrs(item)));
        visit_mut::visit_item_impl_mut(self, item);
    }

    fn visit_item_trait_mut(&mut self, item: &mut ItemTrait) {
        item.items
            .retain(|item| !is_test_item(trait_item_attrs(item)));
        visit_mut::visit_item_trait_mut(self, item);
    }

    fn visit_block_mut(&mut self, block: &mut Block) {
        block
            .stmts
            .retain(|stmt| !matches!(stmt, Stmt::Item(item) if is_test_item(item_attrs(item))));
        visit_mut::visit_block_mut(self, block);
    }
}
