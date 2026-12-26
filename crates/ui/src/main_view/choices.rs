//! One of several choices, as on Settings and over the picture of Look back (`system-surfaces.md`
//! 2.2 and 2.3): one stop of the Tab key, the arrows choose, and the screen reader finds a group of
//! radio buttons with the chosen one (`system.md` 14 and 15).

use super::{
    MainView,
    reach::Reach as _,
    settings::{segment_face, segments},
    stops::{FIRST, LAST, NEXT, PREVIOUS, Stop as _, Way, has_rows},
};
use crate::{Down, FirstChoice, LastChoice, LeftChoice, RightChoice, Up, theme::Palette};
use gpui_kit::{
    Context, Div, InteractiveElement as _, ParentElement as _, Role, Stateful,
    StatefulInteractiveElement as _, Styled as _, Window, base::LayoutDirection,
};
use std::rc::Rc;

/// The name under which the arrows of a choice are bound.
pub(crate) const CHOICES: &str = "Choices";

/// What choosing the one at this place does.
pub(super) type Choose = Rc<dyn Fn(&mut MainView, usize, &mut Window, &mut Context<MainView>)>;

/// One of them.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Choice {
    pub(super) name: String,
    pub(super) chosen: bool,
    pub(super) usable: bool,
}

/// Where an arrow leads. What cannot be chosen is passed over.
fn next(choices: &[Choice], way: Way) -> Option<usize> {
    let places = choices.iter().enumerate();
    let usable: Vec<usize> = places
        .filter(|(_, choice)| choice.usable)
        .map(|(at, _)| at)
        .collect();
    let last = usable.len().checked_sub(1)?;
    let now = usable.iter().position(|at| choices[*at].chosen);
    let next = now.map_or(0, |now| way(now, last));
    (Some(next) != now).then(|| usable[next])
}

/// The control around the choices, whatever they look like. Each of them is made with [`choice`].
pub(super) fn one_of(
    control: Stateful<Div>,
    name: String,
    choices: &[Choice],
    choose: &Choose,
    palette: &Palette,
    cx: &Context<MainView>,
) -> Stateful<Div> {
    let go = |way: Way| {
        let to = next(choices, way);
        let choose = choose.clone();
        move |this: &mut MainView, window: &mut Window, cx: &mut Context<MainView>| {
            if let Some(to) = to {
                choose(this, to, window, cx);
                cx.notify();
            }
        }
    };
    // Left is the one before in English, and the one after in Hebrew.
    let rtl = LayoutDirection::global(cx).is_rtl();
    let (left, right) = if rtl {
        (go(NEXT), go(PREVIOUS))
    } else {
        (go(PREVIOUS), go(NEXT))
    };
    let (up, down, first, last) = (go(PREVIOUS), go(NEXT), go(FIRST), go(LAST));
    control
        .role(Role::RadioGroup)
        .aria_label(name)
        .aria_size_of_set(choices.len())
        .key_context(CHOICES)
        .on_action(cx.listener(move |this, _: &LeftChoice, window, cx| left(this, window, cx)))
        .on_action(cx.listener(move |this, _: &RightChoice, window, cx| right(this, window, cx)))
        .on_action(cx.listener(move |this, _: &FirstChoice, window, cx| first(this, window, cx)))
        .on_action(cx.listener(move |this, _: &LastChoice, window, cx| last(this, window, cx)))
        // Over a list of rows, Up and Down are for the rows.
        .on_action(cx.listener(move |this, _: &Up, window, cx| {
            if has_rows(this.page) {
                cx.propagate();
            } else {
                up(this, window, cx);
            }
        }))
        .on_action(cx.listener(move |this, _: &Down, window, cx| {
            if has_rows(this.page) {
                cx.propagate();
            } else {
                down(this, window, cx);
            }
        }))
        .stop_around(palette)
}

/// One choice in such a control: what it is for the screen reader, and the click that chooses it.
pub(super) fn choice(
    face: Stateful<Div>,
    at: usize,
    one: &Choice,
    choose: &Choose,
    cx: &Context<MainView>,
) -> Stateful<Div> {
    let face = face
        .role(Role::RadioButton)
        .aria_label(one.name.clone())
        .aria_toggled(one.chosen.into())
        .aria_disabled(!one.usable)
        .aria_position_in_set(at);
    if one.chosen {
        // The control keeps the keyboard, and the reader names the chosen one in it.
        return face.aria_active_descendant();
    }
    if !one.usable {
        return face;
    }
    let choose = choose.clone();
    face.cursor_pointer()
        .in_reach()
        .on_click(cx.listener(move |this, _, window, cx| {
            choose(this, at, window, cx);
            cx.notify();
        }))
}

/// The segmented control. `why_not` says why some of them cannot be chosen.
#[allow(clippy::too_many_arguments)]
pub(super) fn choices(
    id: &'static str,
    name: String,
    choices: &[Choice],
    why_not: Option<&str>,
    choose: impl Fn(&mut MainView, usize, &mut Window, &mut Context<MainView>) + 'static,
    palette: &Palette,
    cx: &Context<MainView>,
) -> Stateful<Div> {
    let choose: Choose = Rc::new(choose);
    let faces = choices.iter().enumerate().map(|(at, one)| {
        let name = one.name.clone();
        let face = segment_face((id, at), name, one.chosen, one.usable, palette);
        let face = choice(face, at, one, &choose, cx);
        match why_not.filter(|_| !one.usable) {
            Some(why) => face.aria_description(why.to_owned()),
            None => face,
        }
    });
    let control = segments(palette).id(id).relative().children(faces);
    one_of(control, name, choices, &choose, palette, cx)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn made(usable: &[bool], chosen: Option<usize>) -> Vec<Choice> {
        let choices = usable.iter().enumerate();
        choices
            .map(|(at, usable)| Choice {
                name: at.to_string(),
                chosen: chosen == Some(at),
                usable: *usable,
            })
            .collect()
    }

    #[test]
    fn the_arrows_pass_over_what_cannot_be_chosen_and_stop_at_the_ends() {
        let choices = made(&[true, false, true, false], Some(0));
        assert_eq!(next(&choices, NEXT), Some(2));
        assert_eq!(next(&choices, LAST), Some(2));
        assert_eq!(next(&choices, PREVIOUS), None);
        assert_eq!(next(&made(&[true, true], Some(1)), NEXT), None);
        assert_eq!(next(&made(&[true, true], None), NEXT), Some(0));
        assert_eq!(next(&made(&[false, false], None), NEXT), None);
    }
}
