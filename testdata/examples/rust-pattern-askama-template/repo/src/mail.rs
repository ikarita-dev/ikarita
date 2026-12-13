//! The mails of the shop.

/// The mail that says that an order is ready.
#[derive(askama::Template)]
#[template(path = "mail/ready.txt", escape = "none")]
pub enum Ready {
    Pickup { number: String },
    Delivery { number: String },
}
