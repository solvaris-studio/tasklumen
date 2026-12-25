//! The icons of the library, and the few that the views add to them.

use gpui_kit::{AssetSource, Result, SharedString};
use std::borrow::Cow;

gpui_kit::assets::icon_assets!(Extra, [Leaf]);

#[cfg(not(target_family = "wasm"))]
use gpui_kit::assets::Assets as Library;

// In a browser the library asks the server for each icon when it is drawn. The demo has them inside
// instead: these are the icons that the library puts into a program for Windows.
#[cfg(any(target_family = "wasm", test))]
gpui_kit::assets::icon_assets!(
    Inside,
    [
        ALargeSmall,
        ArrowDown,
        ArrowLeft,
        ArrowRight,
        ArrowUp,
        Asterisk,
        Ban,
        Battery,
        BatteryCharging,
        BatteryFull,
        BatteryLow,
        BatteryMedium,
        BatteryWarning,
        Bell,
        BookOpen,
        Bot,
        Building2,
        Calendar,
        CaseSensitive,
        ChartPie,
        Check,
        ChevronDown,
        ChevronLeft,
        ChevronRight,
        ChevronsUpDown,
        ChevronUp,
        CircleAlert,
        CircleCheck,
        CircleUser,
        CircleX,
        Close,
        Copy,
        Cpu,
        Dash,
        Delete,
        Ellipsis,
        EllipsisVertical,
        ExternalLink,
        Eye,
        EyeOff,
        File,
        FileText,
        Folder,
        FolderClosed,
        FolderOpen,
        Frame,
        GalleryVerticalEnd,
        Github,
        Globe,
        HardDrive,
        Heart,
        HeartOff,
        Inbox,
        Info,
        Inspector,
        LayoutDashboard,
        Loader,
        LoaderCircle,
        Map,
        Maximize,
        MemoryStick,
        Menu,
        Mic,
        Minimize,
        Minus,
        Moon,
        Network,
        Palette,
        PanelBottom,
        PanelBottomOpen,
        PanelLeft,
        PanelLeftClose,
        PanelLeftOpen,
        PanelRight,
        PanelRightClose,
        PanelRightOpen,
        Pause,
        Play,
        Plus,
        Redo,
        Redo2,
        RefreshCw,
        Replace,
        ResizeCorner,
        RotateCw,
        Search,
        Settings,
        Settings2,
        SortAscending,
        SortDescending,
        Square,
        SquareTerminal,
        Star,
        StarFill,
        StarOff,
        Sun,
        ThumbsDown,
        ThumbsUp,
        TriangleAlert,
        Undo,
        Undo2,
        User,
        WholeWord,
        WindowClose,
        WindowMaximize,
        WindowMinimize,
        WindowRestore,
    ]
);
#[cfg(target_family = "wasm")]
use Inside as Library;

/// The icons of the list of pages: our own, on a grid of 16 px with lines of 1 px (`system.md` 5.3).
/// The name is that of the word beside it.
const OWN: [(&str, &[u8]); 9] = [
    ("icons/nav-now.svg", include_bytes!("../icons/nav-now.svg")),
    (
        "icons/nav-processes.svg",
        include_bytes!("../icons/nav-processes.svg"),
    ),
    (
        "icons/nav-performance.svg",
        include_bytes!("../icons/nav-performance.svg"),
    ),
    (
        "icons/nav-history.svg",
        include_bytes!("../icons/nav-history.svg"),
    ),
    (
        "icons/nav-startup.svg",
        include_bytes!("../icons/nav-startup.svg"),
    ),
    (
        "icons/nav-users.svg",
        include_bytes!("../icons/nav-users.svg"),
    ),
    (
        "icons/nav-details.svg",
        include_bytes!("../icons/nav-details.svg"),
    ),
    (
        "icons/nav-services.svg",
        include_bytes!("../icons/nav-services.svg"),
    ),
    (
        "icons/nav-settings.svg",
        include_bytes!("../icons/nav-settings.svg"),
    ),
];

/// What the window loads its icons from.
#[derive(Clone, Copy, Debug, Default)]
pub struct Assets;

impl AssetSource for Assets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        if let Some((_, icon)) = OWN.iter().find(|(own, _)| *own == path) {
            return Ok(Some(Cow::Borrowed(*icon)));
        }
        match Extra.load(path)? {
            Some(icon) => Ok(Some(icon)),
            None => Library.load(path),
        }
    }

    fn list(&self, path: &str) -> Result<Vec<SharedString>> {
        let mut all = Extra.list(path)?;
        let own = OWN.iter().map(|(own, _)| *own);
        all.extend(own.filter(|own| own.starts_with(path)).map(Into::into));
        all.extend(Library.list(path)?);
        Ok(all)
    }
}

/// The leaf of efficiency mode, as Windows shows it.
pub(crate) fn leaf() -> gpui_kit::component::Icon {
    gpui_kit::component::Icon::empty().path(gpui_kit::assets::IconName::Leaf.path())
}

#[cfg(test)]
mod tests {
    use super::{Assets, Inside, Library};
    use gpui_kit::AssetSource as _;

    #[test]
    fn the_added_icon_and_those_of_the_library_are_found() {
        for path in ["icons/leaf.svg", "icons/copy.svg", "icons/folder-open.svg"] {
            assert!(Assets.load(path).unwrap().is_some(), "{path}");
        }
        let listed = Assets.list("icons/nav-").unwrap();
        assert_eq!(listed.len(), super::OWN.len());
        for path in listed {
            assert!(Assets.load(&path).unwrap().is_some(), "{path}");
        }
    }

    #[test]
    fn the_demo_for_browsers_has_every_icon_of_the_library() {
        let all = Library.list("icons/").unwrap();
        assert_eq!(Inside.list("icons/").unwrap().len(), all.len());
        for path in all {
            assert_eq!(
                Inside.load(&path).unwrap(),
                Library.load(&path).unwrap(),
                "{path}"
            );
        }
    }
}
