use super::*;
use std::cell::RefCell;
use tasklumen_ipc::win::registry::Lasting;
use tasklumen_ipc::win::testing::FakeRegistry;

const OURS: &str = r#""C:\Program Files\Tasklumen\tasklumen-launcher.exe" --ifeo"#;
const OTHER: &str = r#""C:\Tools\Process Explorer\procexp64.exe" /e"#;

/// A PC in memory. Setup only says how it ended.
struct Fake {
    installed: bool,
    machine: FakeRegistry,
    obstacle: Option<Obstacle>,
    launcher_runs: bool,
    setup_says: Option<u32>,
    /// The words of each start of setup.
    started: RefCell<Vec<Vec<String>>>,
}

impl Fake {
    fn new() -> Self {
        Self {
            installed: true,
            machine: FakeRegistry::new(),
            obstacle: None,
            launcher_runs: true,
            setup_says: Some(exit::OK),
            started: RefCell::default(),
        }
    }

    fn with_value(self, value: &str) -> Self {
        let key = registry::TASK_MANAGER_OPTIONS;
        self.machine.create_key(key, Lasting::Always).unwrap();
        let value = Value::from_text(value);
        self.machine.write(key, registry::DEBUGGER, &value).unwrap();
        self
    }

    fn with_state(self, state: u32) -> Self {
        let key = registry::REPLACEMENT;
        self.machine.create_key(key, Lasting::Always).unwrap();
        let state = Value::from_number(state);
        self.machine.write(key, registry::STATE, &state).unwrap();
        self
    }

    fn started(&self) -> Vec<Vec<String>> {
        self.started.borrow().clone()
    }
}

impl Pc for Fake {
    type Machine = FakeRegistry;

    fn is_installed_copy(&self) -> bool {
        self.installed
    }

    fn machine(&self) -> &FakeRegistry {
        &self.machine
    }

    fn obstacle(&self, agreed: Option<&Value>) -> Result<Option<Obstacle>> {
        if self.obstacle.is_some() {
            return Ok(self.obstacle.clone());
        }
        // As the real one: the value of another tool counts, unless it is the one agreed to.
        Ok(match ifeo::Replacement::of(&self.machine)? {
            ifeo::Replacement::Other(value) if agreed != Some(&value) => {
                Some(Obstacle::OtherTool(value))
            }
            _ => None,
        })
    }

    fn launcher_runs(&self) -> bool {
        self.launcher_runs
    }

    fn setup(&self, words: &[&str]) -> Option<u32> {
        let words = words.iter().map(|word| (*word).to_owned()).collect();
        self.started.borrow_mut().push(words);
        self.setup_says
    }
}

fn words(words: &[&str]) -> Vec<Vec<String>> {
    vec![words.iter().map(|word| (*word).to_owned()).collect()]
}

#[test]
fn what_windows_opens_is_read_from_the_registry() {
    let read_of = |pc: Fake| {
        let read = read(&pc);
        (read.offered, read.opens, read.other)
    };
    assert_eq!(read_of(Fake::new()), (true, Opens::TaskManager, None));
    assert_eq!(
        read_of(Fake::new().with_value(OURS)),
        (true, Opens::Tasklumen, None)
    );
    let other = Some(Value::from_text(OTHER));
    let tool = Opens::Other("procexp64.exe".into());
    assert_eq!(read_of(Fake::new().with_value(OTHER)), (true, tool, other));
    // Setup had turned it on, and something else has removed it.
    let removed = Fake::new().with_state(STATE_ON);
    assert_eq!(read_of(removed), (true, Opens::Removed, None));
    let off = Fake::new().with_state(0);
    assert_eq!(read_of(off), (true, Opens::TaskManager, None));

    let portable = Fake {
        installed: false,
        ..Fake::new()
    };
    assert_eq!(read_of(portable), (false, Opens::TaskManager, None));
}

#[test]
fn setup_is_started_only_when_it_can_work() {
    let pc = Fake {
        obstacle: Some(Obstacle::SafeMode),
        ..Fake::new()
    };
    let safe_mode = Some(Change::Hindered(Hindrance::SafeMode));
    assert_eq!(turn(&pc, true, None), safe_mode);
    let pc = Fake {
        launcher_runs: false,
        ..Fake::new()
    };
    let blocked = Some(Change::Hindered(Hindrance::Blocked));
    assert_eq!(turn(&pc, true, None), blocked);
    assert_eq!(pc.started(), Vec::<Vec<String>>::new());

    let pc = Fake::new();
    assert_eq!(turn(&pc, true, None), None);
    assert_eq!(pc.started(), words(&["replace", "--on"]));

    // Setup has said why in its window, or nobody approved in Windows.
    for says in [Some(exit::FAILED_AND_UNDONE), None] {
        let pc = Fake {
            setup_says: says,
            ..Fake::new()
        };
        assert_eq!(turn(&pc, true, None), Some(Change::Unchanged));
    }
}

#[test]
fn another_tool_is_given_up_only_as_the_user_saw_it() {
    let seen = Value::from_text(OTHER);
    let pc = Fake::new().with_value(OTHER);
    assert_eq!(turn(&pc, true, Some(&seen)), None);
    let agreed = ifeo::fingerprint(&seen).unwrap();
    let agreed: String = agreed.iter().map(|byte| format!("{byte:02x}")).collect();
    assert_eq!(agreed.len(), 64);
    let expected = words(&["replace", "--on", "--instead-of", &agreed]);
    assert_eq!(pc.started(), expected);

    // Nobody has seen it, or it has changed since: Settings names the one that is there now.
    let pc = Fake::new().with_value(OTHER);
    assert_eq!(turn(&pc, true, None), Some(Change::Unchanged));
    let pc = Fake::new().with_value(r"C:\Tools\another.exe");
    assert_eq!(turn(&pc, true, Some(&seen)), Some(Change::Unchanged));
    assert_eq!(pc.started(), Vec::<Vec<String>>::new());
}

#[test]
fn turning_it_off_needs_nothing_but_setup() {
    let pc = Fake {
        obstacle: Some(Obstacle::AppLocker),
        launcher_runs: false,
        ..Fake::new().with_value(OURS)
    };
    assert_eq!(turn(&pc, false, None), None);
    assert_eq!(pc.started(), words(&["replace", "--off"]));
}

#[test]
fn each_obstacle_has_its_own_hindrance() {
    let obstacles = [
        (Obstacle::SafeMode, Hindrance::SafeMode),
        (Obstacle::UnusualPath, Hindrance::UnusualPath),
        (Obstacle::PathFilter, Hindrance::PathFilter),
        (Obstacle::Policy, Hindrance::Policy),
        (Obstacle::AppLocker, Hindrance::AppLocker),
    ];
    for (obstacle, expected) in obstacles {
        assert_eq!(hindrance(&obstacle), expected);
    }
}

#[test]
fn the_name_of_another_tool_is_short_and_visible() {
    let name = |text: &str| tool(&Value::from_text(text));
    assert_eq!(name(OTHER), "procexp64.exe");
    assert_eq!(name(r"C:\Program Files\Tool\TOOL.EXE -x"), "TOOL.EXE");
    assert_eq!(name("tool"), "tool");
    // A mark that turns the letters after it around would make it look like another name.
    assert_eq!(name("evil\u{202e}txt.exe"), "eviltxt.exe");
    assert_eq!(name("  "), "?");
    assert_eq!(tool(&Value::from_number(5)), "?");
    assert_eq!(name(&"a".repeat(200)).len(), MOST_LETTERS);
}
