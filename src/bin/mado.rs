// Mado: markdown to "plain" text, with centered titles, etc.
use anyhow::Result;
use pulldown_cmark::{
    Event, HeadingLevel, Options, Parser, Tag, TagEnd, TextMergeStream,
};
use std::io::{IsTerminal, Read, stdin};

/// Character width
const WIDTH: usize = 72;

/// Get spacing between two words
fn spacing(word1: &str, word2: &str) -> usize {
    if word1.is_empty() {
        0
    } else {
        let mut cap = false;
        for ch in word2.chars() {
            if ch == '"' || ch == '\'' || ch == '“' || ch == '‘' || ch == '('
            {
                continue;
            }
            if ch.is_uppercase() {
                cap = true;
            }
            break;
        }
        if cap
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
        {
            2
        } else {
            1
        }
    }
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
    /// Current delimiter
    delimiter: Option<&'static str>,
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
            Event::HardBreak => self.delimiter("\n"),
            Event::Text(text) => self.append_text(&text),
            Event::Start(Tag::Emphasis) => self.delimiter(" _"),
            Event::End(TagEnd::Emphasis) => self.delimiter("_ "),
            Event::Start(Tag::Strong) => self.delimiter(" **"),
            Event::End(TagEnd::Strong) => self.delimiter("** "),
            Event::Start(Tag::Paragraph) => self.delimiter("\n"),
            Event::End(TagEnd::Paragraph) => self.delimiter("\n"),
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
                HeadingLevel::H6 => WIDTH.saturating_sub(width),
                _ => (WIDTH.saturating_sub(width)) / 2,
            };
            for _ in 0..indent {
                print!(" ");
            }
            println!("{val}");
        }
        self.val.clear();
    }

    /// Add a delimiter
    fn delimiter(&mut self, d: &'static str) {
        self.delimiter = Some(d);
        self.val.push_str(d);
    }

    /// Append text to the line
    fn append_text(&mut self, text: &str) {
        for word in text.trim().split_whitespace() {
            if self.delimiter.is_none() {
                for _ in 0..spacing(self.last_word(), word) {
                    self.val.push(' ');
                }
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
    for ev in TextMergeStream::new(Parser::new(&md)) {
        line.event(ev);
        while let Some(val) = line.next_line() {
            println!("{val}");
            line.advance();
        }
    }
    line.finish();
    Ok(())
}
