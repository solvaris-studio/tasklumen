//! The display language of Windows, for every program that says something to the user.

use windows::Win32::Globalization::{GetUserPreferredUILanguages, MUI_LANGUAGE_NAME};
use windows::core::PWSTR;

pub use tasklumen_core::language::{Language, embedded, embedded_message};

/// The language for the account with which this program runs. English if Windows does not say.
pub fn of_windows() -> Language {
    Language::first_of(&preferred())
}

/// The display languages of the user, the first one first: "he-IL", "en-US". Empty if Windows does
/// not say.
pub fn preferred() -> Vec<String> {
    let mut count = 0;
    let mut length = 0;
    // SAFETY: with no buffer, the call only writes the two numbers, whose places live on the stack.
    if unsafe { GetUserPreferredUILanguages(MUI_LANGUAGE_NAME, &mut count, None, &mut length) }
        .is_err()
    {
        return Vec::new();
    }
    let mut buffer = vec![0u16; length as usize];
    // SAFETY: the buffer has the length that Windows asked for, and lives until after the call.
    let read = unsafe {
        GetUserPreferredUILanguages(
            MUI_LANGUAGE_NAME,
            &mut count,
            Some(PWSTR(buffer.as_mut_ptr())),
            &mut length,
        )
    };
    if read.is_err() {
        return Vec::new();
    }
    names(&buffer)
}

/// The names in a list that ends with two zeros.
fn names(buffer: &[u16]) -> Vec<String> {
    buffer
        .split(|&letter| letter == 0)
        .filter(|name| !name.is_empty())
        .map(String::from_utf16_lossy)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_list_of_windows_is_read_in_its_order() {
        let list: Vec<u16> = "he-IL\0en-US\0\0".encode_utf16().collect();
        assert_eq!(names(&list), ["he-IL", "en-US"]);
        assert!(names(&[0, 0]).is_empty());
    }

    #[test]
    fn windows_names_at_least_one_language() {
        assert!(!preferred().is_empty());
    }
}
