//! The checks of the shop.

mod rules;
mod tests;

#[cfg(test)]
mod unit;

#[cfg(all(test, unix))]
mod unix_checks {
    mod paths;
}

#[cfg(any(test, feature = "probe"))]
mod probe;

#[cfg(not(test))]
mod live {}

#[test]
fn a_check_runs() {}
