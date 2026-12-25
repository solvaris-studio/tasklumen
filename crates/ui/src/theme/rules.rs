//! What must be readable on what (`system.md` 3.5). Our own themes keep these rules, which a test
//! checks; a theme from a file is mended until it does.

use super::{
    derive::{Derived, derive, ratio},
    roles::{ACCENT, Rgb, Roles},
};

/// Rounding to 8 bits a channel may cost this much.
const TOLERANCE: f64 = 0.005;

/// Two colours that are too much alike: the roles that they come from, the one in front first.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Broken {
    pub(crate) front: &'static str,
    pub(crate) ground: &'static str,
    pub(crate) has: f64,
    pub(crate) needs: f64,
}

/// Every rule that these colours break.
pub(crate) fn broken(roles: &Roles) -> Vec<Broken> {
    let made = derive(roles);
    let mut found = Vec::new();
    let mut check = |front: (&'static str, Rgb), ground: (&'static str, Rgb), needs: f64| {
        let has = ratio(front.1, ground.1);
        if has < needs - TOLERANCE {
            found.push(Broken {
                front: front.0,
                ground: ground.0,
                has,
                needs,
            });
        }
    };
    let of = |name: &'static str| (name, roles.get(name));
    let Derived {
        select,
        select_hover,
        hover,
        press_raise,
        hover_raise,
        hover_mica,
        select_mica,
        ..
    } = made;
    // A ground that is made from another belongs to the role that it is made from.
    let (layer, well, raise) = (of("layer"), of("well"), of("raise"));
    let rows = [("layer", select), ("layer", select_hover)];
    let pages = [("mica-flat", hover_mica), ("mica-flat", select_mica)];
    let calm = [
        layer,
        well,
        ("layer", hover),
        of("mica-a"),
        of("mica-b"),
        pages[0],
        pages[1],
        raise,
    ];
    let menus = [("raise", hover_raise), ("raise", press_raise)];
    for ground in calm.into_iter().chain(rows).chain(menus) {
        check(of("ink"), ground, 7.);
        check(of("ink-2"), ground, 4.5);
    }
    // On a selected row and on the entry under the pointer, `ink-3` is drawn in `ink-2`.
    for ground in calm.into_iter().chain([menus[1]]) {
        check(of("ink-3"), ground, 4.5);
    }
    for ground in [layer, well].into_iter().chain(rows) {
        check(of("column"), ground, 3.);
        check(of("slot-edge"), ground, 3.);
    }
    check(of("column-2"), layer, 3.);
    check(of("column-2"), well, 3.);
    check(of("lit"), of("slot"), 3.);
    check(of("lit-edge"), layer, 3.);
    check(of("lit"), of("lit-edge"), 2.);
    check(of("control-edge"), layer, 3.);
    check(of("control-edge"), of("mica-flat"), 3.);
    check((ACCENT, made.accent), layer, 4.5);
    check((ACCENT, made.accent), rows[0], 4.5);
    check((ACCENT, made.accent_border), layer, 3.);
    check((ACCENT, made.on_accent), (ACCENT, made.accent_face), 4.5);
    check(
        (ACCENT, made.on_accent),
        (ACCENT, made.accent_face_press),
        4.5,
    );
    check(of("critical"), layer, 4.5);
    check(of("critical"), raise, 4.5);
    // The map of the memory: its lines are drawn in `ink-3`.
    let tiles = [of("tile-1"), of("tile-2"), of("tile-3")];
    for tile in tiles {
        check(of("ink"), tile, 4.5);
        check(of("ink-2"), tile, 4.5);
        check(of("ink-3"), tile, 3.);
    }
    check(of("ink-3"), layer, 3.);
    // The body of a chart is `tile-2`.
    check(of("column"), tiles[1], 2.);
    found
}

/// Replaces the colours that break a rule by those of `sound`, a theme that breaks none, and returns
/// their names in the order of a file. The colour that breaks the most rules goes first, so a ground
/// on which nothing can be read does not take every colour on it along.
pub(crate) fn mend(roles: &mut Roles, sound: &Roles) -> Vec<&'static str> {
    let mut replaced = Vec::new();
    loop {
        let broken = broken(roles);
        let blamed = |name: &str| {
            let is_to_blame = |rule: &&Broken| rule.front == name || rule.ground == name;
            broken.iter().filter(is_to_blame).count()
        };
        // Of two that break as many, the one in front.
        let in_front = |name: &str| broken.iter().any(|rule| rule.front == name);
        let worst = roles
            .all()
            .filter(|(name, colour)| *colour != sound.get(name) && blamed(name) > 0)
            .max_by_key(|(name, _)| (blamed(name), in_front(name)));
        let Some((name, _)) = worst else {
            break;
        };
        roles.set(name, sound.get(name));
        replaced.push(name);
    }
    let order: Vec<_> = roles.all().map(|(name, _)| name).collect();
    replaced.sort_by_key(|name| order.iter().position(|role| role == name));
    replaced
}
