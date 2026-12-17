//! A program that reaches services over the network.

mod age;
mod ai;
mod card;
mod edge;
mod mail;
mod space;
mod zip;

#[doc = "https://docs.acme-reach.dev/start"]
fn main() {
    let _ = (ai::ask, space::picture, zip::place, age::guess, mail::send);
    let _ = (edge::notify, card::card);
}

#[cfg(test)]
mod tests {
    #[test]
    fn reaches() {
        let _ = reqwest::blocking::get("https://api.test-only.dev/x");
    }
}
