//! Decides to which group a process belongs. The first rule that fits counts.

use super::{
    Group, Known, Member, by_age,
    paths::{below, folder_of, is_inside, name_of, same_name},
};
use crate::{
    derive::{Facts, Hosts},
    model::{GroupId, Identity, Mono, ProcClass, ProcId, ProcRow, Sig, Why},
};
use std::{
    collections::{BTreeMap, HashMap},
    sync::Arc,
};

/// These start other programs for the user or for Windows, and what they start is not a part of
/// them.
const LAUNCHERS: [&str; 24] = [
    "explorer.exe",
    "services.exe",
    "svchost.exe",
    "sihost.exe",
    "taskhostw.exe",
    "userinit.exe",
    "winlogon.exe",
    "cmd.exe",
    "powershell.exe",
    "pwsh.exe",
    "conhost.exe",
    "openconsole.exe",
    "windowsterminal.exe",
    "wsl.exe",
    "bash.exe",
    "mintty.exe",
    "alacritty.exe",
    "wezterm-gui.exe",
    "conemu.exe",
    "conemu64.exe",
    "conemuc.exe",
    "conemuc64.exe",
    "cmder.exe",
    "hyper.exe",
];

/// Stores keep the games that they install below their own folder, in one with such a name.
const LIBRARIES: [&str; 2] = [STEAM, "games"];

const STEAM: &str = "steamapps";

/// The browser inside of other apps. It lies in a folder of its own, but it works only for the app
/// that started it.
const EMBEDDED_BROWSER: &str = "msedgewebview2.exe";

const SERVICE_HOST: &str = "svchost.exe";

/// What holds a group together besides parents and children.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub(super) enum Bond {
    Package(Arc<str>),
    /// The name that Windows groups windows on the taskbar by. A program can give its windows any
    /// name, so this alone joins nobody.
    AppId(Arc<str>),
    Machines,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Decision {
    /// Something that decides it is not known yet.
    Wait,
    Join(GroupId),
    /// A group of its own. Others can join it later by the bond.
    Own(Option<Bond>),
}

/// Everything that the rules look at.
pub(super) struct Rules<'a> {
    pub(super) facts: &'a Facts,
    pub(super) known: &'a Known<'a>,
    pub(super) hosts: &'a Hosts<'a>,
    pub(super) members: &'a HashMap<ProcId, Member>,
    pub(super) groups: &'a BTreeMap<GroupId, Group>,
    pub(super) bonds: &'a HashMap<Bond, Vec<GroupId>>,
}

impl Rules<'_> {
    /// The group in which the process stays. `first` is the time when it was seen first.
    pub(super) fn settle(&self, row: &ProcRow, first: Mono) -> Decision {
        if row.class != ProcClass::Program {
            return Decision::Own(None);
        }
        let Some(identity) = self.known.identities.get(&row.id) else {
            return Decision::Wait;
        };
        if let Sig::Value(Some(package)) = &identity.package {
            return self.bond(Bond::Package(package.family.clone()));
        }
        if self.is_machine(row, identity) {
            return self.bond(Bond::Machines);
        }
        if self.hosts.services(row.id).len() > 0 {
            return Decision::Own(None);
        }
        let windows = match self.known.windows {
            Sig::Value((_, windows)) => windows,
            Sig::Unavailable(Why::NotSampledYet) => return Decision::Wait,
            Sig::Unavailable(_) => &[],
        };
        if self.can_become_host(row, first) {
            return Decision::Wait;
        }
        let own = identity.app_id.value().and_then(Option::as_ref);
        let windows = windows.iter().filter(|(id, _)| *id == row.id);
        let mut app_ids = own
            .into_iter()
            .chain(windows.filter_map(|(_, top)| top.app_id.as_ref()));
        // A browser has windows with several names, one for each page that was installed as an app.
        if let Some(app_id) = app_ids.next()
            && app_ids.all(|other| other == app_id)
        {
            return self.app(row, identity, app_id);
        }
        self.tree(row, identity)
    }

    /// As long as only names and parents are known: the group of a parent with the same name.
    pub(super) fn guess(&self, row: &ProcRow) -> Option<GroupId> {
        let parent = self.known.row(row.parent?)?;
        let fits = row.class == ProcClass::Program
            && parent.session == row.session
            && same_name(&parent.name, &row.name)
            && !is_launcher(parent);
        fits.then(|| self.members.get(&parent.id))?
            .map(|member| member.group)
    }

    fn bond(&self, bond: Bond) -> Decision {
        match self.bonds.get(&bond).and_then(|groups| groups.first()) {
            Some(group) => Decision::Join(*group),
            None => Decision::Own(Some(bond)),
        }
    }

    /// The group with this name for the taskbar in which the program has a relative.
    fn app(&self, row: &ProcRow, identity: &Identity, app_id: &Arc<str>) -> Decision {
        if self.is_before_older_one(row, app_id) {
            return Decision::Wait;
        }
        let bond = Bond::AppId(app_id.clone());
        let Some(groups) = self.bonds.get(&bond) else {
            return Decision::Own(Some(bond));
        };
        let fits = |group: &&GroupId| {
            let members = self.groups.get(group).map(|group| &group.members);
            let mut members = members.into_iter().flatten();
            members.any(|other| self.is_relative(row, identity, app_id, *other))
        };
        if let Some(group) = groups.iter().find(fits) {
            return Decision::Join(*group);
        }
        match self.tree(row, identity) {
            Decision::Own(None) => Decision::Own(Some(bond)),
            decision => decision,
        }
    }

    /// Whether an older program whose windows have the same name has no place yet. That one comes
    /// first, as if everything were known at once. Otherwise the groups would depend on the order
    /// in which Windows tells about the programs.
    fn is_before_older_one(&self, row: &ProcRow, app_id: &Arc<str>) -> bool {
        let Sig::Value((_, windows)) = self.known.windows else {
            return false;
        };
        let mut same = windows
            .iter()
            .filter(|(_, top)| top.app_id.as_ref() == Some(app_id));
        same.any(|(id, _)| {
            let waits = self.members.get(id).is_some_and(|it| !it.is_settled);
            waits && by_age(id) < by_age(&row.id)
        })
    }

    /// Whether a process and a member of a group with the same name for the taskbar are one app:
    /// Windows itself says the name of both, or their programs lie together.
    fn is_relative(
        &self,
        row: &ProcRow,
        identity: &Identity,
        app_id: &Arc<str>,
        other: ProcId,
    ) -> bool {
        let is_settled = self.members.get(&other).is_some_and(|it| it.is_settled);
        let Some(of_other) = self.known.identities.get(&other).filter(|_| is_settled) else {
            return false;
        };
        let is_said = |it: &Identity| matches!(&it.app_id, Sig::Value(Some(own)) if own == app_id);
        if is_said(identity) && is_said(of_other) {
            return true;
        }
        let (Some(path), Some(of_other)) = (&identity.path, &of_other.path) else {
            return false;
        };
        // The one that starts the app can come later than the app, as after an update.
        self.is_same_app(path, of_other)
            || self.is_same_app(of_other, path)
            || self.is_beside(path, of_other, row.parent == Some(other))
    }

    /// Whether two programs lie in different folders of one app: two versions of a program, or one
    /// that `is_child` of the other. The folder of one of them lies directly in the one of the app.
    fn is_beside(&self, path: &str, other: &str, is_child: bool) -> bool {
        let is_in_one_app = |program: &str| {
            let app = folder_of(folder_of(program));
            !has_games(app) && self.is_part_of(path, app) && self.is_part_of(other, app)
        };
        (is_child || same_name(name_of(path), name_of(other)))
            && (is_in_one_app(path) || is_in_one_app(other))
    }

    fn tree(&self, row: &ProcRow, identity: &Identity) -> Decision {
        let parent = row.parent.and_then(|parent| self.known.row(parent));
        let Some(parent) = parent else {
            return Decision::Own(None);
        };
        if parent.class != ProcClass::Program || is_launcher(parent) {
            return Decision::Own(None);
        }
        let Some(of_parent) = self.known.identities.get(&parent.id) else {
            return Decision::Wait;
        };
        let is_part = same_name(&row.name, EMBEDDED_BROWSER)
            || match (&identity.path, &of_parent.path) {
                (Some(path), Some(parent)) => self.is_same_app(path, parent),
                _ => same_name(&row.name, &parent.name),
            };
        if !is_part {
            return Decision::Own(None);
        }
        match self.members.get(&parent.id) {
            Some(member) if member.is_settled => Decision::Join(member.group),
            _ => Decision::Wait,
        }
    }

    /// Whether the program of a child is the one of its parent, or a part of it.
    fn is_same_app(&self, path: &str, parent: &str) -> bool {
        same_name(path, parent) || self.is_part_of(path, folder_of(parent))
    }

    /// Whether the program lies in this folder, and the folder belongs to one app.
    fn is_part_of(&self, path: &str, folder: &str) -> bool {
        let Some(rest) = below(path, folder) else {
            return false;
        };
        let mut folders = folder_of(rest).split(['\\', '/']);
        !self.is_shared(folder) && !folders.any(is_library)
    }

    /// Whether programs that have nothing to do with each other lie in this folder.
    fn is_shared(&self, folder: &str) -> bool {
        let is_system = |folder: &str| {
            let rest = below(folder, &self.facts.system_root);
            rest.is_some_and(|rest| same_name(rest, "System32") || same_name(rest, "SysWOW64"))
        };
        let is_same = |shared: &str| same_name(shared.trim_end_matches(['\\', '/']), folder);
        !folder.contains(['\\', '/'])
            || is_same(&self.facts.system_root)
            || is_system(folder)
            || self
                .facts
                .shared_folders
                .iter()
                .any(|shared| is_same(shared))
    }

    /// Virtual machines run in processes whose names differ, and some have no program file.
    fn is_machine(&self, row: &ProcRow, identity: &Identity) -> bool {
        let start = row.name.get(..5);
        let is_named = same_name(&row.name, "vmwp.exe")
            || start.is_some_and(|start| same_name(start, "vmmem"));
        let path = identity.path.as_deref();
        is_named && path.is_none_or(|path| is_inside(path, &self.facts.system_root))
    }

    /// Whether services may run in this process that the last list of services does not show yet.
    fn can_become_host(&self, row: &ProcRow, first: Mono) -> bool {
        let is_service_host = same_name(&row.name, SERVICE_HOST);
        match self.known.services {
            Sig::Value((read, _)) => {
                let parent = row.parent.and_then(|parent| self.known.row(parent));
                let is_started = parent.is_some_and(|it| same_name(&it.name, "services.exe"));
                (is_service_host || is_started) && read < first
            }
            Sig::Unavailable(Why::NotSampledYet) => is_service_host || row.session == 0,
            Sig::Unavailable(_) => is_service_host,
        }
    }
}

fn is_library(folder: &str) -> bool {
    LIBRARIES.iter().any(|library| same_name(library, folder))
}

/// Whether each folder in this one is a game: in `Games`, `Epic Games` and `steamapps\common`.
fn has_games(folder: &str) -> bool {
    let last_word = name_of(folder).rsplit(' ').next();
    last_word.is_some_and(is_library) || same_name(name_of(folder_of(folder)), STEAM)
}

fn is_launcher(row: &ProcRow) -> bool {
    LAUNCHERS
        .iter()
        .any(|launcher| same_name(launcher, &row.name))
}
