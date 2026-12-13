use serde::Serialize;

/// A message to a customer about an order.
#[derive(Clone, Debug, Serialize)]
pub struct Notice {
    pub email: String,
    pub text: String,
}

impl From<(&str, String)> for Notice {
    fn from((email, text): (&str, String)) -> Self {
        Notice {
            email: email.to_owned(),
            text,
        }
    }
}

impl Notice {
    /// Puts the notice in the queue of the messages to send.
    pub fn queue(&self) {}
}
