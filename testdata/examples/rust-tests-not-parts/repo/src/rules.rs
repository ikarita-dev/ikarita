//! The rules of a check.

pub fn run() {
    mod hidden {}
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_rule_runs() {
        super::run();
    }
}
