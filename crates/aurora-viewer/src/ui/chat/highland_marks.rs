//! Highland: chat text written `*bold*`, `_underlined_` or `/italic/` shown
//! so, on this screen only, without its marks (`**bold**` and `__under__`
//! too). A mark opens at the start of the text or after a space or an
//! opening bracket or quote, before a character that is not a space, and
//! closes after one that is not, before the end, a space or punctuation:
//! `and/or`, `snake_case`, `2*3*4` and `:/` stay as typed. Links are cut
//! out before (`segments`), so a web address keeps its slashes.
//! Preferences › Highland › World and interface › Chat formatting.

use std::sync::atomic::{AtomicBool, Ordering};

/// Preferences › Highland: given every frame by the app.
static ON: AtomicBool = AtomicBool::new(true);

pub fn set_enabled(on: bool) {
    ON.store(on, Ordering::Relaxed);
}

pub fn enabled() -> bool {
    ON.load(Ordering::Relaxed)
}

/// What a run of text is drawn with.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Marks {
    pub bold: bool,
    pub underline: bool,
    pub italic: bool,
}

impl Marks {
    fn with(mut self, mark: u8) -> Self {
        match mark {
            b'*' => self.bold = true,
            b'_' => self.underline = true,
            _ => self.italic = true,
        }
        self
    }

    pub fn apply(self, mut e: crate::ui::fonts::TextEmphasis) -> crate::ui::fonts::TextEmphasis {
        e.strong |= self.bold;
        e.underline |= self.underline;
        e.italics |= self.italic;
        e
    }
}

fn space_or_open(c: u8) -> bool {
    c.is_ascii_whitespace() || b"([{\"'<".contains(&c) || c == b'*' || c == b'_' || c == b'/'
}

fn space_or_end(c: u8) -> bool {
    c.is_ascii_whitespace() || b".,!?;:)]}\"'>-".contains(&c) || c == b'*' || c == b'_' || c == b'/'
}

/// The marks' length at `i`: 2 for `**` and `__`, else 1.
fn mark_len(b: &[u8], i: usize) -> usize {
    let c = b[i];
    if c != b'/' && b.get(i + 1) == Some(&c) { 2 } else { 1 }
}

/// Where the mark opened at `i` (`len` long) closes: the index of its
/// closing mark.
fn closing(b: &[u8], i: usize, len: usize) -> Option<usize> {
    let c = b[i];
    let start = i + len;
    if b.get(start).is_none_or(|x| x.is_ascii_whitespace()) {
        return None;
    }
    let mut j = start + 1;
    while j + len <= b.len() {
        if b[j] == b'\n' {
            return None;
        }
        if b[j..j + len].iter().all(|&x| x == c)
            && !b[j - 1].is_ascii_whitespace()
            && b.get(j + len).is_none_or(|&x| x != c && space_or_end(x))
        {
            return Some(j);
        }
        j += 1;
    }
    None
}

/// `text` cut into runs and their marks, the marks themselves left out.
/// One run with no marks when there are none.
pub fn runs(text: &str) -> Vec<(&str, Marks)> {
    let mut out = Vec::new();
    cut(text, Marks::default(), &mut out);
    out
}

fn cut<'a>(text: &'a str, marks: Marks, out: &mut Vec<(&'a str, Marks)>) {
    let b = text.as_bytes();
    let (mut plain, mut i) = (0, 0);
    while i < b.len() {
        let c = b[i];
        if matches!(c, b'*' | b'_' | b'/') && (i == 0 || space_or_open(b[i - 1]) && b[i - 1] != c) {
            let len = mark_len(b, i);
            if let Some(j) = closing(b, i, len) {
                if plain < i {
                    out.push((&text[plain..i], marks));
                }
                cut(&text[i + len..j], marks.with(c), out);
                i = j + len;
                plain = i;
                continue;
            }
        }
        i += 1;
    }
    if plain < b.len() || out.is_empty() {
        out.push((&text[plain..], marks));
    }
}

/// Does `text` hold a mark to draw (and is the formatting on)?
pub fn any(text: &str) -> bool {
    enabled() && text.bytes().any(|c| matches!(c, b'*' | b'_' | b'/')) && runs(text).iter().any(|(_, m)| *m != Marks::default())
}

#[cfg(test)]
mod tests {
    use super::*;

    const B: Marks = Marks { bold: true, underline: false, italic: false };
    const U: Marks = Marks { bold: false, underline: true, italic: false };
    const I: Marks = Marks { bold: false, underline: false, italic: true };
    const N: Marks = Marks { bold: false, underline: false, italic: false };

    #[test]
    fn the_three_marks_and_their_doubles() {
        assert_eq!(runs("a *b* c"), vec![("a ", N), ("b", B), (" c", N)]);
        assert_eq!(runs("_u_ /i/"), vec![("u", U), (" ", N), ("i", I)]);
        assert_eq!(runs("**two words**!"), vec![("two words", B), ("!", N)]);
        assert_eq!(runs("__x__"), vec![("x", U)]);
    }

    #[test]
    fn marks_inside_marks() {
        assert_eq!(runs("*bold _and under_*"), vec![("bold ", B), ("and under", Marks { underline: true, ..B })]);
    }

    #[test]
    fn what_stays_as_typed() {
        for t in ["and/or", "snake_case_name", "2*3*4", ":/", "* not *", "a * b", "*open", "/ x /", "x/y/z"] {
            assert_eq!(runs(t), vec![(t, N)], "{t}");
            assert!(!any(t), "{t}");
        }
    }

    #[test]
    fn not_across_lines() {
        assert_eq!(runs("*a\nb*"), vec![("*a\nb*", N)]);
    }
}
