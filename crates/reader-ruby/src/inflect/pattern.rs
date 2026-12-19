//! The small form of the regular expressions of the inflection rules of
//! Active Support (27e, D414): literals, groups with `|`, `(?:…)`,
//! classes `[…]` and `[^…]`, `?` after a group, `^` and `$`, always case
//! insensitive. Each rule of Rails fits this form. Because no part
//! repeats more than once, a pattern expands into a short list of plain
//! sequences, and the first sequence that matches at the first position
//! is the match of Ruby (`String#sub`).

/// One step of a plain sequence.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Step {
    Char(char),
    /// A class: its characters, and true when it is negated.
    Class(Vec<char>, bool),
    Open(usize),
    Close(usize),
    Start,
    End,
}

/// A pattern: its plain sequences in the order of preference, and the
/// number of its groups.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Pattern {
    sequences: Vec<Vec<Step>>,
    groups: usize,
}

/// The parse of one pattern text; `None` for a text outside the form.
struct Parser<'a> {
    chars: &'a [char],
    at: usize,
    groups: usize,
}

impl Parser<'_> {
    /// The alternatives until `)` or the end, each as its sequences.
    fn alternatives(&mut self) -> Option<Vec<Vec<Step>>> {
        let mut all = Vec::new();
        loop {
            all.extend(self.sequence()?);
            match self.chars.get(self.at) {
                Some('|') => self.at += 1,
                _ => return Some(all),
            }
        }
    }

    /// One alternative: each choice of its groups, in the order of
    /// preference.
    fn sequence(&mut self) -> Option<Vec<Vec<Step>>> {
        let mut out: Vec<Vec<Step>> = vec![Vec::new()];
        while let Some(&c) = self.chars.get(self.at) {
            let choices: Vec<Vec<Step>> = match c {
                '|' | ')' => break,
                '(' => {
                    self.at += 1;
                    let group = if self.chars.get(self.at..self.at + 2) == Some(&['?', ':']) {
                        self.at += 2;
                        None
                    } else {
                        self.groups += 1;
                        Some(self.groups)
                    };
                    let inner = self.alternatives()?;
                    if self.chars.get(self.at) != Some(&')') {
                        return None;
                    }
                    self.at += 1;
                    let mut choices: Vec<Vec<Step>> = inner
                        .into_iter()
                        .map(|mut steps| {
                            if let Some(index) = group {
                                steps.insert(0, Step::Open(index));
                                steps.push(Step::Close(index));
                            }
                            steps
                        })
                        .collect();
                    if self.chars.get(self.at) == Some(&'?') {
                        self.at += 1;
                        choices.push(Vec::new());
                    }
                    choices
                }
                '[' => {
                    self.at += 1;
                    let negated = self.chars.get(self.at) == Some(&'^');
                    if negated {
                        self.at += 1;
                    }
                    let mut set = Vec::new();
                    loop {
                        match self.chars.get(self.at) {
                            Some(']') => break,
                            Some(c) if c.is_ascii_alphanumeric() => {
                                set.push(c.to_ascii_lowercase())
                            }
                            _ => return None,
                        }
                        self.at += 1;
                    }
                    self.at += 1;
                    vec![vec![Step::Class(set, negated)]]
                }
                '^' => {
                    self.at += 1;
                    vec![vec![Step::Start]]
                }
                '$' => {
                    self.at += 1;
                    vec![vec![Step::End]]
                }
                c if c.is_alphanumeric() || c == '_' || c == ' ' || c == '-' => {
                    self.at += 1;
                    vec![vec![Step::Char(c.to_lowercase().next().unwrap_or(c))]]
                }
                _ => return None,
            };
            let mut next = Vec::with_capacity(out.len() * choices.len());
            for head in &out {
                for choice in &choices {
                    let mut steps = head.clone();
                    steps.extend(choice.iter().cloned());
                    next.push(steps);
                }
            }
            if next.len() > 64 {
                return None;
            }
            out = next;
        }
        Some(out)
    }
}

impl Pattern {
    /// The pattern of a text in the form, or `None`.
    pub(crate) fn new(text: &str) -> Option<Pattern> {
        let chars: Vec<char> = text.chars().collect();
        let mut parser = Parser {
            chars: &chars,
            at: 0,
            groups: 0,
        };
        let sequences = parser.alternatives()?;
        (parser.at == chars.len()).then_some(Pattern {
            sequences,
            groups: parser.groups,
        })
    }

    /// The word with the first match replaced by `replacement`, in which
    /// `\1` names a group (an empty text for a group that took no part);
    /// `None` when the pattern does not match.
    pub(crate) fn replace(&self, word: &str, replacement: &str) -> Option<String> {
        let chars: Vec<char> = word.chars().collect();
        for start in 0..=chars.len() {
            for steps in &self.sequences {
                if let Some((end, groups)) = self.at(&chars, start, steps) {
                    let mut out: String = chars[..start].iter().collect();
                    let mut rest = replacement.chars().peekable();
                    while let Some(c) = rest.next() {
                        match (c, rest.peek().and_then(|d| d.to_digit(10))) {
                            ('\\', Some(index)) => {
                                rest.next();
                                if let Some(Some((from, to))) = groups.get(index as usize) {
                                    out.extend(&chars[*from..*to]);
                                }
                            }
                            _ => out.push(c),
                        }
                    }
                    out.extend(&chars[end..]);
                    return Some(out);
                }
            }
        }
        None
    }

    /// The end and the groups of a match of one sequence at `start`.
    #[allow(clippy::type_complexity)]
    fn at(
        &self,
        chars: &[char],
        start: usize,
        steps: &[Step],
    ) -> Option<(usize, Vec<Option<(usize, usize)>>)> {
        let mut groups: Vec<Option<(usize, usize)>> = vec![None; self.groups + 1];
        let mut at = start;
        for step in steps {
            match step {
                Step::Char(want) => {
                    let c = chars.get(at)?;
                    if c.to_lowercase().next() != Some(*want) {
                        return None;
                    }
                    at += 1;
                }
                Step::Class(set, negated) => {
                    let c = chars.get(at)?.to_ascii_lowercase();
                    if set.contains(&c) == *negated {
                        return None;
                    }
                    at += 1;
                }
                Step::Open(index) => groups[*index] = Some((at, at)),
                Step::Close(index) => {
                    if let Some((from, _)) = groups[*index] {
                        groups[*index] = Some((from, at));
                    }
                }
                Step::Start if at != 0 => return None,
                Step::End if at != chars.len() => return None,
                Step::Start | Step::End => {}
            }
        }
        Some((at, groups))
    }
}

#[cfg(test)]
mod tests {
    use super::Pattern;

    fn replace(pattern: &str, word: &str, replacement: &str) -> Option<String> {
        Pattern::new(pattern)
            .expect("a pattern")
            .replace(word, replacement)
    }

    #[test]
    fn the_form_of_the_rules_matches_as_ruby() {
        assert_eq!(replace("$", "order", "s").as_deref(), Some("orders"));
        assert_eq!(
            replace("([^aeiouy]|qu)y$", "query", "\\1ies").as_deref(),
            Some("queries")
        );
        assert_eq!(replace("([^aeiouy]|qu)y$", "day", "\\1ies"), None);
        assert_eq!(
            replace("(?:([^f])fe|([lr])f)$", "half", "\\1\\2ves").as_deref(),
            Some("halves")
        );
        assert_eq!(
            replace("(bus)(es)?$", "buses", "\\1").as_deref(),
            Some("bus")
        );
        assert_eq!(replace("^(ox)en", "oxen", "\\1").as_deref(), Some("ox"));
        assert_eq!(replace("^(m|l)ice$", "slice", "\\1ouse"), None);
        assert_eq!(
            replace("(P)erson$", "Salesperson", "\\1eople").as_deref(),
            Some("Salespeople")
        );
        assert!(Pattern::new("a+").is_none());
        assert!(Pattern::new("(a").is_none());
    }
}
