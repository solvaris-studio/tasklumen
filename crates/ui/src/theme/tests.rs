use super::{Palette, Tokens, Voice};
use gpui_kit::{FontWeight, Hsla, Rgba};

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
    let ids: Vec<_> = tokens.palettes.iter().map(|palette| palette.id).collect();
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
    for palette in tokens.palettes.iter().chain(&tokens.contrasts) {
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
    // Without a contrast theme a window has the light or the dark one; with one, its colours.
    assert_eq!(
        Tokens::chosen(tokens.system(true), None),
        *tokens.system(true)
    );
    let chosen = Tokens::chosen(tokens.system(false), Some(colors));
    assert_eq!(chosen.contrast, Some(colors));
    assert_eq!(chosen.layer, colors.window);
}

/// On what is chosen, every ground is highlight and everything on it the text of highlight. Our own
/// themes keep their colours there.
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
    for palette in &tokens.palettes {
        assert_eq!(*palette.chosen(true), *palette);
        let readable = contrast(palette.on_accent, palette.accent_face);
        assert!(readable >= 4.5, "{}: {readable:.2}", palette.id);
    }
}

#[test]
fn the_shades_under_the_pointer_are_those_of_the_tokens() {
    let file: serde_json::Value = serde_json::from_str(super::TOKENS).unwrap();
    let rule = &file["accentRule"];
    let pair = |name: &str| {
        let light = rule[name]["light"].as_f64().unwrap() as f32;
        let dark = rule[name]["dark"].as_f64().unwrap() as f32;
        (light, dark)
    };
    assert_eq!(pair("hover"), super::HOVER);
    assert_eq!(pair("press"), super::PRESS);
    // A menu entry under the pointer can be told from the menu.
    for palette in &Tokens::get().palettes {
        assert!(palette.hover_raise != palette.raise, "{}", palette.id);
    }
}
