//! The windows of Tasklumen.
//!
//! Nothing here calls Windows, so that the app, the tests and later the demo in the browser show the same
//! views.

// Lets the macros of GPUI find it under the name they expect.
extern crate gpui_kit as gpui;

pub use gpui_kit;

mod admin;
mod app_history;
mod assets;
mod assistants;
mod copy;
mod crash_reports;
mod details;
mod direction;
mod find;
#[cfg(test)]
mod foreign_names;
mod look_back;
mod main_view;
mod minute;
mod now;
mod palette;
mod performance;
mod processes;
mod replacement;
mod services;
mod settings;
mod speed;
mod spoken;
mod startup_apps;
pub mod theme;
mod tray;
mod updates;
mod users;

pub use admin::{
    Admin, AdminControl, Ask, Check, Failure, Grant, Missing, NoAdmin, Outcome, Refusal, ServiceOp,
    Target, Warning, Work, admin_in_tray, needs_question, refused,
};
pub use assets::Assets;
pub use assistants::{Assistants, AssistantsControl, NoAssistants};
pub use crash_reports::{CrashChoice, CrashReports, CrashReportsControl, NoCrashReports, Sending};
pub use main_view::{Gate, MainView, Page, Started};
pub use main_view::{Goes, QUICK_WIDTH, QuickStarted, QuickView};
pub use main_view::{Widget, WidgetSize, WidgetStarted};
pub use replacement::{Change, Hindrance, NoReplacement, Opens, Replacement, ReplacementControl};
pub use speed::{NoSpeed, SpeedControl};
pub use tray::{NoTray, Shortcut, Start, TrayControl, TrayState, in_short};
pub use updates::{Found, Install, Installer, NoUpdates, NotInstalled, Updates, UpdatesControl};

gpui_kit::actions!(
    tasklumen,
    [
        /// Ctrl+F: into the search field.
        Search,
        /// Ctrl+Tab: the next page.
        NextPage,
        /// Ctrl+Shift+Tab: the previous page.
        PreviousPage,
        /// Esc: closes the question, then clears the filter. It never closes the window.
        Cancel,
        /// The row above in a table.
        Up,
        /// The row below.
        Down,
        /// Home: the first row.
        First,
        /// End: the last row.
        Last,
        /// Page up.
        PageUp,
        /// Page down.
        PageDown,
        /// The arrow to the end side: opens an app.
        Open,
        /// The arrow to the start side: closes an app, or goes to it from one of its processes.
        Shut,
        /// Delete: the question before "End task".
        EndTask,
        /// Ctrl+C: the name and the PID.
        Copy,
        /// Enter in a question: its main button. In a menu: the entry that the keyboard is on.
        Confirm,
        /// Shift+F10: the menu of the selected row.
        ShowMenu,
        /// Alt+Left: from Look back to Now.
        Back,
        /// Ctrl+K: the command palette (`system-pages.md` 2.7).
        TogglePalette,
        /// F5: measures now, and not only when it is time.
        Measure,
        /// Space: the switch of the selected row.
        Switch,
        /// Tab: the next thing that can be pressed.
        NextStop,
        /// Shift+Tab: the one before.
        PreviousStop,
        /// The arrows, Home and End in one of several choices.
        LeftChoice,
        RightChoice,
        FirstChoice,
        LastChoice,
    ]
);

/// The keys of the window (`system.md` 14). Call it once, after the library is set up.
pub fn init(cx: &mut gpui_kit::App) {
    use gpui_kit::KeyBinding;
    use main_view::{CHOICES, COLUMNS, KEYS, MENU, PAGES, QUESTION, QUICK, TABLE};
    cx.bind_keys([
        KeyBinding::new("ctrl-f", Search, Some(KEYS)),
        KeyBinding::new("ctrl-tab", NextPage, Some(KEYS)),
        KeyBinding::new("ctrl-shift-tab", PreviousPage, Some(KEYS)),
        KeyBinding::new("escape", Cancel, Some(KEYS)),
        KeyBinding::new("alt-left", Back, Some(KEYS)),
        KeyBinding::new("ctrl-k", TogglePalette, Some(KEYS)),
        KeyBinding::new("f5", Measure, Some(KEYS)),
        KeyBinding::new("tab", NextStop, Some(KEYS)),
        KeyBinding::new("shift-tab", PreviousStop, Some(KEYS)),
        KeyBinding::new("pageup", PageUp, Some(KEYS)),
        KeyBinding::new("pagedown", PageDown, Some(KEYS)),
        KeyBinding::new("up", Up, Some(PAGES)),
        KeyBinding::new("down", Down, Some(PAGES)),
        KeyBinding::new("home", First, Some(PAGES)),
        KeyBinding::new("end", Last, Some(PAGES)),
        KeyBinding::new("left", Up, Some(COLUMNS)),
        KeyBinding::new("up", Up, Some(COLUMNS)),
        KeyBinding::new("right", Down, Some(COLUMNS)),
        KeyBinding::new("down", Down, Some(COLUMNS)),
        KeyBinding::new("home", First, Some(COLUMNS)),
        KeyBinding::new("end", Last, Some(COLUMNS)),
        KeyBinding::new("up", Up, Some(TABLE)),
        KeyBinding::new("down", Down, Some(TABLE)),
        KeyBinding::new("home", First, Some(TABLE)),
        KeyBinding::new("end", Last, Some(TABLE)),
        KeyBinding::new("pageup", PageUp, Some(TABLE)),
        KeyBinding::new("pagedown", PageDown, Some(TABLE)),
        KeyBinding::new("right", Open, Some(TABLE)),
        KeyBinding::new("left", Shut, Some(TABLE)),
        KeyBinding::new("delete", EndTask, Some(TABLE)),
        KeyBinding::new("ctrl-c", Copy, Some(TABLE)),
        KeyBinding::new("enter", Confirm, Some(QUESTION)),
        KeyBinding::new("shift-f10", ShowMenu, Some(TABLE)),
        KeyBinding::new("space", Switch, Some("Switches")),
        KeyBinding::new("left", LeftChoice, Some(CHOICES)),
        KeyBinding::new("right", RightChoice, Some(CHOICES)),
        KeyBinding::new("up", Up, Some(CHOICES)),
        KeyBinding::new("down", Down, Some(CHOICES)),
        KeyBinding::new("home", FirstChoice, Some(CHOICES)),
        KeyBinding::new("end", LastChoice, Some(CHOICES)),
        KeyBinding::new("up", Up, Some(MENU)),
        KeyBinding::new("down", Down, Some(MENU)),
        KeyBinding::new("home", First, Some(MENU)),
        KeyBinding::new("end", Last, Some(MENU)),
        KeyBinding::new("enter", Confirm, Some(MENU)),
        KeyBinding::new("space", Confirm, Some(MENU)),
        KeyBinding::new("tab", NextStop, Some(QUICK)),
        KeyBinding::new("shift-tab", PreviousStop, Some(QUICK)),
        KeyBinding::new("escape", Cancel, Some(QUICK)),
        KeyBinding::new("enter", Confirm, Some(QUICK)),
        KeyBinding::new("space", Confirm, Some(QUICK)),
    ]);
}
pub use tasklumen_i18n::{Texts, Value};
