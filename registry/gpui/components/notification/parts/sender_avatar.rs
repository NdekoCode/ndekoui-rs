use ndekoui_gpui::css::css_color;
use ndekoui_gpui::icons::{
    AtSignIcon, CircleDashedIcon, MailIcon, MessageCircleIcon, UserRoundPlusIcon,
};
use ndekoui_gpui::prelude::*;

use crate::components::ui::avatar::Avatar;

use super::people::Person;

const GLYPH_STROKE: f64 = 2.25;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NotificationKind {
    Mention,
    Comment,
    Assigned,
    Status,
    Invite,
}

#[derive(Clone, Copy)]
pub struct KindMeta {
    pub label: &'static str,
    pub color: &'static str,
    pub glyph: fn(Look) -> AnyElement,
}

fn mention_glyph(look: Look) -> AnyElement {
    AtSignIcon::new()
        .look(look)
        .stroke_width(GLYPH_STROKE as f32)
        .into_any_element()
}

fn comment_glyph(look: Look) -> AnyElement {
    MessageCircleIcon::new()
        .look(look)
        .stroke_width(GLYPH_STROKE as f32)
        .into_any_element()
}

fn assigned_glyph(look: Look) -> AnyElement {
    UserRoundPlusIcon::new()
        .look(look)
        .stroke_width(GLYPH_STROKE as f32)
        .into_any_element()
}

fn status_glyph(look: Look) -> AnyElement {
    CircleDashedIcon::new()
        .look(look)
        .stroke_width(GLYPH_STROKE as f32)
        .into_any_element()
}

fn invite_glyph(look: Look) -> AnyElement {
    MailIcon::new()
        .look(look)
        .stroke_width(GLYPH_STROKE as f32)
        .into_any_element()
}

pub fn kind_meta_of(kind: NotificationKind) -> KindMeta {
    match kind {
        NotificationKind::Mention => KindMeta {
            label: "Mention",
            color: "var(--info)",
            glyph: mention_glyph,
        },
        NotificationKind::Comment => KindMeta {
            label: "Comment",
            color: "var(--success)",
            glyph: comment_glyph,
        },
        NotificationKind::Assigned => KindMeta {
            label: "Assignment",
            color: "var(--primary)",
            glyph: assigned_glyph,
        },
        NotificationKind::Status => KindMeta {
            label: "Status change",
            color: "var(--muted-foreground)",
            glyph: status_glyph,
        },
        NotificationKind::Invite => KindMeta {
            label: "Invitation",
            color: "var(--warning)",
            glyph: invite_glyph,
        },
    }
}

pub struct SenderAvatar {
    key: Key,
    person: Person,
    kind: NotificationKind,
    surface_look: Look,
    look: Option<Look>,
}

component!(SenderAvatar);

#[allow(dead_code)]
impl SenderAvatar {
    #[track_caller]
    pub fn new(person: Person, kind: NotificationKind) -> Self {
        Self {
            key: Key::here(),
            person,
            kind,
            surface_look: Look::new().bg(theme().card),
            look: None,
        }
    }

    pub fn surface_look(mut self, surface_look: Look) -> Self {
        self.surface_look = surface_look;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = Some(look);
        self
    }
}

impl RenderOnce for SenderAvatar {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            person,
            kind,
            surface_look,
            look,
            ..
        } = self;

        let meta = kind_meta_of(kind);
        let badge_style = Look::new().var("chip", css_color(meta.color));
        let surface_looks = cn([
            Look::new()
                .absolute()
                .right_neg_1()
                .bottom_neg_1()
                .flex()
                .rounded_full()
                .p_px(),
            surface_look,
        ]);
        let caller_looks = look.unwrap_or_default();
        let looks = cn([Look::new().relative().flex().flex_shrink_0(), caller_looks]);
        div()
            .look(looks)
            .child(Avatar::new().look(Look::new().size_8()).seed(person.name))
            .child(
                div().look(surface_looks).data("aria-hidden", true).child(
                    div()
                        .look(cn([
                            badge_style,
                            Look::new()
                                .using(|look, vars| {
                                    look.chip_3d(vars.color_or("chip", vars.current()))
                                })
                                .flex()
                                .size_4()
                                .items_center()
                                .justify_center()
                                .rounded_full(),
                        ]))
                        .child((meta.glyph)(Look::new().size_2p5())),
                ),
            )
    }
}
