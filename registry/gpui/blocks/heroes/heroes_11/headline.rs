use ndekoui_gpui::drawing::{RenderRoots, Roots, roots};
use ndekoui_gpui::icons::{BotIcon, Icon, RouteIcon, ShieldCheckIcon};
use ndekoui_gpui::prelude::*;

use super::data::{MarkId, TOKENS};

const STAGGER_MS: i32 = 70;

pub fn landing_look() -> Look {
    Look::new()
        .transition(Moves::OPACITY | Moves::MOVE, 700, Curve::OutStrong)
        .motion_safe(|look| look.starting(|look| look.translate_y(rems(0.75)).blur(px(8.0))))
        .starting(|look| look.opacity(0.0))
}

pub fn delay_of(index: i32) -> Look {
    Look::new().transition_delay((index * STAGGER_MS) as u64)
}

fn mark_icon_of(mark_id: MarkId) -> Icon {
    match mark_id {
        MarkId::Plan => RouteIcon,
        MarkId::Agent => BotIcon,
        MarkId::Review => ShieldCheckIcon,
    }
}

fn text_when(is_shown: bool, text: &'static str) -> &'static str {
    if is_shown {
        return text;
    }
    ""
}

struct MarkTile {
    key: Key,
    mark: MarkId,
    index: i32,
}

roots!(MarkTile);

impl MarkTile {
    #[track_caller]
    pub fn new(mark: MarkId) -> Self {
        Self {
            key: Key::here(),
            mark,
            index: 0,
        }
    }

    pub fn index(mut self, index: i32) -> Self {
        self.index = index;
        self
    }
}

impl RenderRoots for MarkTile {
    fn render_roots(self, _: &mut Window, _: &mut App) -> Roots {
        let Self { mark, index, .. } = self;

        let glyph = mark_icon_of(mark);
        let style = delay_of(index);
        let look = cn([
            Look::new()
                .keycap_3d()
                .relative()
                .using(|look, vars| look.top(-vars.em(0.04)))
                .flex()
                .using(|look, vars| look.size(vars.em(0.72)))
                .items_center()
                .justify_center()
                .using(|look, vars| look.rounded(vars.em(0.22))),
            landing_look(),
        ]);
        Roots::new()
            .child(div().look(Look::new().sr_only()).child(", "))
            .child(
                div()
                    .look(cn([style, look]))
                    .data("aria-hidden", true)
                    .child(
                        glyph
                            .draw()
                            .look(
                                Look::new()
                                    .text_color(theme().foreground.opacity(0.8))
                                    .using(|look, vars| look.size(vars.em(0.42))),
                            )
                            .into_any_element(),
                    ),
            )
    }
}

pub struct Headline {
    key: Key,
}

roots!(Headline);
ndekoui_gpui::default_new!(Headline);

#[allow(dead_code)]
impl Headline {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderRoots for Headline {
    fn render_roots(self, window: &mut Window, cx: &mut App) -> Roots {
        Roots::new().children((0..).zip(TOKENS.iter()).flat_map(|(index, token)| {
            Roots::new()
                .child(text_when(index > 0, " "))
                .when_some(token.as_mark(), |parent, token| {
                    parent.children(MarkTile::new(token.mark).index(index).roots(window, cx))
                })
                .when_some(token.as_word(), |parent, token| {
                    parent.child(
                        div()
                            .look(cn([delay_of(index), landing_look()]))
                            .child(token.text),
                    )
                })
        }))
    }
}
