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
    /// The names on the security list (repositories and crates).
    pub security_list: &'a BTreeSet<String>,
    /// The diff equals the formatter applied to the base (the caller ran the proof).
    pub format_proven: bool,
    /// Every changed line is a reviewed pin (the caller ran the proof).
    pub pins_proven: bool,
    /// The head removes or loosens a test or a kit row (read from the diff by the check).
    pub loosens_test: bool,
}

/// The paths of the review-depth data, the security list, the release settings and the workflows: a head that touches one changes the gate itself.
const GATE_PATHS: [&str; 6] = [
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

fn is_checklist(path: &str) -> bool {
    file_name(path) == "CHECKLIST.md"
}

/// Text a person reads: markdown anywhere and `docs/`, `knowledge/`; not the release text and the package's self-description.
fn is_docs(path: &str) -> bool {
    let name = file_name(path);
    if name == "CHANGELOG.md" || name == "README.md" {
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
    let all_docs = diff.paths.iter().all(|p| is_checklist(p) || is_docs(p));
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
    if diff.security_list.contains(diff.repository) {
        facts.insert(fact::SECURITY_LIST.to_owned());
    }
    if diff.loosens_test {
        facts.insert(fact::LOOSENS_TEST.to_owned());
    }
    if diff.paths.iter().any(|p| {
        GATE_PATHS
            .iter()
            .any(|g| p == g || (g.ends_with('/') && p.starts_with(g)))
    }) {
        facts.insert(fact::TOUCHES_GATE.to_owned());
    }
    facts
}
