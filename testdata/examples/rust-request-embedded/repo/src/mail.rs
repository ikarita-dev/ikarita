//! Tells a person by e-mail that a notice has an answer.

use lettre::{Message, SmtpTransport, Transport};

pub fn tell(to: &str) {
    let server = std::env::var("SMTP_HOST").unwrap_or_default();
    let message = Message::builder()
        .to(to.parse().expect("an address"))
        .subject("Your notice has an answer")
        .body(String::new());
    let sender = SmtpTransport::builder_dangerous(server).build();
    if let Ok(message) = message {
        let _ = sender.send(&message);
    }
}
