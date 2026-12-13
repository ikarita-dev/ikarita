//! Sends the receipts of the shop.

pub fn send_receipt() -> bool {
    mail_kit::send() && token_kit::sign()
}
