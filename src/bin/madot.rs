// Madot: markdown to "plain" text, with centered titles, etc.
use anyhow::Result;
use pulldown_cmark::{
    Event, HeadingLevel, Options, Parser, Tag, TagEnd, TextMergeStream,
};
use std::io::{IsTerminal, Read, stdin};

/// Character width
const WIDTH: usize = 72;

/// Text style tags
#[derive(Clone, Copy, Debug)]
enum TextStyle {
    /// `<em>` tag; single `_` or `*`
    Emphasis,
    /// `<strong>` tag; double `__` or `**`
    Strong,
    /// `<del>` tag; single or double `~` (strikethrough)
    Strikethrough,
}

impl TextStyle {
    /// Get canonical string slice
    fn as_str(self) -> &'static str {
        match self {
            TextStyle::Emphasis => "_",
            TextStyle::Strong => "**",
            TextStyle::Strikethrough => "~",
        }
    }
}

/// Text Delimiter
#[derive(Clone, Copy, Debug)]
enum Delimiter {
    /// Start delimiter (left-flanking)
    Start(TextStyle),
    /// End delimiter (right-flanking)
    End(TextStyle),
}

impl Delimiter {
    /// Get spacing between words with delimiter
    fn spacing(self, word1: &str, word2: &str) -> usize {
        match self {
            Delimiter::Start(_) => {
                if word1.ends_with('“')
                    || word1.ends_with('‘')
                    || word1.ends_with('—')
                {
                    return 0;
                }
            }
            Delimiter::End(_) => {
                if word2.starts_with(',')
                    || word2.starts_with('.')
                    || word2.starts_with('?')
                    || word2.starts_with('”')
                    || word2.starts_with('’')
                    || word2.starts_with('—')
                {
                    return 0;
                }
            }
        }
        spacing(word1, word2)
    }
}

/// Get spacing between two words
fn spacing(word1: &str, word2: &str) -> usize {
    if word1.is_empty() {
        0
    } else if is_double_space(word1, word2) {
        2
    } else {
        if word1.ends_with('_')
            && let Some(ch) = word2.chars().next()
            && !ch.is_alphabetic()
        {
            0
        } else {
            1
        }
    }
}

/// Check if spacing between two words should be double
///
/// If the second word is not capitalized, assume that the punctuation is for
/// an interjection in the middle of a sentence.
fn is_double_space(word1: &str, word2: &str) -> bool {
    is_capitalized(word2)
        && (word1.ends_with('.') && !is_abbrev(word1)
            || word1.ends_with('?')
            || word1.ends_with('!')
            || word1.ends_with(".”")
            || word1.ends_with("?”")
            || word1.ends_with("!”")
            || word1.ends_with(".’")
            || word1.ends_with("?’")
            || word1.ends_with("!’")
            || word1.ends_with(".)")
            || word1.ends_with("?)")
            || word1.ends_with("!)"))
}

// Is a word capitalized? (first alphabetic character)
fn is_capitalized(word: &str) -> bool {
    word.chars()
        .find_map(|ch| ch.is_alphabetic().then_some(ch.is_uppercase()))
        .unwrap_or(false)
}

/// Check if a word is an abbreviation ending in '.'
fn is_abbrev(word: &str) -> bool {
    word.ends_with('.') && word.chars().count() == 2 && word != "I."
        || word.ends_with("Mr.")
        || word.ends_with("MR.")
        || word.ends_with("Mrs.")
        || word.ends_with("MRS.")
        || word.ends_with("Dr.")
        || word.ends_with("DR.")
        || word.ends_with("St.")
        || word.ends_with("ST.")
}

/// Text line handler
#[derive(Clone, Debug, Default)]
struct Line {
    /// String value
    val: String,
    /// Delimiter tag
    delimiter: Option<Delimiter>,
}

impl Line {
    /// Create a new line
    fn new() -> Self {
        Line::default()
    }

    /// Handle a markdown event
    fn event(&mut self, ev: Event) {
        match ev {
            Event::Start(Tag::Heading { level, .. }) => {
                self.heading_start(level);
            }
            Event::End(TagEnd::Heading(level)) => {
                self.heading_end(level);
            }
            Event::HardBreak => self.append_delimiter(None),
            Event::Text(text) => self.append_text(&text),
            Event::Start(Tag::Emphasis) => self
                .append_delimiter(Some(Delimiter::Start(TextStyle::Emphasis))),
            Event::End(TagEnd::Emphasis) => {
                self.append_delimiter(Some(Delimiter::End(TextStyle::Emphasis)))
            }
            Event::Start(Tag::Strong) => {
                self.append_delimiter(Some(Delimiter::Start(TextStyle::Strong)))
            }
            Event::End(TagEnd::Strong) => {
                self.append_delimiter(Some(Delimiter::End(TextStyle::Strong)))
            }
            Event::Start(Tag::Strikethrough) => self.append_delimiter(Some(
                Delimiter::Start(TextStyle::Strikethrough),
            )),
            Event::End(TagEnd::Strikethrough) => self.append_delimiter(Some(
                Delimiter::End(TextStyle::Strikethrough),
            )),
            Event::Start(Tag::Paragraph) => self.append_delimiter(None),
            Event::End(TagEnd::Paragraph) => self.append_delimiter(None),
            _ => {}
        }
    }

    /// Start a heading
    fn heading_start(&mut self, level: HeadingLevel) {
        self.finish();
        let lines = match level {
            HeadingLevel::H1 => 3,
            HeadingLevel::H2 => 4,
            HeadingLevel::H3 => 1,
            _ => 0,
        };
        for _ in 0..lines {
            println!();
        }
    }

    /// End a heading
    fn heading_end(&mut self, level: HeadingLevel) {
        let val = self.val.as_str().trim();
        if !val.is_empty() {
            let width = val.chars().count();
            let indent = match level {
                HeadingLevel::H6 => WIDTH.saturating_sub(width + 1),
                _ => (WIDTH.saturating_sub(width)) / 2,
            };
            for _ in 0..indent {
                print!(" ");
            }
            println!("{val}");
        }
        self.val.clear();
    }

    /// Append a delimiter
    fn append_delimiter(&mut self, delim: Option<Delimiter>) {
        if delim.is_none() {
            self.val.push('\n');
        }
        self.delimiter = delim;
    }

    /// Append text to the line
    fn append_text(&mut self, text: &str) {
        for word in text.split_whitespace() {
            let spaces = match self.delimiter {
                None => spacing(self.last_word(), word),
                Some(delim) => delim.spacing(self.last_word(), word),
            };
            if let Some(Delimiter::End(sty)) = self.delimiter {
                self.val.push_str(sty.as_str());
            }
            for _ in 0..spaces {
                self.val.push(' ');
            }
            if let Some(Delimiter::Start(sty)) = self.delimiter {
                self.val.push_str(sty.as_str());
            }
            self.delimiter = None;
            self.val.push_str(word);
        }
    }

    /// Get the last word
    fn last_word(&self) -> &str {
        match self.val.rsplit_once(' ') {
            Some((_pre, word)) => word,
            None => &self.val,
        }
    }

    /// Get end of line (byte offset)
    fn end(&self) -> Option<usize> {
        let mut idx = None;
        let mut chars = 0;
        for (i, c) in self.val.char_indices() {
            chars += 1;
            if chars > WIDTH {
                return idx;
            } else if c.is_whitespace() {
                idx = Some(i);
                if c == '\n' {
                    return idx;
                }
            }
        }
        None
    }

    /// Get next line (if complete)
    fn next_line(&self) -> Option<&str> {
        self.end().map(|i| (self.val[..i]).trim())
    }

    /// Advance to the next line
    fn advance(&mut self) {
        if let Some(i) = self.end() {
            self.val.replace_range(..=i, "");
            while self.val.starts_with(' ') {
                self.val.remove(0);
            }
        }
    }

    /// Finish the line
    fn finish(&mut self) {
        let val = self.val.as_str().trim();
        if !val.is_empty() {
            println!("{val}");
        }
        self.val.clear();
    }
}

/// Main entry point
fn main() -> Result<()> {
    let mut stdin = stdin();
    if stdin.is_terminal() {
        use yansi::Paint;
        eprintln!("{0} stdin must be redirected {0}", "!!!".bright_yellow());
        return Ok(());
    }
    let mut md = String::new();
    stdin.read_to_string(&mut md)?;
    let mut line = Line::new();
    let mut opt = Options::empty();
    opt.insert(Options::ENABLE_SMART_PUNCTUATION);
    opt.insert(Options::ENABLE_STRIKETHROUGH);
    for ev in TextMergeStream::new(Parser::new_ext(&md, opt)) {
        line.event(ev);
        while let Some(val) = line.next_line() {
            println!("{val}");
            line.advance();
        }
    }
    line.finish();
    Ok(())
}
