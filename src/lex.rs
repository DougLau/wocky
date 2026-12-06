use crate::argot::Argot;
use crate::word::{Lexeme, WordClass};
use std::collections::HashMap;
use std::fmt;
use std::sync::LazyLock;
use yansi::{Paint, Style};

/// Static lexicon
static LEXICON: LazyLock<Lexicon> = LazyLock::new(make_builtin);

/// Make builtin lexicon
fn make_builtin() -> Lexicon {
    let mut lex = Lexicon::default();
    for argot in Argot::all() {
        for (i, line) in argot.csv().lines().enumerate() {
            match Lexeme::try_from(line) {
                Ok(word) => {
                    lex.insert(word.with_argot(Some(*argot)));
                }
                Err(_) => {
                    panic!("Bad word in {argot:?} csv:{} `{line}`", i + 1)
                }
            }
        }
    }
    lex
}

/// Get built-in lexicon
pub fn builtin() -> &'static Lexicon {
    &LEXICON
}

/// Check if a character is an apostrophe
///
/// Unicode has several different apostrophes:
///  - ' `U+0027` (ASCII APOSTROPHE)
///  - ʼ `U+02BC` (MODIFIER LETTER APOSTROPHE) -- glottal stop
///  - ’ `U+2019` (RIGHT SINGLE QUOTATION MARK) -- recommended by Unicode!
///  - ＇ `U+FF07` (FULLWIDTH APOSTROPHE)
pub fn is_apostrophe(c: char) -> bool {
    c == '\u{0027}' || c == '\u{02BC}' || c == '\u{2019}' || c == '\u{FF07}'
}

/// Make word to check lexicon
pub fn make_word(word: &str) -> String {
    let mut w = String::with_capacity(word.len());
    for c in word.chars() {
        if is_apostrophe(c) {
            w.push('\'');
        } else {
            for cl in c.to_lowercase() {
                w.push(cl);
            }
        }
    }
    w
}

/// Lexicon of words
#[derive(Default, Clone)]
pub struct Lexicon {
    /// All lexemes
    words: Vec<Lexeme>,
    /// All word forms
    forms: HashMap<String, Vec<usize>>,
}

impl IntoIterator for Lexicon {
    type Item = Lexeme;
    type IntoIter = std::vec::IntoIter<Self::Item>;

    fn into_iter(mut self) -> Self::IntoIter {
        self.words.sort();
        self.words.into_iter()
    }
}

impl fmt::Display for Lexicon {
    fn fmt(&self, fmt: &mut fmt::Formatter) -> fmt::Result {
        let cyan = Style::new().bright_cyan().bold();
        let yellow = Style::new().bright_yellow().bold();
        let bright = Style::new().bright().bold();
        let dim = Style::new().dim();
        let widths: Vec<_> = WordClass::all()
            .iter()
            .map(|wc| {
                let count =
                    self.iter().filter(|lx| lx.word_class() == *wc).count();
                let width = count.checked_ilog10().unwrap_or(0) + 1;
                4.max(width as usize)
            })
            .collect();
        write!(fmt, "{}     ", "Argot".paint(yellow))?;
        for (wc, width) in WordClass::all().iter().zip(&widths) {
            write!(fmt, " | {:>#width$}", wc.paint(cyan))?;
        }
        writeln!(fmt, " | {}", "Total".paint(bright))?;
        write!(fmt, "----------")?;
        for (_wc, width) in WordClass::all().iter().zip(&widths) {
            write!(fmt, "-|{:-<width$}-", "-")?;
        }
        writeln!(fmt, "-|------")?;
        for argot in Argot::all() {
            write!(fmt, "{:10}", argot.paint(yellow))?;
            for (wc, width) in WordClass::all().iter().zip(&widths) {
                let count = self
                    .iter()
                    .filter(|lx| {
                        lx.word_class() == *wc && lx.argot() == Some(*argot)
                    })
                    .count();
                if count > 0 {
                    write!(fmt, " | {count:width$}")?;
                } else {
                    write!(fmt, " | {:width$}", count.paint(dim))?;
                }
            }
            let count =
                self.iter().filter(|lx| lx.argot() == Some(*argot)).count();
            writeln!(fmt, " | {:5}", count.paint(bright))?;
        }
        write!(fmt, "{}     ", "*any*".paint(bright))?;
        for (wc, width) in WordClass::all().iter().zip(&widths) {
            let count = self.iter().filter(|lx| lx.word_class() == *wc).count();
            write!(fmt, " | {:width$}", count.paint(bright))?;
        }
        let count = self.words.len();
        writeln!(fmt, " | {:5}", count.paint(bright))?;
        writeln!(fmt, "\nTotal word forms: {}", self.forms().count())?;
        Ok(())
    }
}

impl Lexicon {
    /// Create a new empty lexicon
    pub fn new() -> Self {
        Lexicon::default()
    }

    /// Insert a lexeme (word) into the lexicon
    pub fn insert(&mut self, word: Lexeme) {
        for form in word.forms() {
            self.insert_form(form);
        }
        self.words.push(word);
    }

    /// Insert a word form
    fn insert_form(&mut self, word: &str) {
        let n = self.words.len();
        if let Some(nums) = self.forms.get_mut(word) {
            nums.push(n);
        } else {
            let nums = vec![n];
            self.forms.insert(word.to_lowercase(), nums);
        }
    }

    /// Check if lexicon contains a word form
    pub fn contains(&self, word: &str) -> bool {
        self.forms.contains_key(&make_word(word))
    }

    /// Get all lexeme entries containing a word form
    pub fn word_entries(&self, word: &str) -> Vec<&Lexeme> {
        if let Some(indices) = self.forms.get(&make_word(word)) {
            let mut entries = Vec::with_capacity(indices.len());
            for i in indices {
                entries.push(&self.words[*i]);
            }
            return entries;
        }
        vec![]
    }

    /// Get an iterator of all word forms (lowercase)
    pub fn forms(&self) -> impl Iterator<Item = &String> {
        self.forms.keys()
    }

    /// Get an iterator of all lexemes (words)
    pub fn iter(&self) -> impl Iterator<Item = &Lexeme> {
        self.words.iter()
    }
}
