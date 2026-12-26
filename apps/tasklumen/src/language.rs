//! The language of the window: the display language of Windows. Tasklumen has no setting of its own
//! for it (`system.md` 16).

use tasklumen_ipc::win::language::preferred;
use tasklumen_ui::Texts;

/// The texts in the first display language of the user that Tasklumen has, else in English.
pub(crate) fn texts() -> Texts {
    #[cfg(feature = "fault-switches")]
    if let Some(tag) = crate::faults::language() {
        return Texts::for_languages(&[tag]);
    }
    Texts::for_languages(&preferred())
}
