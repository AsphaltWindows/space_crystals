//! The copy rule (`ARCHITECTURE.md > The design is the spec`, its Comments bullets): a comment or a doc copies no
//! design text, with quote marks or without.
//!
//! - **What is read**: the blocks the history rule reads ([`super::history::blocks`]), their code spans included, a
//!   comment after code on its own ([`super::history::Block::part_of`]: a stat's value on each field is no copy), and
//!   the design (`artifacts/designer/design/**/*.md`), as lowercase words: runs of ASCII letters and digits, with an
//!   apostrophe and the letters after it (`unit's`).
//! - **A copied run**: [`RUN`] words or more in a row that the design holds in the same order.
//! - **A copied quote**: a passage of [`QUOTE_WORDS`] words or more in double quotes inside a code span, which the
//!   history rule doesn't read, with [`QUOTE_RUN`] words of it in a row that the design holds.
//! - **Not a copy**: a citation (a code span that holds a `.md` path, or a path and its ``> Section`` up to the next
//!   punctuation or line), blanked before matching; and words that a string literal of the code holds in the same order
//!   (text the game shows, which the design gives too).
//!
//! The design's word runs are kept as a set of hashes, so that the check reads each word once.

use std::collections::hash_map::DefaultHasher;
use std::fs;
use std::hash::{Hash, Hasher};
use std::path::Path;

use super::history::{Block, blocks, ruled_files};
use super::rule::string_literals;
use super::{DESIGN, root};

/// The words in a row that make a copied run.
const RUN: usize = 10;
/// The words a quoted passage in a code span needs to be read.
const QUOTE_WORDS: usize = 3;
/// The words in a row of such a passage that make it a copy.
const QUOTE_RUN: usize = 4;

/// The lowercase words of `text` ([module docs](self)), each with its offset.
fn words(text: &str) -> Vec<(usize, String)> {
    let b = text.as_bytes();
    let mut found = Vec::new();
    let mut i = 0;
    while i < b.len() {
        if !b[i].is_ascii_alphanumeric() {
            i += 1;
            continue;
        }
        let start = i;
        while i < b.len() && b[i].is_ascii_alphanumeric() {
            i += 1;
        }
        let mut word = text[start..i].to_ascii_lowercase();
        let apostrophe = ["'", "\u{2019}"].iter().find(|a| text[i..].starts_with(**a));
        if let Some(a) = apostrophe
            && b.get(i + a.len()).is_some_and(u8::is_ascii_alphabetic)
        {
            i += a.len();
            let letters = i;
            while i < b.len() && b[i].is_ascii_alphabetic() {
                i += 1;
            }
            word.push('\'');
            word.push_str(&text[letters..i].to_ascii_lowercase());
        }
        found.push((start, word));
    }
    found
}

/// The hash of a word, or of a run of word hashes.
fn key<T: Hash + ?Sized>(of: &T) -> u64 {
    let mut hasher = DefaultHasher::new();
    of.hash(&mut hasher);
    hasher.finish()
}

/// The hashes of the design's runs of [`RUN`] and of [`QUOTE_RUN`] words, each sorted.
struct Design {
    runs: Vec<u64>,
    quote_runs: Vec<u64>,
}

impl Design {
    fn of_texts<'t>(texts: impl IntoIterator<Item = &'t str>) -> Self {
        let (mut runs, mut quote_runs) = (Vec::new(), Vec::new());
        for text in texts {
            let keys = Self::keys_of(&words(text));
            runs.extend(keys.windows(RUN).map(key));
            quote_runs.extend(keys.windows(QUOTE_RUN).map(key));
        }
        for hashes in [&mut runs, &mut quote_runs] {
            hashes.sort_unstable();
            hashes.dedup();
        }
        Self { runs, quote_runs }
    }

    /// The design's markdown files, from the repository's root.
    fn of(root: &Path) -> Self {
        fn walk(dir: &Path, texts: &mut Vec<String>) {
            let entries = fs::read_dir(dir).unwrap_or_else(|e| panic!("{}: {e}", dir.display()));
            for entry in entries.map(|entry| entry.expect("a design folder entry")) {
                let path = entry.path();
                if entry.file_type().is_ok_and(|t| t.is_dir()) {
                    walk(&path, texts);
                } else if path.extension().is_some_and(|extension| extension == "md") {
                    texts.push(fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display())));
                }
            }
        }
        let mut texts = Vec::new();
        walk(&root.join(DESIGN), &mut texts);
        assert!(!texts.is_empty(), "no design read from {}", root.join(DESIGN).display());
        Self::of_texts(texts.iter().map(String::as_str))
    }

    /// The hashes of `words`.
    fn keys_of(words: &[(usize, String)]) -> Vec<u64> {
        words.iter().map(|(_, word)| key(word.as_str())).collect()
    }

    /// Whether the design holds the run of [`RUN`] or of [`QUOTE_RUN`] words whose hashes are `keys`.
    fn holds(&self, keys: &[u64]) -> bool {
        let hashes = if keys.len() == RUN {
            &self.runs
        } else {
            &self.quote_runs
        };
        hashes.binary_search(&key(keys)).is_ok()
    }
}

/// The words of the string literals of `rust_texts`, one literal a line, each word between spaces: a run is a game's
/// text when ` <its words> ` is part of this.
fn literal_words<'t>(rust_texts: impl IntoIterator<Item = &'t str>) -> String {
    let mut found = String::new();
    for text in rust_texts {
        for literal in string_literals(text) {
            let literal = literal.replace("\\n", " ").replace("\\t", " ");
            found.push(' ');
            for (_, word) in words(&literal) {
                found.push_str(&word);
                found.push(' ');
            }
            found.push('\n');
        }
    }
    found
}

/// The single-backtick code spans of `text`, their backticks included.
fn code_spans(text: &[u8]) -> Vec<(usize, usize)> {
    let mut found = Vec::new();
    let mut i = 0;
    while let Some(open) = text[i..].iter().position(|&c| c == b'`').map(|n| i + n) {
        let Some(close) = text[open + 1..].iter().position(|&c| c == b'`').map(|n| open + 1 + n) else {
            break;
        };
        found.push((open, close + 1));
        i = close + 1;
    }
    found
}

/// `block`'s text with its citations blanked, at the same offsets: each code span that holds a `.md` path, and each
/// other `.md` path with the ``> Section`` after it, up to a backtick, `,`, `;`, `:`, a parenthesis, a dash, the end
/// of a sentence or of a line.
fn without_citations(block: &Block) -> String {
    let mut text = block.joined.clone().into_bytes();
    for (open, close) in code_spans(&text) {
        if text[open..close].windows(3).any(|w| w == b".md") {
            text[open..close].fill(b' ');
        }
    }
    let is_path = |c: u8| c.is_ascii_alphanumeric() || matches!(c, b'_' | b'.' | b'/' | b'-');
    let mut from = 0;
    while let Some(at) = text[from..].windows(3).position(|w| w == b".md").map(|n| from + n) {
        let start = (0..at).rev().take_while(|&i| is_path(text[i])).last().unwrap_or(at);
        let mut end = at + 3;
        let after = end + text[end..].iter().take_while(|c| **c == b' ').count();
        if start < at && text.get(after) == Some(&b'>') {
            end = after + 1;
            while end < text.len() {
                let rest = &text[end..];
                let stop = matches!(rest[0], b'`' | b',' | b';' | b':' | b'(' | b')')
                    || rest.starts_with("\u{2014}".as_bytes())
                    || rest.starts_with(b". ")
                    || block.line_starts_at(end);
                if stop {
                    break;
                }
                end += 1;
            }
        }
        if start < at {
            text[start..end].fill(b' ');
        }
        from = end;
    }
    String::from_utf8_lossy(&text).into_owned()
}

/// Each copy of the design in `text` (a Rust file's or a markdown file's), as its line (from 1) and a description.
fn copies_in(text: &str, rust: bool, design: &Design, literals: &str) -> Vec<(usize, String)> {
    let is_literal = |words: &[String]| literals.contains(&format!(" {} ", words.join(" ")));
    let mut found = Vec::new();
    for block in blocks(text, rust) {
        let read = words(&without_citations(&block));
        let ids = Design::keys_of(&read);
        let parts: Vec<usize> = read.iter().map(|&(at, _)| block.part_of(at)).collect();
        let mut copied = vec![false; read.len()];
        for (k, window) in ids.windows(RUN).enumerate() {
            if parts[k] == parts[k + RUN - 1] && design.holds(window) {
                copied[k..k + RUN].fill(true);
            }
        }
        let mut k = 0;
        while k < read.len() {
            let end = k
                + (k..read.len())
                    .take_while(|&j| copied[j] && parts[j] == parts[k])
                    .count();
            if end > k {
                let run: Vec<String> = read[k..end].iter().map(|(_, word)| word.clone()).collect();
                if !is_literal(&run) {
                    let what = format!("a copied run of {} words: `{}`", run.len(), run.join(" "));
                    found.push((block.line_of(read[k].0), what));
                }
            }
            k = end.max(k + 1);
        }
        let joined = &block.joined;
        for (open, close) in code_spans(joined.as_bytes()) {
            let marks: Vec<usize> = joined[open..close].match_indices('"').map(|(i, _)| open + i).collect();
            for pair in marks.as_chunks::<2>().0 {
                let quote = words(&joined[pair[0] + 1..pair[1]]);
                let quoted: Vec<String> = quote.iter().map(|(_, word)| word.clone()).collect();
                let copies = Design::keys_of(&quote)
                    .windows(QUOTE_RUN)
                    .any(|window| design.holds(window));
                if quoted.len() >= QUOTE_WORDS && copies && !is_literal(&quoted) {
                    let what = format!("a design quote in a code span: `\"{}\"`", quoted.join(" "));
                    found.push((block.line_of(pair[0]), what));
                }
            }
        }
    }
    found.sort_by_key(|(line, _)| *line);
    found
}

#[test]
fn comments_copy_no_design() {
    let root = root();
    let design = Design::of(&root);
    let files = ruled_files(&root);
    let literals = literal_words(
        files
            .iter()
            .filter(|(_, _, rust)| *rust)
            .map(|(_, text, _)| text.as_str()),
    );
    let mut found = Vec::new();
    for (file, text, rust) in &files {
        for (line, what) in copies_in(text, *rust, &design, &literals) {
            found.push(format!("{}:{line}: {what}", file.display()));
        }
    }
    assert!(
        found.is_empty(),
        "{} copies of the design's text in comments and docs: delete the copy and keep the citation, \
         `path/file.md > Section` (`ARCHITECTURE.md > The design is the spec`, Comments):\n{}",
        found.len(),
        found.join("\n")
    );
}

/// The rule on texts of its own: a run across a line break is named with its first line; a citation, a game's text, a
/// run of 9 words and one across two comments after code pass; a design quote in a code span is named, a game's text
/// in one passes.
#[test]
fn a_planted_copy_is_named_with_its_line() {
    let design = Design::of_texts([
        "# Ranks\n\nEach unit gains one rank for every three enemy units it destroys in a single battle, up to rank \
         five.\n\nClick Build Barracks Now to start.",
    ]);
    let planted = r##"/// The rule: each unit gains one rank for every three enemy units it destroys
/// in a single battle, as written.
fn a() {}
/// See `systems/units.md > Each unit gains one rank for every three enemy units it destroys`.
/// Or systems/units.md > Each unit gains one rank for every three enemy units it destroys, as cited.
const S: &str = "Each unit gains one rank for every three enemy units it destroys";
// each unit gains one rank for every three enemy units it destroys: the string.
fn b() {} // only for every three enemy units it destroys in a row
let x = 1; // each unit gains one rank for every
let y = 2; // three enemy units it destroys in a single battle
/// The rule `"up to rank five"` holds, and the button `"Click Build Barracks Now"` too.
fn c() { label("Click Build Barracks Now"); }
"##;
    let literals = literal_words([planted]);
    let found = |text, rust| -> Vec<String> {
        copies_in(text, rust, &design, &literals)
            .into_iter()
            .map(|(line, what)| format!("{line}: {what}"))
            .collect()
    };
    assert_eq!(
        found(planted, true),
        [
            "1: a copied run of 16 words: `each unit gains one rank for every three enemy units it destroys in a \
             single battle`",
            "11: a design quote in a code span: `\"up to rank five\"`",
        ]
    );
    let doc = "Intro.\n\nA doc copies units it destroys in a single battle, up to rank five, here.\n";
    assert_eq!(
        found(doc, false),
        ["3: a copied run of 11 words: `units it destroys in a single battle up to rank five`"]
    );
}
