use ndekoui_gpui::css::css_color;
use ndekoui_gpui::drawing::{RenderRoots, Roots, roots};
use ndekoui_gpui::icons::{CheckIcon, ClockIcon, MinusIcon, MoonIcon};
use ndekoui_gpui::prelude::*;

use crate::components::ui::avatar::Avatar;

use super::people::{Person, Presence};

const BADGE_STROKE: f64 = 2.75;

struct PresenceMeta {
    label: &'static str,
    color: &'static str,
    glyph: fn() -> AnyElement,
}

fn clock_glyph() -> AnyElement {
    ClockIcon::new()
        .stroke_width(BADGE_STROKE as f32)
        .into_any_element()
}

fn check_glyph() -> AnyElement {
    CheckIcon::new()
        .stroke_width(BADGE_STROKE as f32)
        .into_any_element()
}

fn moon_glyph() -> AnyElement {
    MoonIcon::new()
        .stroke_width(BADGE_STROKE as f32)
        .into_any_element()
}

fn minus_glyph() -> AnyElement {
    MinusIcon::new()
        .stroke_width(BADGE_STROKE as f32)
        .into_any_element()
}

fn presence_meta_of(presence: Presence) -> PresenceMeta {
    match presence {
        Presence::Tracking => PresenceMeta {
            label: "Tracking time",
            color: "var(--primary)",
            glyph: clock_glyph,
        },
        Presence::Online => PresenceMeta {
            label: "Online",
            color: "var(--success)",
            glyph: check_glyph,
        },
        Presence::Away => PresenceMeta {
            label: "Away",
            color: "var(--warning)",
            glyph: moon_glyph,
        },
        Presence::Offline => PresenceMeta {
            label: "Offline",
            color: "var(--muted-foreground)",
            glyph: minus_glyph,
        },
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AvatarSize {
    Xs,
    Sm,
    #[default]
    Md,
    Lg,
}

fn avatar_size_of(size: AvatarSize) -> Look {
    match size {
        AvatarSize::Xs => Look::new().size_5(),
        AvatarSize::Sm => Look::new().size_6(),
        AvatarSize::Md => Look::new().size_8(),
        AvatarSize::Lg => Look::new().size_12(),
    }
}

fn badge_size_of(size: AvatarSize) -> Look {
    match size {
        AvatarSize::Xs => Look::new().size_2p5().svg_look(|look| look.size_1p5()),
        AvatarSize::Sm => Look::new().size_3().svg_look(|look| look.size_2()),
        AvatarSize::Md => Look::new().size_3p5().svg_look(|look| look.size_2()),
        AvatarSize::Lg => Look::new().size(rems(1.125)).svg_look(|look| look.size_3()),
    }
}

fn slot_look() -> Look {
    Look::new().relative().flex().flex_shrink_0()
}

fn badge_ring_look() -> Look {
    Look::new()
        .absolute()
        .right_neg_0p5()
        .bottom_neg_0p5()
        .flex()
        .rounded_full()
        .using(|look, vars| look.bg(vars.color_or("aside-surface", theme().popover)))
        .p_px()
}

fn badge_look() -> Look {
    Look::new()
        .using(|look, vars| look.chip_3d(vars.color_or("chip", vars.current())))
        .flex()
        .items_center()
        .justify_center()
        .rounded_full()
}

pub struct PersonAvatar {
    key: Key,
    person: Person,
    size: AvatarSize,
    presence: Option<Presence>,
    look: Option<Look>,
}

component!(PersonAvatar);

#[allow(dead_code)]
impl PersonAvatar {
    #[track_caller]
    pub fn new(person: Person) -> Self {
        Self {
            key: Key::here(),
            person,
            size: Default::default(),
            presence: None,
            look: None,
        }
    }

    pub fn size(mut self, size: AvatarSize) -> Self {
        self.size = size;
        self
    }

    pub fn presence(mut self, presence: Presence) -> Self {
        self.presence = Some(presence);
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = Some(look);
        self
    }
}

impl RenderOnce for PersonAvatar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            person,
            size,
            presence,
            look,
            ..
        } = self;

        let caller_looks = look.unwrap_or_default();
        let looks = cn([slot_look(), caller_looks]);
        div()
            .look(looks)
            .child(Avatar::new().look(avatar_size_of(size)).seed(person.name))
            .when_some(presence, |parent, shown| {
                parent.children(PresenceGlyph::new(shown, size).roots(window, cx))
            })
    }
}

struct PresenceGlyph {
    key: Key,
    presence: Presence,
    size: AvatarSize,
}

roots!(PresenceGlyph);

impl PresenceGlyph {
    #[track_caller]
    pub fn new(presence: Presence, size: AvatarSize) -> Self {
        Self {
            key: Key::here(),
            presence,
            size,
        }
    }
}

impl RenderRoots for PresenceGlyph {
    fn render_roots(self, _: &mut Window, _: &mut App) -> Roots {
        let Self { presence, size, .. } = self;

        let meta = presence_meta_of(presence);
        let badge_style = Look::new().var("chip", css_color(meta.color));
        let own_badge_look = cn([badge_look(), badge_size_of(size)]);
        Roots::new()
            .child(
                div().look(badge_ring_look()).child(
                    div()
                        .look(cn([badge_style, own_badge_look]))
                        .child((meta.glyph)()),
                ),
            )
            .child(div().look(Look::new().sr_only()).child(meta.label))
    }
}
