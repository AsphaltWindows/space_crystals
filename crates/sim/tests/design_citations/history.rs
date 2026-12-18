//! The history rule (`ARCHITECTURE.md > The design is the spec`, its Comments bullets): a comment or a doc quotes no
//! design text and records no history.
//!
//! - **What is read**: a Rust file's comments and string literals (plain and raw, an `#[ignore = "..."]` reason
//!   included) and a markdown file's paragraphs, but not `docs/playtest/` (generated), fenced code blocks or code spans
//!   (backticks). A block (consecutive comment lines, or a paragraph) is one text, its lines joined, so that a quote or
//!   a code span wrapped across lines pairs up. In a literal, the double-quote rule doesn't apply, and a line with no
//!   letter is data (a map's heights).
//! - **What is forbidden**: a slice or phase name (`M5-T`, `slice Q`, `**(D)**`, `phase A5`); a change entry's number
//!   (four digits, the first 0); the phrase `design change`, in any case, `changes` and `changed` too; a question
//!   number outside a `Placeholder (QNNNN point N)` mark; a `plan decision` or risk, by name or id, and any reference
//!   to the Director's plan; a passage of three words or more in double quotes (quote marks pair in order: the first
//!   with the second, and an odd one out is named too).

use std::fs;
use std::path::{Path, PathBuf};

use super::rule::{code, prose, string_ranges};
use super::{root, scanned_files};

/// The text of a line in a block: a Rust line without its comment marker, a markdown line whole.
fn line_text(line: &str, rust: bool) -> &str {
    let line = line.trim();
    if !rust {
        return line;
    }
    let line = ["//!", "///", "//", "/*"]
        .iter()
        .find_map(|m| line.strip_prefix(m))
        .unwrap_or(line);
    let line = line.strip_suffix("*/").unwrap_or(line);
    match line.strip_prefix('*') {
        Some(rest) if !rest.starts_with('*') => rest.trim(),
        _ => line.trim(),
    }
}

/// Blank (with spaces, so that offsets stay) each code span of `text`, its backticks included, and each
/// `Placeholder (QNNNN ...)` mark.
fn blank_code_and_marks(text: &mut [u8]) {
    let mut i = 0;
    while let Some(open) = text[i..].iter().position(|&c| c == b'`').map(|n| i + n) {
        let Some(close) = text[open + 1..].iter().position(|&c| c == b'`').map(|n| open + 1 + n) else {
            break;
        };
        text[open..=close].fill(b' ');
        i = close + 1;
    }
    blank_marks(text);
}

/// Blank each `Placeholder (QNNNN ...)` mark of `text`, with spaces.
fn blank_marks(text: &mut [u8]) {
    let mark = b"Placeholder (Q";
    let mut from = 0;
    while let Some(at) = text[from..]
        .windows(mark.len())
        .position(|w| w == mark)
        .map(|n| from + n)
    {
        let digits = &text[at + mark.len()..];
        if digits.len() >= 4
            && digits[..4].iter().all(u8::is_ascii_digit)
            && let Some(close) = text[at..].iter().position(|&c| c == b')')
        {
            text[at..=at + close].fill(b' ');
        }
        from = at + mark.len();
    }
}

fn is_word(c: u8) -> bool {
    c.is_ascii_alphanumeric() || c == b'_'
}

/// The word tokens of `text`: maximal runs of ASCII letters, digits and `_`, as their offsets.
fn tokens(text: &str) -> Vec<(usize, usize)> {
    let bytes = text.as_bytes();
    let mut found = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        if is_word(bytes[i]) {
            let start = i;
            while i < bytes.len() && is_word(bytes[i]) {
                i += 1;
            }
            found.push((start, i));
        } else {
            i += 1;
        }
    }
    found
}

/// A phase id, the whole of `word`: `A5`, `R3c`, `AQe2`, or two capitals and a digit at most (`CP`).
fn is_phase_id(word: &str) -> bool {
    let b = word.as_bytes();
    let upper = b.iter().take(2).take_while(|c| c.is_ascii_uppercase()).count();
    if upper == 0 {
        return false;
    }
    if upper == 2 && (b.len() == 2 || (b.len() == 3 && b[2].is_ascii_digit())) {
        return true;
    }
    let mut i = upper + usize::from(b.get(upper).is_some_and(u8::is_ascii_lowercase));
    let digits = b[i..].iter().take_while(|c| c.is_ascii_digit()).count();
    if digits == 0 {
        return false;
    }
    i += digits;
    i += usize::from(b.get(i).is_some_and(u8::is_ascii_lowercase));
    i += usize::from(b.get(i).is_some_and(u8::is_ascii_digit));
    i == b.len()
}

/// A slice's letter, the whole of `word`: one or two capitals and a digit at most.
fn is_slice_letter(word: &str) -> bool {
    let b = word.as_bytes();
    let upper = b.iter().take_while(|c| c.is_ascii_uppercase()).count();
    (1..=2).contains(&upper) && (b.len() == upper || (b.len() == upper + 1 && b[upper].is_ascii_digit()))
}

fn all_digits(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|c| c.is_ascii_digit())
}

/// Each mark of design text or history in `text` (code spans and `Placeholder` marks already blanked), as its offset
/// and a description, in order.
fn history_marks(text: &str, quotes: bool) -> Vec<(usize, String)> {
    const PLAN: &str = "a reference to the Director's plan";
    let mut found: Vec<(usize, String)> = Vec::new();
    let mut add = |at: usize, end: usize, what: &str| found.push((at, format!("{what} `{}`", &text[at..end])));
    let toks = tokens(text);
    let word = |k: usize| toks.get(k).map(|&(s, e)| &text[s..e]);
    // The token after `k`, if one space apart, and where it ends.
    let next_of = |k: usize| {
        let &(s, _) = toks.get(k + 1)?;
        (toks[k].1 + 1 == s && text.as_bytes()[s - 1] == b' ').then(|| (&text[s..toks[k + 1].1], toks[k + 1].1))
    };
    for (k, &(s, e)) in toks.iter().enumerate() {
        let w = &text[s..e];
        let next = next_of(k);
        let next_word = next.map(|(n, _)| n);
        let next_end = next.map_or(e, |(_, end)| end);
        if w.strip_prefix('M').is_some_and(all_digits) {
            if text[e..].starts_with('-') {
                let tail = text[e + 1..].bytes().take_while(u8::is_ascii_alphanumeric).count();
                if tail > 0 {
                    add(s, e + 1 + tail, "a slice name");
                }
            }
            if next_word == Some("plan") && k > 0 && word(k - 1) == Some("the") && next_of(k - 1).is_some() {
                add(toks[k - 1].0, next_end, PLAN);
            }
        }
        if matches!(w, "slice" | "Slice" | "slices" | "Slices") && next_word.is_some_and(is_slice_letter) {
            add(s, next_end, "a slice name");
        }
        if matches!(w, "phase" | "Phase" | "phases" | "Phases") && next_word.is_some_and(is_phase_id) {
            add(s, next_end, "a phase name");
        }
        // A decimal's fraction (`0.0625`) is a number, not an entry's.
        if w.len() == 4 && w.starts_with('0') && all_digits(w) && !text[..s].ends_with('.') {
            add(s, e, "a change entry's number");
        }
        if w.len() == 5 && w.starts_with('Q') && all_digits(&w[1..]) {
            add(s, e, "a question number");
        }
        if matches!(w, "plan" | "Plan") && matches!(next_word, Some("decision" | "decisions")) {
            add(s, next_end, "a plan decision");
        }
        if w.len() == 3 && (w.starts_with('D') || w.starts_with('T')) && all_digits(&w[1..]) {
            add(s, e, "a plan decision id");
        }
        if matches!(w, "risk" | "Risk") && next_word.is_some_and(|n| n.starts_with('R') && all_digits(&n[1..])) {
            add(s, next_end, "a plan risk id");
        }
        if matches!(w, "plan" | "Plan") {
            let rest = text[e..].strip_prefix("'s").unwrap_or(&text[e..]);
            if let Some(after) = rest.strip_prefix(' ')
                && let Some(p) = ["acceptance", "§", "risk"].iter().find(|p| after.starts_with(**p))
            {
                add(s, text.len() - after.len() + p.len(), PLAN);
            }
        }
        if matches!(w, "the" | "The") && text[e..].starts_with(" plan's") {
            let after = e + " plan's".len();
            if !text.as_bytes().get(after).is_some_and(|&c| is_word(c)) {
                add(s, after, PLAN);
            }
        }
    }
    for (at, _) in text.match_indices("artifacts/director/") {
        add(at, at + "artifacts/director/".len(), PLAN);
    }
    for (at, _) in text.match_indices("**(") {
        let b = text.as_bytes();
        if b.get(at + 3).is_some_and(u8::is_ascii_uppercase) && text[at + 4..].starts_with(")**") {
            add(at, at + 7, "a slice's change mark");
        }
    }
    let lower = text.to_ascii_lowercase();
    for (at, _) in lower.match_indices("design change") {
        let end = at + "design change".len();
        let n = usize::from(matches!(lower.as_bytes().get(end), Some(b's' | b'd')));
        add(at, end + n, "the phrase design change");
    }
    let quote_marks: Vec<usize> = if quotes {
        text.match_indices('"').map(|(i, _)| i).collect()
    } else {
        Vec::new()
    };
    for pair in quote_marks.chunks(2) {
        if let [open, close] = *pair {
            let inside = &text[open + 1..close];
            if inside
                .split(|c: char| !c.is_alphanumeric())
                .filter(|w| !w.is_empty())
                .count()
                >= 3
            {
                add(open, close + 1, "a quoted passage");
            }
        } else {
            add(pair[0], pair[0] + 1, "an unpaired quote mark");
        }
    }
    drop(add);
    found.sort_by_key(|(at, _)| *at);
    found
}

/// Whether the double-quote rule applies to a string literal (it does not: a literal's quotes are its own).
const QUOTES_IN_LITERALS: bool = false;

/// The files whose string literals are not read: the check's own planted marks, and the placeholder list's fixtures
/// (question ids).
const EXEMPT_LITERALS: [&str; 2] = ["design_citations/history.rs", "playtest_docs/placeholders.rs"];

/// One text the rules read: consecutive comment lines, or a paragraph, joined with spaces.
pub(super) struct Block {
    pub(super) joined: String,
    /// Where each line begins in `joined`, and its line number (from 1).
    starts: Vec<(usize, usize)>,
    /// Whether each line is a comment after code on its line.
    trailing: Vec<bool>,
}

impl Block {
    /// The line (from 1) of the offset `at` in `joined`.
    pub(super) fn line_of(&self, at: usize) -> usize {
        self.starts
            .iter()
            .rev()
            .find(|(start, _)| *start <= at)
            .map_or(0, |&(_, line)| line)
    }

    /// Whether a line begins at the offset `at` in `joined`.
    pub(super) fn line_starts_at(&self, at: usize) -> bool {
        self.starts.iter().any(|&(start, _)| start == at)
    }

    /// Each comment after code on its own, with its line (from 1): each one is about the code on its line.
    pub(super) fn trailing_comments(&self) -> Vec<(usize, String)> {
        let mut found = Vec::new();
        for (i, &(start, line)) in self.starts.iter().enumerate() {
            if self.trailing[i] {
                let stop = self.starts.get(i + 1).map_or(self.joined.len(), |&(next, _)| next);
                found.push((line, self.joined[start..stop].trim().to_string()));
            }
        }
        found
    }
}

/// The blocks of `text` (a Rust file's comments or a markdown file's paragraphs), fenced code blocks and
/// double-backtick code spans left out.
pub(super) fn blocks(text: &str, rust: bool) -> Vec<Block> {
    let read = prose(text, rust);
    let lines: Vec<&str> = read.lines().collect();
    let source: Vec<&str> = text.lines().collect();
    let indent = |line: &str| line.len() - line.trim_start().len();
    let mut found = Vec::new();
    let mut fenced = false;
    let mut k = 0;
    while k < lines.len() {
        if lines[k].trim().is_empty() {
            k += 1;
            continue;
        }
        // A block: the lines up to a blank one (code, or the paragraph's end), the lines of a fenced code block in a doc
        // comment left out.
        let mut joined = String::new();
        let (mut starts, mut trailing) = (Vec::new(), Vec::new());
        while k < lines.len() && !lines[k].trim().is_empty() {
            let piece = line_text(lines[k], rust);
            let fence = piece.trim_start().starts_with("```");
            if !fenced && !fence {
                if !joined.is_empty() {
                    joined.push(' ');
                }
                starts.push((joined.len(), k + 1));
                trailing.push(rust && indent(source[k]) < indent(lines[k]));
                joined.push_str(piece);
            }
            fenced ^= fence;
            k += 1;
        }
        if !joined.is_empty() {
            found.push(Block {
                joined,
                starts,
                trailing,
            });
        }
    }
    found
}

/// Each identifier of `code` (a Rust text without its comments and literals) with a part of four digits whose first is
/// 0, as its offset and name: such a part is a change entry's number.
fn identifiers_with_entry_numbers(code: &str) -> Vec<(usize, String)> {
    let mut found = Vec::new();
    let bytes = code.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if !is_word(bytes[i]) {
            i += 1;
            continue;
        }
        let start = i;
        while i < bytes.len() && is_word(bytes[i]) {
            i += 1;
        }
        let word = &code[start..i];
        let numbered = word
            .split('_')
            .any(|part| part.len() == 4 && part.starts_with('0') && all_digits(part));
        if numbered && !word.as_bytes()[0].is_ascii_digit() {
            found.push((start, word.to_string()));
        }
    }
    found
}

/// The offsets of each change entry's path in `text` (`changes/` and four digits), in a code span or not.
fn change_entry_paths(text: &str) -> Vec<usize> {
    text.match_indices("changes/")
        .map(|(at, _)| at)
        .filter(|&at| {
            let digits = &text.as_bytes()[at + "changes/".len()..];
            digits.len() >= 4
                && digits[..4].iter().all(u8::is_ascii_digit)
                && !digits.get(4).is_some_and(u8::is_ascii_digit)
        })
        .collect()
}

/// Each mark of design text or history in `text` (a Rust file's or a markdown file's), as its line (from 1) and a
/// description. With `literals`, a Rust file's string literals are read too, each at the line it starts on.
fn marks_in(text: &str, rust: bool, literals: bool) -> Vec<(usize, String)> {
    let mut found = Vec::new();
    for block in blocks(text, rust) {
        for at in change_entry_paths(&block.joined) {
            found.push((block.line_of(at), "a change entry's path `changes/NNNN`".to_string()));
        }
        let mut bytes = block.joined.clone().into_bytes();
        blank_code_and_marks(&mut bytes);
        let joined = String::from_utf8(bytes).expect("blanking whole spans keeps UTF-8");
        for (at, what) in history_marks(&joined, true) {
            found.push((block.line_of(at), what));
        }
    }
    if rust {
        for (at, name) in identifiers_with_entry_numbers(&code(text)) {
            let line = 1 + text.as_bytes()[..at].iter().filter(|&&c| c == b'\n').count();
            found.push((line, format!("an identifier carries a change entry's number `{name}`")));
        }
    }
    if rust && literals {
        for range in string_ranges(text) {
            let line = 1 + text.as_bytes()[..range.start].iter().filter(|&&c| c == b'\n').count();
            let mut bytes = text[range].as_bytes().to_vec();
            blank_marks(&mut bytes);
            // A line with no letter is data (a map's rows of digits), not a message.
            for row in bytes.split_mut(|&c| c == b'\n') {
                if !row.iter().any(u8::is_ascii_alphabetic) {
                    row.fill(b' ');
                }
            }
            let literal = String::from_utf8(bytes).expect("blanking whole marks keeps UTF-8");
            for (_, what) in history_marks(&literal, QUOTES_IN_LITERALS) {
                found.push((line, format!("in a string literal: {what}")));
            }
        }
    }
    found
}

/// The files the copies rules read, from the repository's root, with their text and whether each is Rust: the scanned
/// files but `docs/playtest/` (the guides say what to check, in the design's words).
pub(super) fn ruled_files(root: &Path) -> Vec<(PathBuf, String, bool)> {
    history_files(root)
        .into_iter()
        .filter(|(file, _, rust)| *rust || !file.starts_with("docs/playtest"))
        .collect()
}

/// The files the history rule reads: the scanned files, `docs/playtest/` included but for its generated parts.
fn history_files(root: &Path) -> Vec<(PathBuf, String, bool)> {
    let mut files = Vec::new();
    for file in scanned_files(root) {
        let rust = file.extension().is_some_and(|extension| extension == "rs");
        let mut text = fs::read_to_string(root.join(&file)).unwrap_or_else(|e| panic!("{}: {e}", file.display()));
        if !rust && file.starts_with("docs/playtest") {
            text = without_generated(&text);
        }
        files.push((file, text, rust));
    }
    files
}

/// `text` with each generated part blanked (spaces, so that lines stay): from a `<!-- generated: NAME, begin` marker
/// to the next `<!-- generated: NAME, end -->` one, both included.
fn without_generated(text: &str) -> String {
    let mut bytes = text.as_bytes().to_vec();
    let mut from = 0;
    while let Some(begin) = text[from..].find("<!-- generated: ").map(|n| from + n) {
        let name_end = text[begin..].find(", begin").map_or(begin, |n| begin + n);
        let name = &text[begin + "<!-- generated: ".len()..name_end];
        let end_marker = format!("<!-- generated: {name}, end -->");
        let Some(end) = text[begin..].find(&end_marker).map(|n| begin + n + end_marker.len()) else {
            break;
        };
        for c in &mut bytes[begin..end] {
            if *c != b'\n' {
                *c = b' ';
            }
        }
        from = end;
    }
    String::from_utf8(bytes).expect("blanking whole ranges keeps UTF-8")
}

/// Each mark in the scanned files, as `file:line: what`.
fn found_marks(root: &Path) -> Vec<String> {
    let mut found = Vec::new();
    for (file, text, rust) in history_files(root) {
        let literals = !EXEMPT_LITERALS.iter().any(|exempt| file.ends_with(exempt));
        for (line, what) in marks_in(&text, rust, literals) {
            found.push(format!("{}:{line}: {what}", file.display()));
        }
    }
    found
}

#[test]
fn comments_quote_no_design_and_record_no_history() {
    let found = found_marks(&root());
    assert!(
        found.is_empty(),
        "{} marks of the design's text or of history in comments and docs: cite the design's location only, \
         `path/file.md > Section`, and leave history to git (`ARCHITECTURE.md > The design is the spec`, Comments):\n{}",
        found.len(),
        found.join("\n")
    );
}

/// The rule on texts of its own: one line of each kind is named with its line; code spans, fences and Placeholder
/// marks are not read, and a quote or a code span wraps across lines.
/// A change entry's path is history, in backticks or not; a design location and a Placeholder mark are not.
#[test]
fn a_change_entry_path_is_named_in_a_code_span_or_not() {
    let text = "// See `artifacts/designer/changes/0645-last-resort.md` and changes/0625-tanks.md.\n\
                // Cite factions/cults/units/seeker.md > Last Resort (ability), Placeholder (Q0269).\n";
    let found: Vec<_> = marks_in(text, true, false);
    assert_eq!(
        found,
        [
            (1, "a change entry's path `changes/NNNN`".to_string()),
            (1, "a change entry's path `changes/NNNN`".to_string()),
            (1, "a change entry's number `0625`".to_string()),
        ]
    );
}

/// A decimal's fraction is not a change entry's number; the same digits after a space or a slash are.
#[test]
fn a_decimal_fraction_is_not_an_entry_number() {
    let text = "// Healed 0.0625 HP a tick, as entry 0625 says.\n";
    let found: Vec<_> = marks_in(text, true, false);
    assert_eq!(found, [(1, "a change entry's number `0625`".to_string())]);
}

#[test]
fn a_planted_history_mark_is_named_with_its_line() {
    let found = |text, rust| -> Vec<String> {
        marks_in(text, rust, false)
            .into_iter()
            .map(|(line, what)| format!("{line}: {what}"))
            .collect()
    };
    let planted = r##"// A slice name M5-T, slices V and F, **(D)**, phase A5 and phase R3c.
fn a() {} // Change 0499 and `0499`.
/// Q0204 is open, `Q0204` is code, Placeholder (Q0204 point 3) is a mark.
fn b() {}
/// The plan decision, T78, D39 and risk R11, the plan's order, the M2 plan,
/// Plan acceptance, Plan § 3, artifacts/director/plan.md.
fn c() {}
/// A quote "the design says
/// so" wrapped, and `a code
/// span` wrapped, "two words" and "not a quote".
fn d() {}
/// ```
/// "a quote in a fence M5-T"
/// ```
"##;
    let expected = [
        "1: a slice name `M5-T`",
        "1: a slice name `slices V`",
        "1: a slice's change mark `**(D)**`",
        "1: a phase name `phase A5`",
        "1: a phase name `phase R3c`",
        "2: a change entry's number `0499`",
        "3: a question number `Q0204`",
        "5: a plan decision `plan decision`",
        "5: a plan decision id `T78`",
        "5: a plan decision id `D39`",
        "5: a plan risk id `risk R11`",
        "5: a reference to the Director's plan `the plan's`",
        "5: a reference to the Director's plan `the M2 plan`",
        "6: a reference to the Director's plan `Plan acceptance`",
        "6: a reference to the Director's plan `Plan §`",
        "6: a reference to the Director's plan `artifacts/director/`",
        "8: a quoted passage `\"the design says so\"`",
        "10: a quoted passage `\"not a quote\"`",
    ];
    assert_eq!(found(planted, true), expected);
    let doc = "Prose with Q0204, `Q0204` and \"a long enough quote\".\n```\nM5-T\n```\n\nNext 0499 paragraph.\n";
    assert_eq!(
        found(doc, false),
        [
            "1: a question number `Q0204`",
            "1: a quoted passage `\"a long enough quote\"`",
            "6: a change entry's number `0499`"
        ]
    );
}

/// The phrase for a change of the design is history in a comment, in any case, with an s or a d after it.
#[test]
fn the_phrase_design_change_is_named_in_a_comment() {
    let text = "// A Guard (Damage 18, design change).\n// The Design Changes and a design changed.\nfn a() {}\n";
    let found: Vec<_> = marks_in(text, true, false);
    assert_eq!(
        found,
        [
            (1, "the phrase design change `design change`".to_string()),
            (2, "the phrase design change `Design Changes`".to_string()),
            (2, "the phrase design change `design changed`".to_string()),
        ]
    );
}

/// A string literal is read as a comment is, at the line it starts on: an entry number, a question number, a phase
/// name and the phrase are named; a Placeholder mark and a literal's long quote are not.
#[test]
fn an_identifier_with_a_four_digit_part_is_named_but_not_in_a_comment_or_literal() {
    let text = "const BEFORE_0205: u8 = 1; // _0240\n\
                fn hidden_0240() { let x = 0.0500_f32; f(\"a_0300\"); }\nfn ok_1234() {}\n";
    let found: Vec<_> = marks_in(text, true, false)
        .into_iter()
        .map(|(line, what)| format!("{line}: {what}"))
        .collect();
    assert_eq!(
        found,
        [
            "1: an identifier carries a change entry's number `BEFORE_0205`",
            "2: an identifier carries a change entry's number `hidden_0240`",
        ]
    );
}

/// A markdown file of the playtest docs is read but for its generated parts, whose lines stay where they are.
#[test]
fn a_generated_part_of_a_playtest_doc_is_not_read() {
    let doc = "Q0049 here\n<!-- generated: list, begin; x -->\nQ0050 and 0301\n<!-- generated: list, end -->\nafter\n";
    let read = without_generated(doc);
    assert_eq!(read.lines().count(), doc.lines().count());
    assert!(read.contains("Q0049") && read.contains("after") && !read.contains("Q0050"));
}

#[test]
fn a_planted_mark_in_a_string_literal_is_named_with_its_line() {
    let text = r##"fn a() {
    assert!(x, "design change 0403: SightRange 8");
    let y = f("Q0204 is open, Placeholder (Q0204 point 3) is a mark");
    let z = r#"phase A5 and "three words in quotes" here"#;
    let ok = "no history here";
}
#[ignore = "on demand (design change)"]
fn b<'a>() {}
"##;
    let found: Vec<_> = marks_in(text, true, true)
        .into_iter()
        .map(|(line, what)| format!("{line}: {what}"))
        .collect();
    assert_eq!(
        found,
        [
            "2: in a string literal: the phrase design change `design change`",
            "2: in a string literal: a change entry's number `0403`",
            "3: in a string literal: a question number `Q0204`",
            "4: in a string literal: a phase name `phase A5`",
            "7: in a string literal: the phrase design change `design change`",
        ]
    );
}
