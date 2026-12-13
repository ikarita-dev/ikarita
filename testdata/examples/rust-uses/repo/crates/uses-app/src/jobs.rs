//! The jobs of the app.

pub struct Job {
    pub cost: uses_core::Money,
}

impl uses_core::order::Priced for Job {}

pub fn start() -> Job {
    use crate::model::Item as Thing;
    let _thing: Option<Thing> = None;
    Job {
        cost: uses_core::Money(0),
    }
}

pub fn state(state: uses_core::order::State) -> bool {
    match state {
        ::uses_core::order::State::Open => true,
        _ => false,
    }
}

pub fn format<T: uses_util::text::Format>(_value: T) {}

pub use crate::model::Item;
