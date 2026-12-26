//! Which functions in the options of a sign-in library a call can run: `signInMagicLink` can run `sendMagicLink` (35c). The library decides it, so no answer is sure.

use std::collections::BTreeSet;

/// The words that say what a call does, and not with what.
const VERBS: [&str; 7] = ["sign", "in", "up", "send", "request", "on", "create"];

/// The words of a name in small letters: `signInEmailOTP` has `sign`, `in`,
/// `email` and `otp`.
fn words(name: &str) -> BTreeSet<String> {
    let mut all: Vec<String> = Vec::new();
    let mut last = ' ';
    let letters: Vec<char> = name.chars().collect();
    for (at, own) in letters.iter().enumerate() {
        let next = letters.get(at + 1).copied().unwrap_or('A');
        let is_new = own.is_uppercase() && (!last.is_uppercase() || next.is_lowercase());
        if is_new || !last.is_alphanumeric() {
            all.push(String::new());
        }
        if let Some(word) = all.last_mut().filter(|_| own.is_alphanumeric()) {
            word.extend(own.to_lowercase());
        }
        last = *own;
    }
    all.into_iter()
        .filter(|own| !own.is_empty() && !VERBS.contains(&own.as_str()))
        .collect()
}

/// The functions of Better Auth that send no message: the call has the code
/// of the message already.
fn takes_a_code(method: &str) -> bool {
    method.starts_with("signIn") && words(method).contains("otp")
}

/// The options that a call of Better Auth can run. `method` is its name on
/// the server; `signIn.magicLink` of the browser is `signInMagicLink`. When
/// one name fits, only this one; else each one that has a word of it.
pub(crate) fn better_auth<'o>(method: &str, options: &[&'o str]) -> Vec<&'o str> {
    let own = words(method);
    let sends = |option: &&&str| option.starts_with("send") && !takes_a_code(method);
    let same = options.iter().filter(sends);
    let same: Vec<&str> = same.filter(|name| words(name) == own).copied().collect();
    if !same.is_empty() {
        return same;
    }
    let near = options.iter().filter(sends);
    let near = near.filter(|name| !words(name).is_disjoint(&own));
    near.copied().collect()
}

/// The options that `signIn(provider)` of NextAuth can run: its function
/// `signIn` for each provider, and the one of the provider.
pub(crate) fn next_auth<'o>(provider: Option<&str>, options: &[&'o str]) -> Vec<&'o str> {
    let runs = |name: &str| match (name, provider) {
        ("signIn", _) => true,
        ("sendVerificationRequest", own) => {
            own.is_none_or(|own| own == "email" || own == "nodemailer")
        }
        // A provider of the app itself can have each name.
        ("authorize", own) => {
            own.is_none_or(|own| !["email", "google", "github", "nodemailer"].contains(&own))
        }
        _ => false,
    };
    options.iter().filter(|name| runs(name)).copied().collect()
}

#[cfg(test)]
mod tests {
    use super::{better_auth, next_auth};

    #[test]
    fn a_call_of_better_auth_runs_the_option_with_its_name() {
        let all = [
            "sendMagicLink",
            "sendVerificationOTP",
            "sendResetPassword",
            "sendVerificationEmail",
            "after",
        ];
        let found = |method: &str| better_auth(method, &all);
        assert_eq!(found("signInMagicLink"), ["sendMagicLink"]);
        assert_eq!(found("requestPasswordReset"), ["sendResetPassword"]);
        assert_eq!(found("sendVerificationEmail"), ["sendVerificationEmail"]);
        assert_eq!(found("signUpEmail"), ["sendVerificationEmail"]);
        // The person has the code already: this call sends nothing.
        assert!(found("signInEmailOTP").is_empty());
        assert!(found("signInSocial").is_empty());
    }

    #[test]
    fn a_call_of_next_auth_runs_the_function_of_its_provider() {
        let all = [
            "authorize",
            "sendVerificationRequest",
            "signIn",
            "session",
            "jwt",
        ];
        let found = |provider| next_auth(provider, &all);
        assert_eq!(found(Some("email")), ["sendVerificationRequest", "signIn"]);
        assert_eq!(found(Some("credentials")), ["authorize", "signIn"]);
        assert_eq!(found(Some("github")), ["signIn"]);
        assert_eq!(
            found(None),
            ["authorize", "sendVerificationRequest", "signIn"]
        );
    }
}
