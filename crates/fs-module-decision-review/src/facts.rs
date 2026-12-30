//! The facts of a head, computed from its diff and the lists: never taken from the lander.
//!
//! Pattern: Specification – each fact is one small check over the changed paths; a path that fits no machine kind is code (an unknown file is never
//! machine). The two facts that need a recomputation (format, pins) come from the proof the caller ran, never from a path.

use std::collections::BTreeSet;

use crate::fact;

/// What the module needs to compute the facts of one head.
#[derive(Clone, Debug)]
pub struct Diff<'a> {
    /// The repository.
    pub repository: &'a str,
    /// The paths the head changes, relative to the repository root, `/` as the separator.
    pub paths: &'a [String],
    /// The crates the head changes (the packages of the changed paths).
    pub crates: &'a [String],
    /// Paths that code reads (an `include_str!`, a data file) or that an agent reads as instructions: never docs, whatever their name.
    pub read_by_code: &'a [String],
    /// The security list as the tool reads it.
    pub security_list: &'a SecurityList,
    /// The diff equals the formatter applied to the base (the caller ran the proof).
    pub format_proven: bool,
    /// Every changed line is a reviewed pin (the caller ran the proof).
    pub pins_proven: bool,
    /// The head removes or loosens a test or a kit row (read from the diff by the check).
    pub loosens_test: bool,
}

/// The security list as the tool reads it (`data/security-list.toml`): approval repositories, approval crates and approval prefixes. A repository is on
/// the list when its name is an entry, starts with a prefix, or the head changes a listed crate. (The org rule decides who may be admitted to release,
/// not the class of a head, so it is not read here.)
#[derive(Clone, Debug, Default)]
pub struct SecurityList {
    /// The listed repositories.
    pub repositories: BTreeSet<String>,
    /// The listed crates.
    pub crates: BTreeSet<String>,
    /// The listed name prefixes (of repositories and crates).
    pub prefixes: Vec<String>,
}

impl SecurityList {
    /// Whether the repository, or a crate the head changes, is on the list.
    #[must_use]
    pub fn names(&self, repository: &str, changed_crates: &[String]) -> bool {
        let prefixed = |name: &str| self.prefixes.iter().any(|p| name.starts_with(p.as_str()));
        self.repositories.contains(repository)
            || prefixed(repository)
            || changed_crates
                .iter()
                .any(|c| self.crates.contains(c) || prefixed(c))
    }
}

/// The paths of the review-depth data, the security list, the release settings and the workflows: a head that touches one changes the gate itself.
const GATE_PATHS: [&str; 8] = [
    ".cargo/config.toml",
    ".fs/",
    "data/review-depth.toml",
    "data/security-list.toml",
    ".fs/release.toml",
    ".github/workflows/",
    ".github/actions/",
    "scripts/check_rust_rules.py",
];

fn file_name(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or(path)
}

/// A path that is not a plain relative path inside the repository: a leading `/`, a backslash, or a `.` or `..` segment (`docs/../data/x.toml` would pass for
/// docs by its prefix). Such a path is code, never docs, never checklist.
fn is_odd(path: &str) -> bool {
    path.starts_with('/')
        || path.contains('\\')
        || path.split('/').any(|part| part == "." || part == "..")
}

fn is_checklist(path: &str) -> bool {
    !is_odd(path) && file_name(path) == "CHECKLIST.md"
}

/// Text a person reads: markdown anywhere and `docs/`, `knowledge/`; not the release text and the package's self-description.
fn is_docs(path: &str, read_by_code: &[String]) -> bool {
    if is_odd(path) {
        return false;
    }
    let name = file_name(path);
    // the release text, the package's self-description and the files an agent reads as instructions are behaviour, never plain docs
    if name == "CHANGELOG.md"
        || name == "README.md"
        || name == "SKILL.md"
        || name == "AGENTS.md"
        || name.starts_with("CLAUDE")
        || path.starts_with(".claude/")
        || read_by_code.iter().any(|p| p == path)
    {
        return false;
    }
    std::path::Path::new(path)
        .extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("md"))
        || path.starts_with("docs/")
        || path.starts_with("knowledge/")
}

/// The facts of a head. No paths at all gives no fact (the head then gets the deepest class).
#[must_use]
pub fn facts_of(diff: &Diff<'_>) -> BTreeSet<String> {
    let mut facts = BTreeSet::new();
    if diff.paths.is_empty() {
        return facts;
    }
    let all_checklist = diff.paths.iter().all(|p| is_checklist(p));
    let all_docs = diff
        .paths
        .iter()
        .all(|p| is_checklist(p) || is_docs(p, diff.read_by_code));
    let machine = all_docs || diff.format_proven || diff.pins_proven;
    if all_checklist {
        facts.insert(fact::ONLY_CHECKLIST.to_owned());
    }
    if all_docs {
        facts.insert(fact::ONLY_DOCS.to_owned());
    }
    if diff.format_proven {
        facts.insert(fact::ONLY_FORMAT.to_owned());
    }
    if diff.pins_proven {
        facts.insert(fact::ONLY_PINS.to_owned());
    }
    if !machine {
        facts.insert(fact::CODE.to_owned());
    }
    if diff.security_list.names(diff.repository, diff.crates) {
        facts.insert(fact::SECURITY_LIST.to_owned());
    }
    if diff.loosens_test {
        facts.insert(fact::LOOSENS_TEST.to_owned());
    }
    // the tool carries its gates in `data/` and `.fs/`: every path there is gate data
    let tool_data = diff.repository == "fs-tool-release"
        && diff
            .paths
            .iter()
            .any(|p| p.starts_with("data/") || p.starts_with(".fs/"));
    if tool_data
        || diff.paths.iter().any(|p| {
            GATE_PATHS
                .iter()
                .any(|g| p == g || (g.ends_with('/') && p.starts_with(g)))
        })
    {
        facts.insert(fact::TOUCHES_GATE.to_owned());
    }
    facts
}

/// Reads a unified diff and says whether the head removes or loosens a test or a kit row (the floor of the review depth: such a head is security class):
/// ANY removed test attribute (one removed test plus one trivial new test must not net to zero), a removed `assert`/`ensure` line, an added `#[ignore]` (also through `cfg_attr`), an
/// added `#[cfg(` line right before a test attribute, an added `|| true`, `if: false` or `continue-on-error`. Only lines of the diff are read, never the
/// lander's words. A `---` line is a file header only when the next line is `+++` (a removed content line that starts with `--` is a content line).
#[must_use]
pub fn loosens_test(diff: &str) -> bool {
    let is_test = |line: &str| {
        line.contains("#[test]") || line.contains("::test]") || line.contains("#[tokio::test")
    };
    let lines: Vec<&str> = diff.lines().collect();
    let mut after_added_cfg = false;
    for (at, line) in lines.iter().enumerate() {
        let header = (line.starts_with("--- ")
            && lines.get(at + 1).is_some_and(|n| n.starts_with("+++ ")))
            || line.starts_with("+++ ");
        let (sign, rest) = match line.chars().next() {
            Some(c @ ('-' | '+')) if !header => (c, &line[1..]),
            _ => (' ', *line),
        };
        let trimmed = rest.trim_start();
        if is_test(rest) && after_added_cfg {
            return true;
        }
        after_added_cfg = sign == '+' && trimmed.starts_with("#[cfg(");
        match sign {
            '-' if is_test(rest)
                || trimmed.starts_with("assert")
                || trimmed.starts_with("ensure") =>
            {
                return true;
            }
            '+' if rest.contains("#[ignore")
                || (rest.contains("cfg_attr(") && rest.contains("ignore"))
                || rest.contains("continue-on-error")
                || rest.contains("|| true")
                || rest.contains("if: false") =>
            {
                return true;
            }
            _ => {}
        }
    }
    false
}
