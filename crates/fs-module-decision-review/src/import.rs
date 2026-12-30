//! The reading of a verdict table (one markdown table row per verdict) into review rows: the shadow import, values only, nothing is stored.
//!
//! Pattern: Parser (a table row in, a typed row or a named reject out) – the same reading as the land gate scripts: a head is a full 40-hex sha at
//! parenthesis depth 0 of the head cell, a sha after the word "twin" is not a head, a cell that starts with TAG is a tag row, an unclosed `(` makes the
//! row unreadable. Nothing is guessed: what does not fit is a reject with its reason, never a row.

use crate::{RowScope, Verdict, is_head};

/// One imported row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Imported {
    /// The repositories of the row (a cell may list several, joined by commas).
    pub repositories: Vec<String>,
    /// Every head of the row (full 40 lower-case hex).
    pub heads: Vec<String>,
    /// The advisor marker (`Advisor3`), taken from the first marker of the line.
    pub advisor: String,
    /// Yes only for a landable or tag YES; every other verdict cell is a no (nothing is guessed as a yes).
    pub verdict: Verdict,
    /// What the row is about (a row can be about more than one thing: a land row that also says TAG).
    pub scopes: Vec<RowScope>,
}

/// Why a line is not an imported row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reject {
    /// Not a table row of three cells or more.
    NotARow,
    /// No advisor marker `[by AdvisorN]` on the line.
    NoAdvisor,
    /// The head cell has an unclosed `(`.
    Unclosed,
    /// The head cell names no full 40-hex head at parenthesis depth 0.
    NoHead,
    /// The verdict cell is empty.
    NoVerdict,
}

fn strip_parens(cell: &str) -> Option<String> {
    let mut depth = 0u32;
    let mut out = String::new();
    for c in cell.chars() {
        match c {
            '(' => depth += 1,
            ')' => depth = depth.saturating_sub(1),
            _ if depth == 0 => out.push(c),
            _ => {}
        }
    }
    let closed = cell.chars().fold(0i64, |d, c| match c {
        '(' => d + 1,
        ')' => (d - 1).max(0),
        _ => d,
    }) == 0;
    closed.then_some(out)
}

fn hex_runs(text: &str) -> Vec<(usize, &str)> {
    let mut runs = Vec::new();
    let mut start = None;
    for (at, c) in text
        .char_indices()
        .chain(std::iter::once((text.len(), ' ')))
    {
        let hex = c.is_ascii_digit() || ('a'..='f').contains(&c);
        match (hex, start) {
            (true, None) => start = Some(at),
            (false, Some(from)) => {
                runs.push((from, &text[from..at]));
                start = None;
            }
            _ => {}
        }
    }
    runs
}

/// The text before a sha holds the word `twin`: a CI twin of a head is not a head, and neither is any sha after it.
fn after_twin(before: &str) -> bool {
    let lower = before.to_lowercase();
    // every sha after the word at depth 0 is the twin or later: no head (fail closed, nothing in between is read)
    lower.contains("twin")
}

fn heads_of(cell: &str) -> Option<Vec<String>> {
    let flat = strip_parens(cell)?;
    if flat.trim_start_matches([' ', '`', '*']).starts_with("TAG") {
        return Some(Vec::new());
    }
    Some(
        hex_runs(&flat)
            .into_iter()
            .filter(|(at, run)| is_head(run) && !after_twin(&flat[..*at]))
            .map(|(_, run)| run.to_owned())
            .collect(),
    )
}

/// A text contains `word` or `word` with its first letter in the other case: the gate's `[Nn]ot yet`.
fn has_either_case(text: &str, word: &str) -> bool {
    let mut other = word.to_owned();
    if let Some(first) = other.get_mut(0..1) {
        if first.chars().all(|c| c.is_ascii_lowercase()) {
            first.make_ascii_uppercase();
        } else {
            first.make_ascii_lowercase();
        }
    }
    text.contains(word) || text.contains(&other)
}

/// The holding phrases of the land gate, exactly (case as the gate writes them).
fn holds(v: &str) -> bool {
    has_either_case(v, "not yet")
        || has_either_case(v, "no landing")
        || has_either_case(v, "landing waits")
        || has_either_case(v, "not to land")
        || has_either_case(v, "not to merge")
        || has_either_case(v, "do not land")
        || has_either_case(v, "do not merge")
        || has_either_case(v, "before landing")
        || [
            "land after",
            "land only after",
            "land ff after",
            "land ff only after",
            "Land after",
            "Land only after",
            "Land ff after",
            "Land ff only after",
        ]
        .iter()
        .any(|w| v.contains(w))
        || v.contains("NO to land")
        || v.contains("not landable")
        || v.contains("WITHDRAW")
        || v.contains("CONTENT YES")
}

fn starts_with_yes(v: &str) -> bool {
    v.get(..3).is_some_and(|w| w.eq_ignore_ascii_case("yes"))
        && !v[3..].starts_with(|c: char| c.is_ascii_alphabetic())
}

/// A landable YES: exactly the reading of the live land gate (`gate-lib.awk`, `landable`): the verdict (leading space, backquote and star dropped, the first
/// 200 characters) starts with YES, says it lands (to land, land ff, to merge, to ff, create main) and holds none of the holding phrases.
fn landable(verdict: &str) -> bool {
    let v: String = verdict
        .trim_start_matches([' ', '`', '*'])
        .chars()
        .take(200)
        .collect();
    starts_with_yes(&v)
        && ["to land", "land ff", "to merge", "to ff", "create main"]
            .iter()
            .any(|w| v.contains(w))
        && !holds(&v)
}

/// A YES for a tag row (the gate has no reading of its own for it): starts with YES, says `to tag` or `and tag`, holds none of the holding phrases.
fn tag_yes(verdict: &str) -> bool {
    let v: String = verdict
        .trim_start_matches([' ', '`', '*'])
        .chars()
        .take(200)
        .collect();
    let lower = v.to_lowercase();
    starts_with_yes(&v) && (lower.contains("to tag") || lower.contains("and tag")) && !holds(&v)
}

fn scopes_of(head_cell: &str, verdict: &str) -> Vec<RowScope> {
    let lower = verdict.trim_start_matches([' ', '`', '*']).to_lowercase();
    let mut scopes = Vec::new();
    if head_cell
        .trim_start_matches([' ', '`', '*'])
        .starts_with("TAG")
        || lower.starts_with("yes to tag")
        || lower.starts_with("no to tag")
        || lower.contains("to tag v")
        || lower.contains("and tag")
    {
        scopes.push(RowScope::Tag);
    }
    if ["to land", "land ff", "to merge", "to ff", "create main"]
        .iter()
        .any(|w| lower.contains(w))
    {
        scopes.push(RowScope::Land);
    }
    if lower.contains("content") {
        scopes.push(RowScope::Content);
    }
    if lower.contains("branch ci") || lower.contains("ci only") {
        scopes.push(RowScope::PushCi);
    }
    if scopes.is_empty() {
        scopes.push(RowScope::Land);
    }
    scopes
}

/// Reads one table line.
///
/// # Errors
/// The reason the line is no row (see [`Reject`]).
pub fn read_line(line: &str) -> Result<Imported, Reject> {
    if !line.starts_with('|') || line.starts_with("|---") || line.starts_with("| repo |") {
        return Err(Reject::NotARow);
    }
    let cells: Vec<&str> = line.split('|').skip(1).collect();
    if cells.len() < 3 {
        return Err(Reject::NotARow);
    }
    let marker = line.find("[by Advisor").ok_or(Reject::NoAdvisor)?;
    let advisor: String = line[marker + 4..]
        .chars()
        .take_while(|c| *c != ']')
        .collect();
    let verdict_cell = cells[2].trim();
    if verdict_cell.is_empty() {
        return Err(Reject::NoVerdict);
    }
    let heads = heads_of(cells[1]).ok_or(Reject::Unclosed)?;
    let tag_row = cells[1]
        .trim_start_matches([' ', '`', '*'])
        .starts_with("TAG");
    if heads.is_empty() && !tag_row {
        return Err(Reject::NoHead);
    }
    let repositories = cells[0]
        .split(',')
        .filter_map(|part| {
            part.trim_start_matches([' ', '`', '*'])
                .split([' ', '`', '*'])
                .next()
                .filter(|w| !w.is_empty())
                .map(str::to_owned)
        })
        .collect();
    let scopes = scopes_of(cells[1], verdict_cell);
    Ok(Imported {
        repositories,
        heads,
        advisor,
        verdict: if landable(verdict_cell) || (scopes == [RowScope::Tag] && tag_yes(verdict_cell)) {
            Verdict::Yes
        } else {
            Verdict::No
        },
        scopes,
    })
}

/// The report of a whole table.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Report {
    /// The rows read.
    pub rows: Vec<Imported>,
    /// How many lines were rejected, per reason, with the first line number of each.
    pub rejects: Vec<(Reject, usize, usize)>,
}

/// Reads a whole table: every readable row, and a count per reject reason with the first line it happened on.
#[must_use]
pub fn read_table(text: &str) -> Report {
    let mut report = Report::default();
    for (n, line) in text.lines().enumerate() {
        match read_line(line) {
            Ok(row) => report.rows.push(row),
            Err(Reject::NotARow) => {}
            Err(why) => match report.rejects.iter_mut().find(|(r, _, _)| *r == why) {
                Some((_, count, _)) => *count += 1,
                None => report.rejects.push((why, 1, n + 1)),
            },
        }
    }
    report
}
