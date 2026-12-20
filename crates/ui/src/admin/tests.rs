use super::*;

fn texts() -> Texts {
    Texts::english()
}

fn spooler(op: ServiceOp) -> Ask {
    Ask::Service {
        key: "Spooler".into(),
        name: "Print Spooler".into(),
        op,
    }
}

fn target(name: &str, check: Check) -> Target {
    Target {
        name: name.into(),
        check,
    }
}

fn plan(op: ServiceOp, others: &[&str]) -> Work {
    let dependents = Check::Warn(Warning::HasDependents);
    let last = if others.is_empty() {
        Check::Ok
    } else {
        dependents
    };
    let mut targets: Vec<Target> = others.iter().map(|one| target(one, Check::Ok)).collect();
    targets.push(target("Print Spooler", last));
    Work::Plan {
        ask: spooler(op),
        targets,
    }
}

#[test]
fn only_what_fits_the_state_of_the_service_can_be_pressed() {
    let free = Admin::default();
    assert_eq!(
        can(ServiceState::Stopped, false, &free),
        [true, false, false]
    );
    assert_eq!(
        can(ServiceState::Running, false, &free),
        [false, true, true]
    );
    assert_eq!(
        can(ServiceState::Paused, false, &free),
        [false, true, false]
    );
    // Windows does not start a disabled service.
    assert_eq!(can(ServiceState::Stopped, true, &free), [false; 3]);
    for moving in [ServiceState::StartPending, ServiceState::StopPending] {
        assert_eq!(can(moving, false, &free), [false; 3]);
    }
}

#[test]
fn nothing_can_be_pressed_without_a_service_or_while_it_works() {
    let without = Admin {
        missing: Some(Missing::NotThisCopy),
        ..Admin::default()
    };
    let busy = Admin {
        work: Work::Acting(spooler(ServiceOp::Stop)),
        ..Admin::default()
    };
    let approving = Admin {
        grant: Grant::Asking,
        ..Admin::default()
    };
    for admin in [without, busy, approving] {
        assert_eq!(
            can(ServiceState::Running, false, &admin),
            [false; 3],
            "{admin:?}"
        );
    }
    // What came of the last one does not keep the next one.
    let done = Admin {
        work: Work::Failed {
            ask: spooler(ServiceOp::Stop),
            why: Failure::NotApproved,
        },
        ..Admin::default()
    };
    assert_eq!(
        can(ServiceState::Running, false, &done),
        [false, true, true]
    );
}

fn app(on: bool) -> Ask {
    Ask::Startup {
        key: "MachineRun\u{1f}harbor.exe".into(),
        name: "Harbor".into(),
        source: StartupSource::MachineRun,
        entry: "Harbor".into(),
        on,
    }
}

#[test]
fn starting_one_service_needs_no_second_question() {
    let alone = [target("Print Spooler", Check::Ok)];
    assert!(!needs_question(&spooler(ServiceOp::Start), &alone));
    assert!(needs_question(&spooler(ServiceOp::Stop), &alone));
    assert!(needs_question(&spooler(ServiceOp::Restart), &alone));
    let warned = [target("Print Spooler", Check::Warn(Warning::SystemAccount))];
    assert!(needs_question(&spooler(ServiceOp::Start), &warned));
    // A switch can be turned back.
    let harbor = [target("Harbor", Check::Ok)];
    assert!(!needs_question(&app(false), &harbor));
    assert!(!needs_question(&app(true), &harbor));
}

#[test]
fn only_the_apps_of_every_user_go_to_the_service() {
    use StartupSource::*;
    for (source, service) in [
        (MachineRun, true),
        (MachineRun32, true),
        (CommonFolder, true),
        (UserRun, false),
        (UserFolder, false),
        (ScheduledTask, false),
        (Package, false),
    ] {
        assert_eq!(by_service(source), service, "{source:?}");
    }
}

#[test]
fn a_switch_has_its_own_words() {
    let texts = texts();
    let line = |work: Work, page: Kind| {
        let admin = Admin {
            work,
            ..Admin::default()
        };
        note(&admin, page, &texts)
    };
    let off = Work::Done {
        ask: app(false),
        results: vec![("Harbor".into(), Outcome::Done)],
    };
    assert_eq!(
        line(off.clone(), Kind::Startup).unwrap(),
        "Harbor no longer starts with Windows."
    );
    // Services does not show what Startup apps asked, nor the other way round.
    assert_eq!(line(off, Kind::Service), None);
    let stopping = Work::Acting(spooler(ServiceOp::Stop));
    assert_eq!(line(stopping, Kind::Startup), None);
    let on = Work::Acting(app(true));
    assert_eq!(line(on, Kind::Startup).unwrap(), "Turning on Harbor…");
    let failed = Work::Done {
        ask: app(true),
        results: vec![("Harbor".into(), Outcome::Refused(Refusal::Gone))],
    };
    assert_eq!(
        line(failed, Kind::Startup).unwrap(),
        "Harbor was not turned on. It is no longer there."
    );
    // The page says why its switches are off in their tooltips, Services below its buttons.
    let without = Admin {
        missing: Some(Missing::NotInstalled),
        ..Admin::default()
    };
    assert_eq!(note(&without, Kind::Startup, &texts), None);
    assert!(note(&without, Kind::Service, &texts).is_some());
    let explained = explain(&app(false), &texts);
    assert!(
        explained
            .text
            .starts_with("Switching an app that starts for every user needs one. "),
        "{}",
        explained.text
    );
}

#[test]
fn the_first_refusal_is_the_reason() {
    let targets = [
        target("Fax", Check::Ok),
        target("Defender", Check::Refused(Refusal::SecuritySoftware)),
        target("Other", Check::Refused(Refusal::Protected)),
    ];
    assert_eq!(
        refused(&targets),
        Some(("Defender", Refusal::SecuritySoftware))
    );
    assert_eq!(refused(&targets[..1]), None);
}

#[test]
fn the_question_names_what_stops_with_it() {
    let texts = texts();
    let alone = question(&plan(ServiceOp::Stop, &[]), &texts).unwrap();
    assert_eq!(alone.title, "Stop Print Spooler?");
    assert_eq!(
        alone.text,
        "Programs that use it may stop working until it runs again."
    );
    assert_eq!(alone.go, "Stop");

    let one = question(&plan(ServiceOp::Stop, &["Fax"]), &texts).unwrap();
    assert!(
        one.text
            .ends_with(" One service needs it and stops first: Fax."),
        "{}",
        one.text
    );
    let many = ["A", "B", "C", "D", "E", "F"];
    let restart = question(&plan(ServiceOp::Restart, &many), &texts).unwrap();
    assert_eq!(restart.title, "Restart Print Spooler?");
    assert_eq!(restart.go, "Restart");
    assert!(
        restart.text.ends_with(
            "6 services need it. They stop first and start again afterwards: A, B, C, D and 2 more."
        ),
        "{}",
        restart.text
    );
    assert_eq!(question(&Work::Idle, &texts), None);
}

#[test]
fn the_line_says_what_is_under_way() {
    let texts = texts();
    let line = |grant: Grant, work: Work| {
        let admin = Admin {
            grant,
            missing: None,
            work,
        };
        note(&admin, Kind::Service, &texts)
    };
    let stop = spooler(ServiceOp::Stop);
    assert_eq!(line(Grant::None, Work::Idle), None);
    let asking = line(Grant::None, Work::Asking(stop.clone())).unwrap();
    assert_eq!(asking, "Asking the Tasklumen service…");
    let approving = line(Grant::Asking, Work::Asking(stop.clone())).unwrap();
    assert!(
        approving.starts_with("Waiting for an administrator"),
        "{approving}"
    );
    // The question says it.
    assert_eq!(line(Grant::Active, plan(ServiceOp::Stop, &[])), None);
    let acting = line(Grant::Active, Work::Acting(stop)).unwrap();
    assert_eq!(acting, "Stopping Print Spooler…");
    let missing = Admin {
        missing: Some(Missing::NotThisCopy),
        ..Admin::default()
    };
    let without = note(&missing, Kind::Service, &texts).unwrap();
    assert!(without.contains("setup installed"), "{without}");
}

#[test]
fn the_line_says_what_came_of_it() {
    let texts = texts();
    let done = |op: ServiceOp, results: &[(&str, Outcome)]| {
        let results = results
            .iter()
            .map(|(name, outcome)| ((*name).to_owned(), *outcome))
            .collect();
        let admin = Admin {
            work: Work::Done {
                ask: spooler(op),
                results,
            },
            ..Admin::default()
        };
        note(&admin, Kind::Service, &texts).unwrap()
    };
    let started = done(ServiceOp::Start, &[("Print Spooler", Outcome::Done)]);
    assert_eq!(started, "Print Spooler was started.");
    let stopped = [
        ("Fax", Outcome::Done),
        ("Other", Outcome::AlreadyGone),
        ("Print Spooler", Outcome::Done),
    ];
    let stopped = done(ServiceOp::Stop, &stopped);
    assert_eq!(
        stopped,
        "Print Spooler and 2 services that need it were stopped."
    );
    let failed = [
        ("Fax", Outcome::Done),
        ("Print Spooler", Outcome::Win32(1051)),
    ];
    let failed = done(ServiceOp::Stop, &failed);
    assert_eq!(
        failed,
        "Print Spooler was not stopped. Windows answered with error 1051."
    );
    let slow = done(ServiceOp::Restart, &[("Fax", Outcome::TimedOut)]);
    assert!(slow.starts_with("Fax was not restarted. "), "{slow}");
}

#[test]
fn every_failure_has_its_own_words() {
    let texts = texts();
    let failures = [
        Failure::NotApproved,
        Failure::Missing(Missing::NotInstalled),
        Failure::Missing(Missing::NotThisCopy),
        Failure::NoAnswer,
        Failure::GrantEnded,
        Failure::Expired,
        Failure::Lost,
        Failure::Refused {
            name: "Defender".into(),
            why: Refusal::SecuritySoftware,
        },
    ];
    let lines: Vec<String> = failures
        .into_iter()
        .map(|why| {
            let admin = Admin {
                work: Work::Failed {
                    ask: spooler(ServiceOp::Stop),
                    why,
                },
                ..Admin::default()
            };
            note(&admin, Kind::Service, &texts).unwrap()
        })
        .collect();
    for line in &lines {
        // An id without a text would stand there itself.
        assert!(!line.starts_with("admin-"), "{line}");
        assert!(line.ends_with('.'), "{line}");
    }
    let mut unique = lines.clone();
    unique.sort();
    unique.dedup();
    assert_eq!(unique.len(), lines.len(), "{lines:?}");
    assert!(
        lines[7].starts_with("Tasklumen leaves Defender alone. "),
        "{}",
        lines[7]
    );
}

#[test]
fn every_refusal_has_a_reason() {
    let texts = texts();
    let all = [
        Refusal::Critical,
        Refusal::Protected,
        Refusal::CoreWindows,
        Refusal::SecuritySoftware,
        Refusal::SelfTarget,
        Refusal::HostsServices,
        Refusal::TooMany,
        Refusal::Gone,
        Refusal::IdentityChanged,
        Refusal::NotAllowedByAcl,
        Refusal::CheckFailed,
    ];
    let mut reasons: Vec<String> = all.into_iter().map(|one| why(one, &texts)).collect();
    for reason in &reasons {
        assert!(
            !reason.starts_with("admin-") && reason.ends_with('.'),
            "{reason}"
        );
    }
    reasons.sort();
    reasons.dedup();
    assert_eq!(reasons.len(), all.len());
}

#[test]
fn the_explanation_comes_before_the_question_of_windows() {
    let explained = explain(&spooler(ServiceOp::Stop), &texts());
    assert_eq!(explained.title, "Ask Windows for an administrator?");
    assert_eq!(explained.go, "Ask Windows");
    assert!(explained.text.contains("shield"), "{}", explained.text);
    assert!(
        explained
            .text
            .starts_with("Starting and stopping services needs one. "),
        "{}",
        explained.text
    );
}
