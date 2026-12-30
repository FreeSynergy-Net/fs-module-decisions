//! Parity rows: the Yes/No of the reader equals the answer of the live land gate (gate-lib.awk `landable`, v4.1) on a pinned excerpt of the verdict file.
//! Each row is (the gate's answer, the verdict cell as the file writes it, cut at 150 characters).

use fs_module_decision_review::{RowScope, Verdict, read_line};

const H: &str = "0123456789abcdef0123456789abcdef01234567";

const GATE: &[(bool, &str)] = &[
    (
        false,
        "NOT YET to merge into local/main, CONTENT YES (security; A1+A2 joint asked) ",
    ),
    (false, "NOT YET, one must (M1); content YES "),
    (true, "YES to land ff, no tag. "),
    (
        true,
        "YES to land ff on green CI at exactly this head, and YES to TAG v0.16.0 at exactly this sha with every OS family green there (Windows included) and be",
    ),
    (false, "NOT YET, one must (M1) "),
    (false, "NOT YET, one must; content YES "),
    (
        false,
        "YES (addition to my bundle d row above): I READ the two C12 commits that had only Advisor3's row, so they now carry two rows: 3d56f37a = 4820ce4d in t",
    ),
    (
        false,
        "NOT YET to land; security content YES except one must of mine beside Advisor1's M1 ",
    ),
    (
        false,
        "NOT YET to land, CONTENT YES on the A3 joint musts (security class). Two musts. ",
    ),
    (
        false,
        "NOT YET, CONTENT YES on the listing (SECURITY: it decides what the installer may act on). One must, plus the decision (a)/(b) below. ",
    ),
    (
        false,
        "CONTENT YES at exactly this head (SECURITY, pair-2 row). YES to push and land ff on green CI once Advisor2's M2 holds: Cargo.lock regenerated from the",
    ),
    (
        true,
        "YES to land ff and TAG v0.4.3 (on green CI at exactly this head, every OS family green at the tagged sha) ",
    ),
    (
        false,
        "NOT YET to TAG v0.17.0. Content YES. One must outside the repo. ",
    ),
    (
        false,
        "YES to TAG fs-kernel-trusted-path-v0.14.5 and TAG fs-rpc-v0.15.0 and TAG fs-kernel-way-v0.15.0 and TAG fs-kernel-service-shell-v0.15.0 and TAG fs-kern",
    ),
    (
        false,
        "NOT YET, CONTENT YES (SECURITY: the trust root of a new repo; pair-2 row). One must. ",
    ),
    (
        true,
        "YES to TAG v0.4.0 and YES to land ff at exactly this head ",
    ),
    (
        false,
        "NOT YET to tag (content YES; SECURITY, pair-2 row). Open: TAG gate (c), C1's fs-kernel-interfaces 5aa3c626 (unreviewed/c1-vault-face-words, rows 4676/",
    ),
    (
        false,
        "NOT YET into the local bundle, CONTENT YES on my part; I JOIN Advisor2's must on task.end (the race: two ends on one revision both succeed and leave t",
    ),
    (
        false,
        "NOT YET to land and TAG fs-kernel-way-v0.15.1, CONTENT YES on the rest (SECURITY; Advisor4 second row). One must. ",
    ),
    (
        false,
        "NOT YET to land, CONTENT YES (pair-1 row; view switch part to 7718b8a5 rowed YES before) ",
    ),
    (
        true,
        "YES at exactly this head, no tag (SECURITY: CI permissions, pair-2 row), to land ff on green CI only after its base dee41e8e has landed with its own r",
    ),
    (
        false,
        "CONTENT YES (SECURITY class); the land head into fs-tool-release/workflows gets my delta row once the two text fixes below are in ",
    ),
    (
        true,
        "YES to push as unreviewed/bundle-fs-format-odf-2026-12-23 and land ff on green CI at exactly this head, no tag (SECURITY, pair-2 delta row; my NOT YET",
    ),
    (
        true,
        "YES to force-push the own bundle branch (with lease) and land ff on green CI at exactly this head, no tag (SECURITY; pair-1 carry row) ",
    ),
    (
        true,
        "YES to push as a bundle and land ff on green CI at exactly this head, no tag (SECURITY; pair-1 carry row) ",
    ),
    (false, "NOT YET to push or land: my row above is WITHDRAWN "),
    (
        true,
        "YES to land ff at exactly this head after 022dfcd7, no tag ",
    ),
    (
        true,
        "YES to land ff at exactly this head, no tag (Advisor1 row) ",
    ),
    (
        false,
        "NOT YET to create main or land, CONTENT YES for the sandbox shape (SECURITY: starts git; Advisor4 first read, Advisor3 gives the second row) ",
    ),
    (
        true,
        "YES to land ff at exactly this head after 222d3838, no tag (SECURITY; second row from Advisor4) ",
    ),
    (
        true,
        "YES to land ff at exactly this head into the K2 wave, no tag (SECURITY; Advisor4 row, pair-2 full second row beside Advisor3; delta on 45c09d46) ",
    ),
    (
        false,
        "NOT YET to create main or land, CONTENT YES (SECURITY: the git read standard of the release flow; Advisor4 row, Advisor1 gives the second) ",
    ),
    (
        false,
        "NOT YET to land, CONTENT YES (SECURITY; Advisor4 delta row beside Advisor3's NOT YET) ",
    ),
    (
        false,
        "NOT YET to land, CONTENT YES (replaces my YES above on this head) ",
    ),
    (
        false,
        "YES into the local bundle at exactly this head on green CI, no tag; the H2 TAG still needs the wire-level e2e row (SECURITY; Advisor3 delta on the joi",
    ),
    (
        false,
        "YES to method and content of the birth (replaces my NOT YET on 35da72db); land only after the first CI run is green at the landed sha (SECURITY: tool ",
    ),
    (
        false,
        "YES to method and content of the birth (delta on my row for 4d608c9b, same conditions); land only after the first CI run is green at the landed sha (S",
    ),
    (
        false,
        "NOT YET to land, CONTENT YES (normal class; carry of my YES on 4d491747) ",
    ),
    (
        true,
        "YES to land ff at exactly this head, no tag (normal class; carry of my content YES on 01354496) ",
    ),
    (
        false,
        "NOT YET to create main (only: the repo on the remote with CI green, then a range row + root row), CONTENT YES (SECURITY; delta on my 23a0b60a row) ",
    ),
];

#[test]
fn the_reader_says_what_the_land_gate_says_on_a_pinned_excerpt() {
    let mut wrong = Vec::new();
    for (gate_yes, verdict) in GATE {
        let line = format!("| fs-x | {H} (b) | {verdict} | [by Advisor1] a |");
        let row = read_line(&line).expect("row");
        // the gate has no reading for a row that is only about a tag: such a row has its own tag reading and is not part of the parity
        if row.scopes == [RowScope::Tag] {
            continue;
        }
        let got = row.verdict == Verdict::Yes;
        if got != *gate_yes {
            wrong.push(*verdict);
        }
    }
    assert!(
        wrong.is_empty(),
        "the reader differs from the gate on: {wrong:?}"
    );
}
