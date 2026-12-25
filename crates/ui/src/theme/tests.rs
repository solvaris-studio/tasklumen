use super::{
    Palette, SHOWN, ThemeChoice, Tokens, Voice, choose,
    derive::{self, derive},
    roles::{ACCENT, Rgb},
    rules::broken,
};
use gpui_kit::{FontWeight, Hsla, Rgba};
use serde_json::Value;

/// WCAG 2 contrast of two opaque colours.
fn contrast(a: Hsla, b: Hsla) -> f32 {
    let luminance = |colour: Hsla| {
        let rgb = Rgba::from(colour);
        let channel = |value: f32| {
            if value <= 0.040_45 {
                value / 12.92
            } else {
                ((value + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * channel(rgb.r) + 0.7152 * channel(rgb.g) + 0.0722 * channel(rgb.b)
    };
    let (a, b) = (luminance(a), luminance(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

#[test]
fn the_tokens_of_the_program_can_be_read_and_have_every_theme_with_colours() {
    let tokens = Tokens::get();
    let ids: Vec<_> = tokens.themes.iter().map(|theme| theme.id).collect();
    assert_eq!(
        ids,
        [
            "light",
            "dark",
            "blueprint",
            "verdigris",
            "heather",
            "blackout",
            "enamel",
            "overcast"
        ]
    );
    assert!(!tokens.system(false).dark);
    assert!(tokens.system(true).dark);
    let sentence = tokens.role("sentence-40");
    assert_eq!(sentence.family, "Segoe UI Variable Display");
    assert_eq!(f32::from(sentence.size), 40.);
    assert_eq!(tokens.role("value").family, "Bahnschrift");
    // Hebrew speaks in Segoe UI, at the same sizes; numbers keep their face.
    let hebrew = &tokens.voices[&Voice::Hebrew];
    assert_eq!(hebrew["sentence-40"].family, "Segoe UI");
    assert_eq!(f32::from(hebrew["sentence-40"].size), 40.);
    assert_eq!(hebrew["body"].family, "Segoe UI");
    assert_eq!(hebrew["value"].family, "Bahnschrift");
}

/// Japanese and Chinese speak in their own faces. Microsoft YaHei UI has no weight 350, so the
/// sentence of Chinese is set in 300 (`system.md` 4.1).
#[test]
fn every_language_speaks_in_its_voice() {
    let tokens = Tokens::get();
    let japanese = &tokens.voices[&Voice::Japanese];
    assert_eq!(japanese["sentence-40"].family, "Yu Gothic UI");
    assert_eq!(japanese["sentence-40"].weight, FontWeight(350.));
    assert_eq!(japanese["body"].family, "Yu Gothic UI");
    assert_eq!(japanese["value"].family, "Bahnschrift");
    let chinese = &tokens.voices[&Voice::Chinese];
    assert_eq!(chinese["sentence-40"].family, "Microsoft YaHei UI");
    assert_eq!(chinese["sentence-40"].weight, FontWeight::LIGHT);
    assert_eq!(chinese["body"].weight, FontWeight::NORMAL);
    assert_eq!(chinese["value"].family, "Bahnschrift");
    assert_eq!(Voice::of("zh-CN"), Voice::Chinese);
    assert_eq!(Voice::of("ja-JP"), Voice::Japanese);
    assert_eq!(Voice::of("he-IL"), Voice::Hebrew);
    assert_eq!(Voice::of("de-DE"), Voice::Latin);
    // The voice of the thread chooses the roles.
    Voice::Japanese.set();
    assert_eq!(tokens.role("body").family, "Yu Gothic UI");
    Voice::Latin.set();
    assert_eq!(tokens.role("body").family, "Segoe UI Variable Text");
}

#[test]
fn every_text_can_be_read_on_its_grounds() {
    let tokens = Tokens::get();
    let ours = tokens.themes.iter().map(|theme| theme.palette());
    for palette in ours.chain(&tokens.contrasts) {
        let Palette { id, .. } = palette;
        for (ground, name) in [(palette.layer, "layer"), (palette.well, "well")] {
            let check = |ink: Hsla, least: f32, what: &str| {
                let ratio = contrast(ink, ground);
                assert!(ratio >= least, "{id}: {what} on {name} is {ratio:.2}");
            };
            check(palette.ink, 7., "ink");
            check(palette.ink_2, 4.5, "ink-2");
            check(palette.ink_3, 4.5, "ink-3");
            check(palette.control_edge, 3., "control-edge");
            // The colour of the outline in a contrast theme, of the ground in ours.
            check(palette.cap(), 3., "column");
        }
        let ratio = contrast(palette.lit_edge, palette.layer);
        assert!(ratio >= 3., "{id}: lit-edge on layer is {ratio:.2}");
    }
}

/// A contrast theme takes every colour from Windows (`system.md` 3.4), as soon as one is on.
#[test]
fn a_contrast_theme_of_windows_gives_every_colour() {
    let tokens = Tokens::get();
    let ids: Vec<_> = tokens.contrasts.iter().map(|palette| palette.id).collect();
    assert_eq!(ids, ["hc-dark", "hc-light"]);
    let night = &tokens.contrasts[0];
    let colors = night.contrast.expect("the colours of Windows");
    assert!(night.dark);
    assert!(!tokens.contrasts[1].dark);
    for ground in [
        night.mica_flat,
        night.layer,
        night.well,
        night.raise,
        night.hover,
    ] {
        assert_eq!(ground, colors.window);
    }
    for ink in [
        night.ink,
        night.ink_3,
        night.rule,
        night.lit,
        night.slot_edge,
    ] {
        assert_eq!(ink, colors.window_text);
    }
    assert_eq!(night.ink_off, colors.gray_text);
    assert_eq!(night.accent, colors.hot_light);
    // A quiet column is an outline: it has the colour of the window, and its line that of the text.
    assert_eq!(night.column, colors.window);
    assert_eq!(night.cap(), colors.window_text);
    assert_eq!(night.accent_face, colors.highlight);
    assert_eq!(night.on_accent, colors.highlight_text);
    assert_eq!(tokens.system(true).contrast, None);
}

/// Light or dark as Windows is set, until the user chooses a theme. A contrast theme of Windows comes
/// before both, and what was chosen is there again after it.
#[test]
fn a_contrast_theme_comes_before_the_theme_of_the_user() {
    let tokens = Tokens::get();
    for dark in [false, true] {
        assert_eq!(tokens.now(dark), *tokens.system(dark));
    }
    choose(&ThemeChoice::Own("heather"));
    let colors = tokens.contrasts[1].contrast;
    for dark in [false, true] {
        assert_eq!(tokens.now(dark).id, "heather");
        SHOWN.set(colors);
        assert_eq!(tokens.now(dark).contrast, colors);
        SHOWN.set(None);
    }
    choose(&ThemeChoice::Windows);
    assert_eq!(tokens.now(true).id, "dark");
}

/// Every role of every theme, with its own accent colour and with three that are hard to use, has the
/// value that the design worked out for it.
#[test]
fn every_role_has_the_value_of_the_design() {
    let design: Value = serde_json::from_str(include_str!("tests/resolved.json")).unwrap();
    let tokens = Tokens::get();
    let mut compared = 0;
    let mut same = |theme: &str, role: &str, ours: Rgb, design: &Value| {
        assert_eq!(ours.write(), *design, "{theme}: {role}");
        compared += 1;
    };
    for theme in &tokens.themes {
        let of_theme = &design["themes"][theme.id];
        for (role, colour) in theme.roles.all().filter(|(role, _)| *role != ACCENT) {
            same(theme.id, role, colour, &of_theme["roles"][role]);
        }
        let accents = of_theme["accents"].as_object().unwrap();
        assert_eq!(accents.len(), 4, "{}", theme.id);
        for (accent, values) in accents {
            let mut roles = theme.roles;
            if accent != "own" {
                roles.accent = Rgb::read(accent).unwrap();
            }
            let made = derive(&roles);
            for (role, colour) in [
                ("accent", made.accent),
                ("accent-face", made.accent_face),
                ("accent-face-hover", made.accent_face_hover),
                ("accent-face-press", made.accent_face_press),
                ("accent-border", made.accent_border),
                ("on-accent", made.on_accent),
                ("select", made.select),
                ("select-hover", made.select_hover),
                ("hover", made.hover),
                ("press", made.press),
                ("hover-raise", made.hover_raise),
                ("press-raise", made.press_raise),
                ("hover-mica", made.hover_mica),
                ("select-mica", made.select_mica),
            ] {
                if let Some(value) = values.get(role) {
                    same(theme.id, role, colour, value);
                } else {
                    // Only what an accent colour changes is given for the other three.
                    assert_ne!(accent, "own", "{}: {role}", theme.id);
                }
            }
        }
    }
    for palette in &tokens.contrasts {
        let values = &design["contrasts"][palette.id];
        for (role, colour) in [
            ("mica-flat", palette.mica_flat),
            ("layer", palette.layer),
            ("well", palette.well),
            ("raise", palette.raise),
            ("ink", palette.ink),
            ("ink-2", palette.ink_2),
            ("ink-3", palette.ink_3),
            ("ink-off", palette.ink_off),
            ("rule", palette.rule),
            ("rule-strong", palette.rule_strong),
            ("control-edge", palette.control_edge),
            ("column", palette.column),
            ("column-line", palette.cap()),
            ("column-2", palette.column_2),
            ("lit", palette.lit),
            ("lit-edge", palette.lit_edge),
            ("slot", palette.slot),
            ("slot-edge", palette.slot_edge),
            ("tile-1", palette.tile_1),
            ("tile-2", palette.tile_2),
            ("tile-3", palette.tile_3),
            ("critical", palette.critical),
            ("shadow", palette.shadow),
            ("accent", palette.accent),
            ("accent-face", palette.accent_face),
            ("accent-face-hover", palette.accent_face_hover),
            ("accent-face-press", palette.accent_face_press),
            ("accent-border", palette.accent_border),
            ("on-accent", palette.on_accent),
            ("select", palette.select),
            ("select-hover", palette.select_hover),
            ("select-text", palette.chosen(true).ink),
            ("hover", palette.hover),
            ("press", palette.press),
            ("hover-raise", palette.hover_raise),
            ("press-raise", palette.press_raise),
            ("hover-mica", palette.hover_mica),
            ("select-mica", palette.select_mica),
        ] {
            let value = Rgb::read(values[role].as_str().unwrap()).unwrap();
            assert_eq!(colour, Hsla::from(value), "{}: {role}", palette.id);
        }
    }
    assert!(compared > 400, "{compared}");
}

/// Our own themes break none of the rules by which a theme from a file is mended (`system.md` 3.5).
#[test]
fn our_themes_keep_the_rules_for_shared_ones() {
    for theme in &Tokens::get().themes {
        assert_eq!(broken(&theme.roles), [], "{}", theme.id);
    }
}

/// On what is chosen, every ground is highlight and everything on it the text of highlight. Our own
/// themes keep their colours there, but for the quietest words and the ground under the pointer.
#[test]
fn what_is_chosen_takes_highlight_and_its_text() {
    let tokens = Tokens::get();
    for palette in &tokens.contrasts {
        let colors = palette.contrast.expect("the colours of Windows");
        let chosen = palette.chosen(true);
        for ground in [chosen.layer, chosen.well, chosen.raise, chosen.column] {
            assert_eq!(ground, colors.highlight);
        }
        for ink in [
            chosen.ink,
            chosen.ink_2,
            chosen.ink_3,
            chosen.ink_off,
            chosen.accent,
            chosen.rule,
            chosen.lit,
            chosen.critical,
            chosen.cap(),
        ] {
            assert_eq!(ink, colors.highlight_text);
        }
        assert_eq!(*palette.chosen(false), *palette);
        let readable = contrast(colors.highlight_text, colors.highlight);
        assert!(readable >= 4.5, "{}: {readable:.2}", palette.id);
    }
    for palette in tokens.themes.iter().map(|theme| theme.palette()) {
        let chosen = palette.chosen(true);
        assert_eq!(chosen.ink_3, palette.ink_2);
        assert_eq!(chosen.hover, palette.select_hover);
        assert_eq!(chosen.ink, palette.ink);
        assert_eq!(chosen.column, palette.column);
        assert_eq!(*palette.chosen(false), *palette);
        let readable = contrast(palette.on_accent, palette.accent_face);
        assert!(readable >= 4.5, "{}: {readable:.2}", palette.id);
    }
}

#[test]
fn the_shades_under_the_pointer_are_those_of_the_tokens() {
    let file: Value = serde_json::from_str(super::TOKENS).unwrap();
    let rule = &file["accentRule"];
    let pair = |name: &str| {
        let of = |mode: &str| rule[name][mode].as_f64().unwrap();
        (of("light"), of("dark"))
    };
    assert_eq!(pair("hover"), derive::HOVER);
    assert_eq!(pair("press"), derive::PRESS);
    assert_eq!(pair("select"), derive::SELECT);
    assert_eq!(rule["nearLitDistance"], derive::NEAR_LIT);
    // A menu entry under the pointer can be told from the menu.
    for palette in Tokens::get().themes.iter().map(|theme| theme.palette()) {
        assert!(palette.hover_raise != palette.raise, "{}", palette.id);
    }
}
