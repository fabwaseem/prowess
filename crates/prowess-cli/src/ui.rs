// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! Everything the user sees. Text from skills and servers goes through
//! [`clean`], so it cannot move the cursor or hide itself.

use crate::args::GlobalArgs;
use crate::failure::{Failure, exit};
use anstyle::{AnsiColor, Style};
use prowess_audit::Severity;
use std::io::{self, BufRead, IsTerminal, Write};
use std::path::Path;
use unicode_width::{UnicodeWidthChar, UnicodeWidthStr};

pub const BOLD: Style = Style::new().bold();
pub const DIM: Style = Style::new().dimmed();
pub const RED: Style = AnsiColor::Red.on_default();
pub const GREEN: Style = AnsiColor::Green.on_default();
pub const YELLOW: Style = AnsiColor::Yellow.on_default();
pub const CYAN: Style = AnsiColor::Cyan.on_default();

pub struct Ui {
    json: bool,
    quiet: bool,
    pub verbose: bool,
}

pub fn paint(style: Style, text: impl std::fmt::Display) -> String {
    format!("{style}{text}{style:#}")
}

pub fn severity(value: Severity) -> String {
    let style = match value {
        Severity::Critical => RED.bold(),
        Severity::High => RED,
        Severity::Medium => YELLOW,
        Severity::Low | Severity::Info => DIM,
    };
    paint(style, value.label())
}

/// Makes untrusted text safe for one line of a terminal.
pub fn clean(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '\n' | '\r' | '\t' => out.push(' '),
            // Controls, plus characters that reorder or hide text.
            c if c.is_control()
                || matches!(c, '\u{200b}'..='\u{200f}' | '\u{2028}'..='\u{202e}'
                    | '\u{2060}'..='\u{206f}' | '\u{feff}' | '\u{e0000}'..='\u{e007f}') =>
            {
                out.extend(c.escape_unicode());
            }
            c => out.push(c),
        }
    }
    out
}

pub fn clean_lines(text: &str) -> String {
    text.lines().map(clean).collect::<Vec<_>>().join("\n")
}

/// Shortens to `width` columns.
pub fn shorten(text: &str, width: usize) -> String {
    if text.width() <= width {
        return text.to_string();
    }
    let mut used = 1; // for the ellipsis
    let fits = text.chars().take_while(|c| {
        used += c.width().unwrap_or(0);
        used <= width
    });
    let mut out: String = fits.collect();
    out.truncate(out.trim_end().len());
    out.push('…');
    out
}

/// Paths as people write them: no `\\?\`, forward slashes left alone.
pub fn path(value: &Path) -> String {
    let text = value.display().to_string();
    clean(text.strip_prefix(r"\\?\").unwrap_or(&text))
}

pub fn count(number: usize, noun: &str) -> String {
    format!("{number} {noun}{}", if number == 1 { "" } else { "s" })
}

impl Ui {
    pub fn new(args: &GlobalArgs) -> Self {
        Self {
            json: args.json,
            quiet: args.quiet,
            verbose: args.verbose,
        }
    }

    /// The answer to the question asked. Shown even with `--quiet`.
    pub fn data(&self, text: impl std::fmt::Display) {
        if !self.json {
            write_line(anstream::stdout(), &text);
        }
    }

    /// Explanation around the answer.
    pub fn say(&self, text: impl std::fmt::Display) {
        if !self.quiet {
            self.data(text);
        }
    }

    /// Progress. Only useful to someone watching.
    pub fn progress(&self, text: impl std::fmt::Display) {
        if !self.quiet && !self.json && io::stderr().is_terminal() {
            write_line(anstream::stderr(), &paint(DIM, text));
        }
    }

    pub fn warn(&self, text: impl std::fmt::Display) {
        if !self.json {
            write_line(
                anstream::stderr(),
                &format!("{}: {text}", paint(YELLOW.bold(), "warning")),
            );
        }
    }

    pub fn json_document(&self, document: &serde_json::Value) {
        write_line(anstream::stdout(), document);
    }

    pub fn is_json(&self) -> bool {
        self.json
    }

    /// True if there is a person to ask.
    pub fn interactive(&self) -> bool {
        !self.json && io::stdin().is_terminal() && io::stderr().is_terminal()
    }

    pub fn ask(&self, question: &str) -> Result<String, Failure> {
        let mut err = anstream::stderr();
        let mut answer = String::new();
        write!(err, "{question} ")
            .and_then(|()| err.flush())
            .and_then(|()| io::stdin().lock().read_line(&mut answer))
            .map_err(|error| Failure::new("io", format!("could not ask: {error}")))?;
        Ok(answer.trim().to_string())
    }

    /// Asks unless `yes`. Anything but a clear yes is a no.
    pub fn confirm(&self, question: &str, yes: bool) -> Result<(), Failure> {
        if yes {
            return Ok(());
        }
        if !self.interactive() {
            return Err(Failure::new("approval-needed", "this needs your approval")
                .hint("check with --dry-run, then add --yes")
                .exit(exit::APPROVAL));
        }
        match self
            .ask(&format!("{question} [y/N]"))?
            .to_lowercase()
            .as_str()
        {
            "y" | "yes" => Ok(()),
            _ => Err(Failure::new("declined", "nothing was changed").exit(exit::APPROVAL)),
        }
    }

    /// Prints rows in columns. The last column gets the rest of the line.
    pub fn table(&self, rows: &[Vec<String>]) {
        let columns = rows.iter().map(Vec::len).max().unwrap_or(0);
        let widths: Vec<usize> = (0..columns)
            .map(|i| {
                rows.iter()
                    .filter_map(|row| row.get(i))
                    .map(|cell| visible(cell))
                    .max()
                    .unwrap_or(0)
            })
            .collect();
        let line_width = terminal_size::terminal_size().map(|(width, _)| usize::from(width.0));
        for row in rows {
            let mut line = String::new();
            let mut used = 0;
            for (i, cell) in row.iter().enumerate() {
                if i + 1 == row.len() {
                    match line_width {
                        // Styled cells are short; cutting one could lose its reset.
                        Some(total) if !cell.contains('\u{1b}') => {
                            line.push_str(&shorten(cell, total.saturating_sub(used + 1).max(20)));
                        }
                        _ => line.push_str(cell),
                    }
                } else {
                    line.push_str(cell);
                    line.push_str(&" ".repeat(widths[i] - visible(cell) + 2));
                    used += widths[i] + 2;
                }
            }
            self.data(line.trim_end());
        }
    }
}

/// Width without colour codes.
fn visible(text: &str) -> usize {
    anstream::adapter::strip_str(text).to_string().width()
}

fn write_line(mut out: impl Write, text: &dyn std::fmt::Display) {
    if let Err(error) = writeln!(out, "{text}") {
        // `prowess list | head` closes our output early. That is normal.
        let code = if error.kind() == io::ErrorKind::BrokenPipe {
            0
        } else {
            1
        };
        std::process::exit(code);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn untrusted_text_cannot_control_the_terminal() {
        assert_eq!(clean("a\u{1b}[2Jb\nc"), "a\\u{1b}[2Jb c");
        assert_eq!(clean("x\u{202e}y\u{9b}z"), "x\\u{202e}y\\u{9b}z");
        assert_eq!(clean("ünï 日本"), "ünï 日本");
    }

    #[test]
    fn shortening_counts_columns() {
        assert_eq!(shorten("hello", 5), "hello");
        assert_eq!(shorten("hello world", 7), "hello…");
        assert_eq!(shorten("日本語日本語", 6), "日本…");
    }
}
