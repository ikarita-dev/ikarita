pub fn send(to: &str) {
    let text = letters::write(to);
    sentry::capture_message(&text, sentry::Level::Info);
}
