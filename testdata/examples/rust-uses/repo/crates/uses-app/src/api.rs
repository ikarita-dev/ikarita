//! The API of the app.

mod handlers;

use crate::model::Item;
use uses_core::money::{self, rates::Rate};
use store::Store;
use uses_util::*;
use uses_core::Money as Cash;

pub fn total(item: &Item, _store: &Store) -> Cash {
    let _rate: Rate = Rate::new();
    helper();
    let _order = uses_core::order::Order::new();
    let _text = uses_util::text::upper("x");
    handlers::run();
    self::handlers::run();
    let _value = uses_core::price!(1);
    let _ = item;
    money::convert(Cash(1))
}
