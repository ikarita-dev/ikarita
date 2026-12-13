//! A made-up mail client.

mod transport;

pub fn send() -> bool {
    transport::open()
}
