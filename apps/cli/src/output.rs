//! Text on its way to the console, to a file or to another program.

use std::io::{self, ErrorKind, Write};
use tasklumen_core::shown;
use tasklumen_i18n::Texts;
use unicode_width::UnicodeWidthStr;
use windows::Win32::System::Console::{
    CONSOLE_SCREEN_BUFFER_INFO, GetConsoleScreenBufferInfo, GetStdHandle, STD_OUTPUT_HANDLE,
};

/// So wide is the text if nobody knows how wide the console is.
const USUAL: usize = 80;
/// In a console that is narrower than this, single words would stand below each other.
const NARROWEST: usize = 20;

/// Writes it all at once. A reader that has seen enough, such as `| more`, is no mistake.
pub(crate) fn print(text: &str) -> io::Result<()> {
    let mut output = io::stdout().lock();
    match output
        .write_all(text.as_bytes())
        .and_then(|()| output.flush())
    {
        Err(error) if error.kind() == ErrorKind::BrokenPipe => Ok(()),
        result => result,
    }
}

/// How many columns a line may have.
pub(crate) fn width() -> usize {
    let mut info = CONSOLE_SCREEN_BUFFER_INFO::default();
    // SAFETY: the structure outlives the calls. Without a console, the second one fails.
    let found = unsafe {
        GetStdHandle(STD_OUTPUT_HANDLE)
            .and_then(|output| GetConsoleScreenBufferInfo(output, &raw mut info))
    };
    let columns = i32::from(info.srWindow.Right) - i32::from(info.srWindow.Left);
    match usize::try_from(columns) {
        // The last column stays empty: some consoles begin a new line when it is full.
        Ok(columns) if found.is_ok() && columns > 0 => columns.max(NARROWEST),
        _ => USUAL,
    }
}

/// The texts of an answer. With `--json` a script reads it, and gets every name whole. In a table, and
/// in the answers of `tl mcp`, the middle of a long one is left out.
pub(crate) fn texts(json: bool) -> Texts {
    let texts = Texts::english();
    if json {
        texts.with_whole_names()
    } else {
        texts
    }
}

/// Without characters that mean something else to a console, or to an AI assistant, than a letter. The
/// name of an app or of a window can hold anything, also what moves the cursor, turns the direction of
/// the text or is not seen.
pub(crate) fn clean(text: &str) -> String {
    shown::line(text).into_owned()
}

/// Breaks a text between words, so that no line has more than `width` columns. Only a word that is
/// longer than that gets a longer line: nothing is cut. The lines after the first begin with
/// `indent` spaces.
pub(crate) fn wrap(text: &str, width: usize, indent: usize) -> Vec<String> {
    let mut lines = vec![String::new()];
    let mut used = 0;
    // A space inside a number, such as that before its unit, is none of these.
    for word in text.split(' ').filter(|word| !word.is_empty()) {
        let long = word.width();
        let Some(line) = lines.last_mut() else { break };
        let is_first = line.trim_start().is_empty();
        if is_first || used + 1 + long <= width {
            if !is_first {
                line.push(' ');
                used += 1;
            }
            line.push_str(word);
            used += long;
        } else {
            lines.push(format!("{}{word}", " ".repeat(indent)));
            used = indent + long;
        }
    }
    lines
}

/// Rows with their columns below each other. The last column is as wide as it needs to be.
pub(crate) fn table(rows: &[Vec<String>]) -> String {
    let columns = rows.iter().map(Vec::len).max().unwrap_or(0);
    let widest = |column| {
        let cells = rows.iter().filter_map(|row| row.get(column));
        cells.map(|cell: &String| cell.width()).max().unwrap_or(0)
    };
    let widths: Vec<usize> = (0..columns).map(widest).collect();
    let mut text = String::new();
    for row in rows {
        let mut line = String::new();
        for (cell, width) in row.iter().zip(&widths) {
            line.push_str(cell);
            line.push_str(&" ".repeat(width - cell.width() + 2));
        }
        text.push_str(line.trim_end());
        text.push('\n');
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_text_breaks_between_words() {
        let text = "Your PC is low on memory";
        assert_eq!(wrap(text, 80, 0), [text]);
        assert_eq!(wrap(text, 11, 0), ["Your PC is", "low on", "memory"]);
        assert_eq!(wrap(text, 12, 2), ["Your PC is", "  low on", "  memory"]);
        // A word that does not fit stays whole.
        assert_eq!(wrap("a loooooong b", 5, 0), ["a", "loooooong", "b"]);
        assert_eq!(wrap("", 5, 0), [""]);
        // A number keeps its unit.
        assert_eq!(wrap("only 3\u{a0}GB", 6, 0), ["only", "3\u{a0}GB"]);
        // Two columns for each of these letters.
        assert_eq!(wrap("浏览 器浏", 8, 0), ["浏览", "器浏"]);
    }

    #[test]
    fn a_name_cannot_act_on_the_console() {
        assert_eq!(clean("App\u{1b}[2J\r\n\u{202e}A\u{9b}"), "App[2J A");
        assert_eq!(clean("a\u{200b}b\u{e0041}\u{2060}c"), "abc");
        // A letter of Persian that joins no other.
        assert_eq!(clean("می\u{200c}خواهم"), "می\u{200c}خواهم");
        assert_eq!(clean("דפדפן é 浏"), "דפדפן é 浏");
    }

    #[test]
    fn the_columns_of_a_table_line_up() {
        let row = |cells: [&str; 3]| cells.map(str::to_owned).to_vec();
        let rows = [
            row(["Reading", "Value", "Limit"]),
            row(["浏览器", "3 GB", ""]),
            row(["a", "12 GB", "8 GB"]),
        ];
        assert_eq!(
            table(&rows),
            "Reading  Value  Limit\n浏览器   3 GB\na        12 GB  8 GB\n"
        );
        assert_eq!(table(&[]), "");
    }
}
