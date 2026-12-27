//! What the page Now shows, made from a snapshot (`system.md` 7 to 9): the sentence, the block of
//! words under it, "Also", and the five readings of the foot strip. The pictures follow.

use crate::{performance, processes};
use tasklumen_core::model::{
    Actions, GpuKind, GroupId, Page, PageRef, PerfView, ProbeSource, ProcId, Ratio, Refused,
    RowRef, Sig, SignalId, Snapshot, Why,
};
use tasklumen_core::rules::{
    ActionId, Arg, ArgName, Args, Basis, Finding, RuleId, VariantId, Verdict, VerdictState,
};
use tasklumen_i18n::{Sentence, Texts, Value};

/// What stands where a value cannot be read (`system.md` 12).
pub(crate) const MISSING: &str = "—";

/// The verdict on the screen: that of the snapshot, or "Checking" while there is none.
pub(crate) fn verdict(snapshot: Option<&Snapshot>) -> Verdict {
    snapshot
        .and_then(|snapshot| snapshot.verdict.as_deref())
        .cloned()
        .unwrap_or_else(Verdict::checking)
}

/// Whether something slows the PC down now: then the light of the logo is on (`system.md` 17).
pub(crate) fn finds(snapshot: Option<&Snapshot>) -> bool {
    let verdict = snapshot.and_then(|snapshot| snapshot.verdict.as_deref());
    verdict.is_some_and(|verdict| verdict.state == VerdictState::Finding && !verdict.ended)
}

/// The finding in a few words for the title bar (`system.md` 5.2), longest first: with the app,
/// then without it. Whoever shows them takes the first that fits, and none if none does.
pub(crate) fn short(snapshot: Option<&Snapshot>, texts: &Texts) -> Vec<String> {
    let verdict = verdict(snapshot);
    let headline = verdict.headline.as_ref().filter(|_| !verdict.ended);
    let args = headline
        .map(|finding| finding.args.clone())
        .unwrap_or_default();
    let what = texts.marked(verdict.short().name(), &args).plain();
    let app = headline.and_then(|finding| {
        let arg = finding.args.get(tasklumen_core::rules::ArgName::App)?;
        let likely = finding
            .subject
            .is_some_and(|subject| subject.level() == tasklumen_core::rules::Level::Likely);
        let id = if likely {
            "short-with-app-likely"
        } else {
            "short-with-app"
        };
        texts.text(
            id,
            &[
                ("what", tasklumen_i18n::Value::Text(what.clone())),
                ("app", tasklumen_i18n::Value::Text(texts.arg(arg))),
            ],
        )
    });
    app.into_iter().chain([what]).collect()
}

/// The sentence at the top: what the rules say, or "Checking" while they cannot say anything yet.
pub(crate) fn sentence(snapshot: Option<&Snapshot>, texts: &Texts) -> Sentence {
    let verdict = verdict(snapshot);
    texts.sentence(verdict.variant(), &verdict.args())
}

/// What the screen reader tells by itself (`system.md` 15): that it became calm, or a headline that
/// is no longer early, by its rule and its app.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Told {
    Calm,
    Finding(RuleId, Option<GroupId>),
}

/// What this verdict would tell. While it checks, is early, has ended or is not sure, nothing new.
pub(crate) fn told(verdict: &Verdict) -> Option<Told> {
    match verdict.state {
        VerdictState::Calm => Some(Told::Calm),
        VerdictState::Finding if !verdict.early && !verdict.ended => {
            let headline = verdict.headline.as_ref()?;
            Some(Told::Finding(headline.rule, app_of(&headline.args)))
        }
        _ => None,
    }
}

/// The words of it: the sentence without its marks, and then the reason.
pub(crate) fn aloud(snapshot: Option<&Snapshot>, texts: &Texts) -> String {
    let sentence = sentence(snapshot, texts).plain();
    match block(snapshot, texts).reason {
        Some(reason) => format!("{sentence} {}", reason.plain()),
        None => sentence,
    }
}

/// The block of words under the sentence (`system.md` 7.4 and 8.5).
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Block {
    /// Early or ended. It replaces the line "how sure".
    pub(crate) state: Option<String>,
    pub(crate) reason: Option<Sentence>,
    pub(crate) sure: Option<String>,
    /// A click on either of these lines shows what was measured.
    pub(crate) opens: bool,
    /// While the rules are still checking: how many seconds of how many.
    pub(crate) progress: Option<(u32, u32)>,
    pub(crate) button: Option<Button>,
    pub(crate) note: Option<String>,
    /// The quiet link under the note.
    pub(crate) second: Option<Button>,
    /// Less important findings, at most two. In `Calm` they stand in the place of the reason.
    pub(crate) also: Vec<Sentence>,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Button {
    pub(crate) label: String,
    pub(crate) action: ActionId,
    /// The app that the label names. The sentence can be about another one when the click comes.
    pub(crate) app: Option<GroupId>,
    /// Outlined if calm, early or ended; else filled.
    pub(crate) outlined: bool,
}

impl Button {
    fn new(action: ActionId, outlined: bool, headline: &Args, texts: &Texts) -> Self {
        Self {
            label: button_label(action, headline, texts),
            action,
            app: app_of(headline),
            outlined,
        }
    }
}

/// Whether this version can do it. A button that does nothing is never shown.
fn is_there(action: &ActionId) -> bool {
    !matches!(action, ActionId::AboutService)
}

/// The app that the sentence names.
pub(crate) fn app_of(headline: &Args) -> Option<GroupId> {
    match headline.get(ArgName::App) {
        Some(Arg::App { group, .. }) => Some(*group),
        _ => None,
    }
}

/// What came of the click on the main button. It stands in the place of the note, as long as the
/// sentence is about the same.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Said {
    Asked {
        app: GroupId,
        name: String,
        ids: Vec<ProcId>,
    },
    /// It has no window that could be asked.
    NotAsked(GroupId),
    CoolingTips,
}

impl Said {
    /// Puts it into the block of words. An app that has closed is not offered to be asked again.
    pub(crate) fn put_into(&self, block: &mut Block, snapshot: Option<&Snapshot>, texts: &Texts) {
        let Some(text) = self.text(snapshot, texts) else {
            return;
        };
        block.note = Some(text);
        // Once the finding has ended, the link is the button already.
        let asks =
            |button: &Button| matches!(button.action, ActionId::AskToClose | ActionId::AskToReopen);
        if let Self::Asked { app, ids, .. } = self
            && !is_open(snapshot, Some(*app), ids)
            && block.button.as_ref().is_some_and(asks)
        {
            block.button = block.second.take().map(|link| Button {
                outlined: true,
                ..link
            });
        }
    }

    pub(crate) fn text(&self, snapshot: Option<&Snapshot>, texts: &Texts) -> Option<String> {
        let verdict = verdict(snapshot);
        let app = app_of(&verdict.args());
        match self {
            Self::Asked {
                app: asked,
                name,
                ids,
            } if app == Some(*asked) => {
                let id = if is_open(snapshot, app, ids) {
                    "now-asked"
                } else {
                    "now-closed"
                };
                texts.text(id, &[("app", Value::Text(name.clone()))])
            }
            Self::NotAsked(asked) if app == Some(*asked) => texts.text("processes-ask-none", &[]),
            Self::CoolingTips if verdict.action() == Some(ActionId::CoolingHelp) => {
                let tips = [
                    "cooling-surface",
                    "cooling-vents",
                    "cooling-fan",
                    "cooling-apps",
                ];
                let tips = tips.iter().filter_map(|id| texts.text(id, &[]));
                Some(tips.collect::<Vec<_>>().join(" "))
            }
            _ => None,
        }
    }
}

/// Asks this app to close. Nothing without the app: then there is nobody to ask, and the next sentence
/// is about something else.
pub(crate) fn ask_to_close(
    app: Option<GroupId>,
    source: &dyn ProbeSource,
    actions: &dyn Actions,
    texts: &Texts,
) -> Option<Said> {
    let app = app?;
    let target = processes::target(source.latest().as_deref(), RowRef::App(app), texts)?;
    // The same limit as on Processes: not a part of Windows, and not what has no window.
    if !target.closable {
        return Some(Said::NotAsked(app));
    }
    Some(match actions.ask_to_close(&target.ids) {
        Ok(()) | Err(Refused::Ended) => Said::Asked {
            app,
            name: target.name,
            ids: target.ids,
        },
        Err(_) => Said::NotAsked(app),
    })
}

/// Whether one of these processes still runs, or the app has started itself again with others.
/// Without a reading nobody can say that they ended.
pub(crate) fn is_open(snapshot: Option<&Snapshot>, app: Option<GroupId>, ids: &[ProcId]) -> bool {
    let apps = snapshot.and_then(|now| now.apps.data.value());
    let app = apps.and_then(|apps| apps.group(app?));
    if app.is_some_and(|app| app.members.iter().any(|id| !ids.contains(id))) {
        return true;
    }
    let procs = snapshot.and_then(|now| now.procs.data.value());
    procs.is_none_or(|procs| procs.rows.iter().any(|row| ids.contains(&row.id)))
}

/// Where the name of the app and the word for the resource in a sentence lead.
pub(crate) type Links = (Option<ActionId>, Option<ActionId>);

/// An app in the list of Processes.
pub(crate) fn to_app(app: GroupId) -> ActionId {
    ActionId::OpenPage(PageRef {
        page: Page::Processes,
        sort: None,
        select: Some(RowRef::App(app)),
    })
}

/// A device on Performance.
pub(crate) fn to_device(view: PerfView) -> ActionId {
    ActionId::OpenPage(PageRef {
        page: Page::Performance(view),
        sort: None,
        select: None,
    })
}

/// The links of the sentence.
pub(crate) fn links(snapshot: Option<&Snapshot>) -> Links {
    let verdict = verdict(snapshot);
    let second = verdict.proof.as_ref().and_then(|proof| proof.second);
    let variant = verdict.headline.as_ref().map(|found| found.variant);
    let actions = [verdict.action(), second];
    leads(snapshot, &verdict.args(), variant, &actions)
}

/// The links of the less important findings, in the order of [`Block::also`].
pub(crate) fn also_links(snapshot: Option<&Snapshot>) -> Vec<Links> {
    let also = verdict(snapshot).also;
    let links = also
        .iter()
        .map(|found| leads(snapshot, &found.args, Some(found.variant), &[found.action]));
    links.collect()
}

/// The devices that the page names, that of the sentence first.
pub(crate) fn devices(snapshot: Option<&Snapshot>) -> Vec<PerfView> {
    let all = std::iter::once(links(snapshot)).chain(also_links(snapshot));
    all.filter_map(|(_, device)| match device {
        Some(ActionId::OpenPage(PageRef {
            page: Page::Performance(view),
            ..
        })) => Some(view),
        _ => None,
    })
    .collect()
}

fn leads(
    snapshot: Option<&Snapshot>,
    args: &Args,
    variant: Option<VariantId>,
    actions: &[Option<ActionId>],
) -> Links {
    let mut named = actions.iter().flatten().filter_map(|action| match action {
        ActionId::OpenPage(PageRef {
            page: Page::Performance(view),
            ..
        }) => Some(*view),
        _ => None,
    });
    let by_drive = || {
        let Some(Arg::Drive(letter)) = args.get(ArgName::Drive) else {
            return None;
        };
        let volumes = snapshot?.vols.data.value()?;
        let volume = volumes.iter().find(|volume| volume.letter == *letter)?;
        volume.disk.map(PerfView::Disk)
    };
    // If the finding does not say which one, it is the busiest of its kind.
    let by_kind = || {
        use VariantId as V;
        let [cpu, memory, disk, network, graphics] = behind(snapshot);
        match (variant?.rule()?, variant?) {
            (RuleId::R01 | RuleId::R07, _) => memory,
            (RuleId::R03, _)
            | (_, V::UpdateInstallingDisk | V::UpdateMaintenanceDisk | V::AvScanDisk) => disk,
            (RuleId::R02 | RuleId::R04 | RuleId::R05 | RuleId::R06, _) => cpu,
            (RuleId::R08, _) => graphics,
            (RuleId::R11, _) => network,
            _ => None,
        }
    };
    let view = named.next().or_else(by_drive).or_else(by_kind);
    (app_of(args).map(to_app), view.map(to_device))
}

/// The finding of the sentence, if there is something to show about it.
pub(crate) fn measured(verdict: &Verdict) -> Option<&Finding> {
    let found = verdict.headline.as_ref()?;
    let is_shown = verdict.state == VerdictState::Finding && !found.evidence.is_empty();
    is_shown.then_some(found)
}

pub(crate) fn block(snapshot: Option<&Snapshot>, texts: &Texts) -> Block {
    let verdict = verdict(snapshot);
    let text =
        |id: &str, args: &[(&str, Value)]| texts.text(id, args).unwrap_or_else(|| id.to_owned());
    let number = |n: u32| Value::Number(f64::from(n));
    let mut block = Block {
        opens: measured(&verdict).is_some(),
        ..Block::default()
    };
    let headline_args = verdict.args();
    match verdict.state {
        VerdictState::Checking => {
            if let Some(Basis::Measured { s, of: Some(of) }) = verdict.basis {
                block.progress = Some((s.min(of), of));
            }
            return block;
        }
        VerdictState::Finding if verdict.early => {
            if let Some(Basis::Measured { s, of: Some(of) }) = verdict.basis {
                let args = [("count", number(s.min(of))), ("needed", number(of))];
                block.state = Some(text("sure-early", &args));
            } else {
                block.state = Some(text("label-early", &[]));
            }
        }
        VerdictState::Finding if verdict.ended => block.state = Some(text("label-ended", &[])),
        VerdictState::Finding => {
            let confidence = verdict.headline.as_ref().map(|finding| finding.confidence);
            block.sure = texts.sure(verdict.basis, confidence);
        }
        VerdictState::NotSure(_) => block.sure = texts.sure(verdict.basis, None),
        VerdictState::Calm => {}
    }
    block.reason = texts.reason(&verdict);
    let outlined = matches!(verdict.state, VerdictState::Calm) || verdict.early || verdict.ended;
    let button = |action| Button::new(action, outlined, &headline_args, texts);
    let second = verdict.proof.as_ref().and_then(|proof| proof.second);
    let second = second.filter(is_there);
    match verdict.action().filter(is_there) {
        Some(action) => {
            block.button = Some(button(action));
            // Once the finding has ended, there is only one button.
            block.second = second.filter(|_| !verdict.ended).map(button);
            let note = verdict.note();
            block.note = note.map(|(note, args)| texts.marked(note.name(), &args).plain());
        }
        None => block.button = second.map(button),
    }
    block.also = verdict
        .also
        .iter()
        .map(|finding| texts.sentence(finding.variant, &finding.args))
        .collect();
    block
}

/// The label of a button or link. Asking an app to close names the app.
fn button_label(action: ActionId, headline: &Args, texts: &Texts) -> String {
    let app = headline.get(ArgName::App).cloned();
    let args: Args = app.into_iter().map(|app| (ArgName::App, app)).collect();
    texts.marked(action.label(), &args).plain()
}

/// The picture beside the block of words (`system.md` 8). The geometry of the stroke that joins the
/// lit words to their column follows; here the lit column stands first and the words carry the line.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Chart {
    /// Forms A, M and N: apps side by side, in one scale.
    Columns(Vec<Bar>),
    /// Form B: one reading over the last minute, newest at the end.
    Series {
        /// From 0 to 1 of the full height. `None`: no reading in that second.
        values: Vec<Option<f32>>,
        /// The line from which it counts, from 0 to 1, with its words.
        limit: Option<(f32, String)>,
        now: String,
    },
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Bar {
    pub(crate) name: String,
    pub(crate) value: String,
    /// From 0 to 1 of the tallest.
    pub(crate) height: f32,
    pub(crate) lit: bool,
    /// Free memory, or what would be good: drawn as an outline.
    pub(crate) hollow: bool,
    /// The app of the column. The bundle, free memory and the like have none.
    pub(crate) app: Option<GroupId>,
    /// What the screen reader says of it (`system.md` 15): "Northwind Browser, 4.1 GB, named in
    /// the sentence", "All others together, 5.8 GB", "Free, 0.9 GB".
    pub(crate) heard: String,
}

/// Whether the picture is drawn as outlines only: early, or ended (`system.md` 8.5).
pub(crate) fn outlined(verdict: &Verdict) -> bool {
    verdict.early || verdict.ended
}

/// At most so many apps get a column with their name (`system.md` 8.2).
pub(crate) const NAMED: usize = 4;

/// The picture, in which the first `named` apps have a column of their own.
pub(crate) fn chart(snapshot: Option<&Snapshot>, texts: &Texts, named: usize) -> Option<Chart> {
    use tasklumen_core::rules::{BarName, Picture};
    let verdict = verdict(snapshot);
    let lights = verdict.state == VerdictState::Finding;
    let proof = verdict.proof.as_ref()?;
    let text = |id: &str| texts.text(id, &[]).unwrap_or_else(|| id.to_owned());
    let heard = |id: &str, name: &str, value: &str| {
        let args = [
            ("app", Value::Text(name.to_owned())),
            ("value", Value::Text(value.to_owned())),
        ];
        texts.text(id, &args).unwrap_or_default()
    };
    let bar = |name: String, arg: &Arg, lit: bool, hollow: bool| {
        let value = texts.arg(arg);
        let heard = match (name.is_empty(), lit) {
            (true, _) => value.clone(),
            (false, true) => heard("a11y-column-lit", &name, &value),
            (false, false) => heard("a11y-column", &name, &value),
        };
        Bar {
            name,
            value,
            height: size(arg).unwrap_or(0.),
            lit,
            hollow,
            app: None,
            heard,
        }
    };
    let mut bars = match &proof.picture {
        Picture::None => return None,
        Picture::Apps {
            bars,
            others,
            no_app,
            free,
            ..
        } => {
            // The others join the bundle with their values, so that the labels add up to the total.
            let mut drawn: Vec<Bar> = bars
                .iter()
                .take(named)
                .map(|found| {
                    let name = match &found.name {
                        BarName::App(title) => texts.title(title),
                        BarName::WindowsUpdate => text("title-windows-update"),
                        BarName::WindowsSecurity => text("title-windows-security"),
                    };
                    Bar {
                        app: found.groups.first().copied(),
                        ..bar(name, &found.value, lights && found.lit, false)
                    }
                })
                .collect();
            // Apps without a column of their own, and memory of no app, are one bundle.
            let unnamed = bars.iter().skip(named).map(|found| &found.value);
            let bundle = others
                .iter()
                .chain(no_app)
                .chain(unnamed)
                .try_fold(None::<Arg>, |total, next| match total {
                    None => Some(Some(next.clone())),
                    Some(total) => sum(&total, next).map(Some),
                })
                .flatten();
            if let Some(bundle) = bundle {
                let only_no_app = others.is_none() && bars.len() <= named;
                let name = if only_no_app {
                    text("now-no-app")
                } else {
                    text("now-others")
                };
                let mut bundle = bar(name, &bundle, false, false);
                if !only_no_app {
                    bundle.heard = heard("a11y-others", "", &bundle.value);
                }
                drawn.push(bundle);
            }
            if let Some(free) = free {
                let mut free = bar(text("now-free"), free, false, true);
                free.heard = heard("a11y-free", "", &free.value);
                drawn.push(free);
            }
            drawn
        }
        Picture::Pair { now, good } => vec![
            bar(String::new(), now, lights, false),
            bar(text("now-recommended"), good, false, true),
        ],
        Picture::Full { now, total } => vec![
            bar(String::new(), now, lights, false),
            bar(text("now-in-all"), total, false, true),
        ],
        Picture::Series {
            signal,
            values,
            now,
            limit,
            ..
        } => {
            let full = match now {
                Arg::Share(_) => 1.,
                _ => {
                    values
                        .iter()
                        .flatten()
                        .copied()
                        .chain(limit.as_ref().and_then(size))
                        .fold(0., f32::max)
                        * 1.1
                }
            };
            let full = if full > 0. { full } else { 1. };
            let limit = limit.as_ref().and_then(|limit| {
                let at = size(limit)? / full;
                let value = Value::Text(texts.arg(limit));
                let words = texts.text(line_words(*signal)?, &[("limit", value)])?;
                Some((at.clamp(0., 1.), words))
            });
            return Some(Chart::Series {
                values: values
                    .iter()
                    .map(|value| value.map(|value| (value / full).clamp(0., 1.)))
                    .collect(),
                limit,
                now: texts.arg(now),
            });
        }
    };
    // One scale for all: the tallest is full height.
    let tallest = bars.iter().map(|bar| bar.height).fold(0., f32::max);
    if tallest <= 0. {
        return None;
    }
    for bar in &mut bars {
        bar.height /= tallest;
    }
    Some(Chart::Columns(bars))
}

/// What the screen reader calls the picture (`system.md` 15): "Memory by app" over its columns, which
/// say the rest, and all of a reading over time in one text.
pub(crate) fn heard_picture(snapshot: Option<&Snapshot>, texts: &Texts) -> String {
    use tasklumen_core::{model::Column, rules::Picture};
    let verdict = verdict(snapshot);
    let Some(proof) = &verdict.proof else {
        return String::new();
    };
    let args = verdict.args();
    let of = |name| Value::Text(args.get(name).map(|arg| texts.arg(arg)).unwrap_or_default());
    let text = |id: &str, args: &[(&str, Value)]| texts.text(id, args).unwrap_or_default();
    match &proof.picture {
        Picture::None => String::new(),
        Picture::Apps { by, .. } => {
            let resource = match by {
                Column::Cpu => "resource-processor",
                Column::Disk => "resource-disk",
                Column::Network => "resource-network",
                Column::Gpu => "resource-graphics",
                _ => "resource-memory",
            };
            let resource = Value::Text(text(resource, &[]));
            text("a11y-by-app", &[("resource", resource)])
        }
        Picture::Pair { .. } => text("chart-space", &[("drive", of(ArgName::Drive))]),
        Picture::Full { .. } => text("chart-graphics-memory", &[]),
        Picture::Series {
            signal,
            step_s,
            values,
            now,
            limit,
        } => {
            let title = match signal {
                SignalId::CpuInterrupts => text("chart-interrupts", &[]),
                SignalId::DiskLatency => text("chart-latency", &[]),
                SignalId::DiskActive => text("chart-disk", &[]),
                SignalId::ThermalLimit | SignalId::CpuLimit => text("chart-speed", &[]),
                SignalId::GpuLoad => text("chart-graphics", &[]),
                SignalId::NicRx | SignalId::NicTx => text("chart-network", &[]),
                SignalId::TcpResent => text("chart-network-loss", &[]),
                // The memory of one app over hours. Only the time in which it was followed is in the
                // values, so nobody can count back from now to a time of the clock.
                _ => {
                    let long = i64::from(*step_s) * values.len() as i64;
                    // Whole hours from two on, as the sentence says it.
                    let long = if long < 7200 {
                        long
                    } else {
                        long - long % 3600
                    };
                    let time = Value::Text(texts.long_length(long));
                    let args = [("app", of(ArgName::App)), ("time", time)];
                    text("chart-memory-over", &args)
                }
            };
            // The columns can be the mean of some minutes: what is now counts too, so that it is
            // never above the highest.
            let mut values = values.clone();
            values.push(size(now));
            let write = |value| like(now, value).map_or(String::new(), |arg| texts.arg(&arg));
            let limit = limit.as_ref().map(|limit| texts.arg(limit));
            performance::heard_series(texts, title, &values, Some(texts.arg(now)), limit, write)
        }
    }
}

/// A value of the same kind as another one.
fn like(arg: &Arg, value: f32) -> Option<Arg> {
    Some(match arg {
        Arg::Bytes(_) => Arg::Bytes(value as u64),
        Arg::Speed(_) => Arg::Speed(value),
        Arg::Bits(_) => Arg::Bits(value),
        Arg::Latency(_) => Arg::Latency(value),
        Arg::Share(_) => Arg::Share(Ratio::try_from(value.clamp(0., 1.)).ok()?),
        _ => return None,
    })
}

/// The size of a value, to compare it with others of the same kind.
fn size(arg: &Arg) -> Option<f32> {
    Some(match arg {
        Arg::Bytes(bytes) => *bytes as f32,
        Arg::Speed(value) | Arg::Bits(value) | Arg::Latency(value) => *value,
        Arg::Share(share) => share.get(),
        Arg::Count(count) => *count as f32,
        _ => return None,
    })
}

fn sum(a: &Arg, b: &Arg) -> Option<Arg> {
    Some(match (a, b) {
        (Arg::Bytes(a), Arg::Bytes(b)) => Arg::Bytes(a + b),
        (Arg::Speed(a), Arg::Speed(b)) => Arg::Speed(a + b),
        (Arg::Share(a), Arg::Share(b)) => Arg::Share(Ratio::try_from(a.get() + b.get()).ok()?),
        _ => return None,
    })
}

/// The words at the line of a reading over time. `None`: no rule shows this one with a line.
///
/// All signals are here, so that a new one gets its words or is known to need none.
fn line_words(signal: SignalId) -> Option<&'static str> {
    use SignalId::*;
    Some(match signal {
        CpuInterrupts => "line-interrupts",
        CpuLimit | ThermalLimit => "line-normal-speed",
        DiskActive | GpuLoad => "line-busy",
        DiskLatency => "line-slow",
        NicRx | NicTx => "line-full",
        TcpResent => "line-loss",
        CpuTotal | CpuPerLp | CpuIdlePrio | CpuSpeed | MemTotal | MemAvailable | MemCommit
        | MemCommitLimit | MemPageReads | MemPages | MemComposition | DiskRead | DiskWrite
        | DiskReadOps | DiskWriteOps | DiskQueue | DiskMedia | DiskFixed | DiskRoles | DiskTemp
        | VolMap | VolFree | VolTotal | NicLink | NicDefault | TcpSent | NetOnline | NetMetered
        | GpuDedicated | GpuDedicatedTotal | GpuTemp | GpuFan | GpuPower | ThermalReason
        | PowerMode | PowerSource | SessionSignin | SessionLastStart | UpdateRestartPending
        | ProcList | ProcCpu | ProcMaxThreadCpu | ProcWsPrivate | ProcCommit | ProcHandles
        | ProcThreads | ProcIo | ProcDisk | ProcNet | ProcGpu | ProcStarted | WinHung
        | WinFocus | SvcPids | EvUpdate | EvDefender | EvLowCommit | EvFwLimit | EvThermal => {
            return None;
        }
    })
}

/// One cell of the foot strip (`system.md` 8.4).
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Reading {
    pub(crate) name: String,
    pub(crate) value: String,
    /// "12.2 GB of 16.0 GB", "18 ms".
    pub(crate) detail: Option<String>,
    /// How full the tube is, from 0 to 1.
    pub(crate) fill: Option<f32>,
    /// What the screen reader says (`system.md` 15): "Memory, 97%, 15.5 GB of 16.0 GB".
    pub(crate) heard: String,
    /// What it says after that, if `heard` does not say it: the time of a request of the disk.
    pub(crate) told: Option<String>,
}

/// The five readings of the foot strip: processor, memory, disk, network, graphics.
pub(crate) fn readings(snapshot: Option<&Snapshot>, texts: &Texts) -> [Reading; 5] {
    let units = texts.units();
    let name = |id: &str| texts.text(id, &[]).unwrap_or_else(|| id.to_owned());
    let heard = |resource: &str, value: &str| {
        let args = [
            ("resource", Value::Text(resource.to_owned())),
            ("value", Value::Text(value.to_owned())),
        ];
        texts.text("a11y-reading", &args).unwrap_or_default()
    };
    let share = |id: &str, value: Option<Ratio>, detail: Option<String>| {
        let name = name(id);
        let words = value.map_or(MISSING.to_owned(), |value| units.share(value.get()));
        Reading {
            heard: heard(&name, &words),
            told: detail.clone(),
            name,
            value: words,
            detail,
            fill: value.map(Ratio::get),
        }
    };
    let cpu = snapshot
        .and_then(|snapshot| snapshot.cpu.data.value())
        .and_then(|cpu| cpu.total.value().copied());
    let mem = snapshot
        .and_then(|snapshot| snapshot.mem.data.value())
        .filter(|mem| mem.total > 0);
    let memory =
        mem.and_then(|mem| Ratio::try_from(1. - mem.available as f32 / mem.total as f32).ok());
    let memory_detail = mem.map(|mem| {
        let used = mem.total.saturating_sub(mem.available);
        format!("{} / {}", units.bytes(used), units.bytes(mem.total))
    });
    // The busiest disk and the busiest graphics card say whether something waits for them.
    let disks = snapshot.and_then(|snapshot| snapshot.disks.data.value());
    let disk =
        disks.and_then(|disks| busiest(disks.iter().map(|disk| disk.active.value().copied())));
    let latency = disks.and_then(|disks| {
        disks
            .iter()
            .filter_map(|disk| disk.latency.value().copied())
            .reduce(f32::max)
    });
    let gpu = snapshot
        .and_then(|snapshot| snapshot.gpus.data.value())
        .and_then(|gpus| {
            // A processor for AI is in the same list.
            let cards = gpus.iter().filter(|gpu| gpu.kind == GpuKind::Gpu);
            busiest(cards.map(|gpu| gpu.load.value().copied()))
        });
    let network = snapshot
        .and_then(|snapshot| snapshot.nics.data.value())
        .and_then(|nics| {
            let mut sum = 0.;
            for nic in nics.iter() {
                sum += nic.rx.value()? + nic.tx.value()?;
            }
            Some(sum)
        });
    let mut memory_reading = share("resource-memory", memory, memory_detail);
    if let (Some(mem), Some(_)) = (mem, memory) {
        let used = mem.total.saturating_sub(mem.available);
        let args = [
            ("resource", Value::Text(memory_reading.name.clone())),
            ("pct", Value::Text(memory_reading.value.clone())),
            ("value", Value::Text(units.bytes(used))),
            ("total", Value::Text(units.bytes(mem.total))),
        ];
        if let Some(words) = texts.text("a11y-reading-of", &args) {
            memory_reading.heard = words;
            memory_reading.told = None;
        }
    }
    let network_name = name("resource-network");
    let network_value = network.map_or(MISSING.to_owned(), |bytes| units.bits(bytes * 8.));
    [
        share("resource-processor", cpu, None),
        memory_reading,
        share("resource-disk", disk, latency.map(|ms| units.latency(ms))),
        Reading {
            heard: heard(&network_name, &network_value),
            told: None,
            name: network_name,
            value: network_value,
            detail: None,
            // How full needs the speed of the link, which comes with the page of the network.
            fill: None,
        },
        share("resource-graphics", gpu, None),
    ]
}

/// The device behind each of the five readings, in their order: of several the busiest one.
pub(crate) fn behind(snapshot: Option<&Snapshot>) -> [Option<PerfView>; 5] {
    /// On a tie the first one counts.
    fn most<T>(devices: impl Iterator<Item = (T, Option<f32>)>) -> Option<T> {
        let found = devices.reduce(|most, next| if next.1 > most.1 { next } else { most });
        found.map(|(device, _)| device)
    }
    let Some(now) = snapshot else {
        return [None; 5];
    };
    let disks = now.disks.get().into_iter().flatten();
    let disks = disks.filter(|disk| performance::lists(now, disk));
    let nics = now.nics.get().into_iter().flatten();
    let gpus = now.gpus.get().into_iter().flatten();
    let gpus = gpus.filter(|gpu| gpu.kind == GpuKind::Gpu);
    let share = |load: &Sig<Ratio>| load.value().map(|load| load.get());
    [
        Some(PerfView::Cpu),
        Some(PerfView::Memory),
        most(disks.map(|disk| (PerfView::Disk(disk.id), share(&disk.active)))),
        most(nics.map(|nic| {
            let traffic = nic.rx.value().zip(nic.tx.value()).map(|(rx, tx)| rx + tx);
            (PerfView::Nic(nic.id), traffic)
        })),
        most(gpus.map(|gpu| (PerfView::Gpu(gpu.id), share(&gpu.load)))),
    ]
}

/// `None` if there is none, or if one of them cannot be read: then nobody knows the highest.
fn busiest(values: impl Iterator<Item = Option<Ratio>>) -> Option<Ratio> {
    let mut highest: Option<Ratio> = None;
    for value in values {
        let value = value?;
        if highest.is_none_or(|highest| value > highest) {
            highest = Some(value);
        }
    }
    highest
}

/// The gate frame of `contracts.md` 5.3 shows the real list of processes, and the processor and the
/// memory as values. The sentence may still be "Checking".
pub(crate) fn has_real_data(snapshot: &Snapshot) -> bool {
    snapshot.procs.data.value().is_some()
        && snapshot
            .cpu
            .data
            .value()
            .is_some_and(|cpu| cpu.total.value().is_some())
        && snapshot.mem.data.value().is_some()
}

/// One of the three inputs of the gate frame cannot be read, so it will never come. Only waiting
/// for a second sample passes by itself.
pub(crate) fn cannot_have_real_data(snapshot: &Snapshot) -> bool {
    let fails = |why: Option<Why>| why.is_some_and(|why| why != Why::NotSampledYet);
    let cpu_total = snapshot.cpu.data.value().and_then(|cpu| cpu.total.why());
    fails(snapshot.procs.data.why())
        || fails(snapshot.mem.data.why())
        || fails(snapshot.cpu.data.why())
        || fails(cpu_total)
}

#[cfg(test)]
mod tests;
