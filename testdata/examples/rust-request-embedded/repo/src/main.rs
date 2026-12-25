//! A board of notices that answers in one program with its files.

mod assets;
mod mail;
mod pages;

fn main() {
    let app = pages::router();
    drop(app);
}
