//! # Shop text
//!
//! Formats the texts of the shop. It knows each language.

/// The prices, e.g. in euros. Then the taxes.
mod prices;
mod codes;
mod empty_first;
mod links;
mod no_end;
mod block_inner;
/**
 * Sends the texts by mail. Then waits.
 */
mod block_outer;
mod explicit;
mod included;
mod missing;
mod list;
/// Outer text that the inner text replaces.
mod both;
