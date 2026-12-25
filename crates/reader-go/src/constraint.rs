//! The build constraints of a Go file for `linux/amd64` (05a, "When go
//! cannot answer"): the name of the file, `//go:build` and `// +build`,
//! as the package `go/build` reads them.

/// The systems and the processors that a file name can hold
/// (`internal/syslist` of Go).
const SYSTEMS: [&str; 18] = [
    "aix",
    "android",
    "darwin",
    "dragonfly",
    "freebsd",
    "hurd",
    "illumos",
    "ios",
    "js",
    "linux",
    "nacl",
    "netbsd",
    "openbsd",
    "plan9",
    "solaris",
    "wasip1",
    "windows",
    "zos",
];
const PROCESSORS: [&str; 24] = [
    "386",
    "amd64",
    "amd64p32",
    "arm",
    "arm64",
    "arm64be",
    "armbe",
    "loong64",
    "mips",
    "mips64",
    "mips64le",
    "mips64p32",
    "mips64p32le",
    "mipsle",
    "ppc",
    "ppc64",
    "ppc64le",
    "riscv",
    "riscv64",
    "s390",
    "s390x",
    "sparc",
    "sparc64",
    "wasm",
];

/// The start of a Go file.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Header {
    /// The name of the package clause.
    pub package: Option<String>,
    /// The expression of `//go:build`.
    build: Option<String>,
    /// The lines `// +build` before the last empty line of the header.
    plus: Vec<String>,
}

/// Reads the comments before the package clause, and the clause.
pub(crate) fn header(text: &str) -> Header {
    let mut found = Header::default();
    let mut rest = text.strip_prefix('\u{feff}').unwrap_or(text);
    // The lines `+build` since the last empty line: they count only when
    // an empty line follows.
    let mut waiting = Vec::new();
    let mut blocks = false;
    loop {
        rest = rest.trim_start_matches([' ', '\t', '\r']);
        if let Some(after) = rest.strip_prefix('\n') {
            if !blocks {
                found.plus.append(&mut waiting);
            }
            rest = after;
        } else if rest.starts_with("//") {
            let (line, after) = rest.split_once('\n').unwrap_or((rest, ""));
            rest = after;
            let line = line.trim_end();
            if let Some(expression) = line.strip_prefix("//go:build") {
                if expression.is_empty() || expression.starts_with([' ', '\t']) {
                    // Two lines are an error of `go`, as an empty one.
                    let first = found.build.is_none();
                    found.build = Some(if first { expression.trim() } else { "" }.to_owned());
                }
            } else if let Some(tags) = line[2..].trim_start().strip_prefix("+build")
                && (tags.is_empty() || tags.starts_with([' ', '\t']))
            {
                waiting.push(tags.trim().to_owned());
            }
        } else if let Some(after) = rest.strip_prefix("/*") {
            let Some((_, after)) = after.split_once("*/") else {
                return found;
            };
            // No line `+build` counts after such a comment; the rest of
            // its line is not an empty line.
            blocks = true;
            rest = after.trim_start_matches([' ', '\t', '\r']);
            rest = rest.strip_prefix('\n').unwrap_or(rest);
        } else {
            break;
        }
    }
    found.package = rest.strip_prefix("package").and_then(|after| {
        let after = after
            .starts_with([' ', '\t'])
            .then(|| after.trim_start_matches([' ', '\t']))?;
        let end = after
            .find(|c: char| !c.is_alphanumeric() && c != '_')
            .unwrap_or(after.len());
        (end > 0).then(|| after[..end].to_owned())
    });
    found
}

/// True when `go` builds the file for `linux/amd64`.
pub(crate) fn file_is_built(name: &str, header: &Header) -> bool {
    if !name_is_built(name) {
        return false;
    }
    match &header.build {
        Some(expression) => Reader::new(expression).whole(),
        None => header.plus.iter().all(|line| {
            line.split_whitespace().any(|any| {
                any.split(',').all(|tag| match tag.strip_prefix('!') {
                    Some(tag) => !is_on(tag),
                    None => is_on(tag),
                })
            })
        }),
    }
}

/// `x_linux.go`, `x_amd64.go` and `x_linux_amd64.go`, also before
/// `_test`: only these names have a system or a processor.
fn name_is_built(name: &str) -> bool {
    let stem = name.split('.').next().unwrap_or_default();
    // The part before the first `_` never counts: `linux.go` is built.
    let Some((_, stem)) = stem.split_once('_') else {
        return true;
    };
    let mut words: Vec<&str> = stem.split('_').collect();
    if words.last() == Some(&"test") {
        words.pop();
    }
    let Some(last) = words.pop() else {
        return true;
    };
    if PROCESSORS.contains(&last) {
        let system = words.pop().filter(|word| SYSTEMS.contains(word));
        return last == "amd64" && system.is_none_or(is_on);
    }
    !SYSTEMS.contains(&last) || is_on(last)
}

/// True for a tag that is on: the system, the processor, `cgo`, `gc` and
/// each release of Go. A computer with the Go of the `go.mod` has each
/// release up to it; the tag of a newer one is off there, and on here.
fn is_on(tag: &str) -> bool {
    matches!(tag, "linux" | "amd64" | "unix" | "cgo" | "gc" | "amd64.v1")
        || tag
            .strip_prefix("go1.")
            .is_some_and(|minor| !minor.is_empty() && minor.bytes().all(|b| b.is_ascii_digit()))
}

/// The deepest nesting of an expression that the reader follows.
const DEEPEST: usize = 100;

/// Reads the expression of `//go:build`: `||`, `&&`, `!`, brackets, tags.
struct Reader<'a> {
    rest: &'a str,
    broken: bool,
}

impl<'a> Reader<'a> {
    fn new(text: &'a str) -> Self {
        Reader {
            rest: text,
            broken: false,
        }
    }

    /// The value; false for an expression that cannot be read, as `go`
    /// then leaves the file out.
    fn whole(mut self) -> bool {
        let value = self.any(0);
        value && !self.broken && self.rest.trim().is_empty()
    }

    fn takes(&mut self, sign: &str) -> bool {
        self.rest = self.rest.trim_start();
        match self.rest.strip_prefix(sign) {
            Some(rest) => {
                self.rest = rest;
                true
            }
            None => false,
        }
    }

    fn any(&mut self, depth: usize) -> bool {
        let mut value = self.all(depth);
        while !self.broken && self.takes("||") {
            value |= self.all(depth);
        }
        value
    }

    fn all(&mut self, depth: usize) -> bool {
        let mut value = self.one(depth);
        while !self.broken && self.takes("&&") {
            value &= self.one(depth);
        }
        value
    }

    fn one(&mut self, depth: usize) -> bool {
        if depth > DEEPEST {
            self.broken = true;
            return false;
        }
        if self.takes("!") {
            return !self.one(depth + 1);
        }
        if self.takes("(") {
            let value = self.any(depth + 1);
            self.broken |= !self.takes(")");
            return value;
        }
        let end = self
            .rest
            .find(|c: char| !c.is_alphanumeric() && c != '_' && c != '.')
            .unwrap_or(self.rest.len());
        let (tag, rest) = self.rest.split_at(end);
        self.rest = rest;
        self.broken |= tag.is_empty();
        is_on(tag)
    }
}

#[cfg(test)]
mod tests;
