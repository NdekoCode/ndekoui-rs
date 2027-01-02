use gpui::Role;
use ndekoui_gpui::css::css_color;
use ndekoui_gpui::icons::{
    AtSignIcon, BookmarkIcon, CheckIcon, CircleAlertIcon, CircleDashedIcon, MessageCircleIcon,
    UserIcon,
};
use ndekoui_gpui::prelude::*;

use crate::components::ui::avatar::Avatar;

use super::data::{IssueTypeId, NotificationKind, Person};

const GEM_STROKE: f64 = 2.5;

const BADGE_STROKE: f64 = 2.25;

fn badge_look() -> Look {
    Look::new()
        .flex()
        .size_4()
        .items_center()
        .justify_center()
        .rounded_full()
}

struct IssueTypeMeta {
    name: &'static str,
    color: &'static str,
    glyph: fn() -> AnyElement,
}

fn task_glyph() -> AnyElement {
    CheckIcon::new()
        .look(Look::new().size_2p5())
        .stroke_width(GEM_STROKE as f32)
        .into_any_element()
}

fn bug_glyph() -> AnyElement {
    CircleAlertIcon::new()
        .look(Look::new().size_2p5())
        .stroke_width(GEM_STROKE as f32)
        .into_any_element()
}

fn story_glyph() -> AnyElement {
    BookmarkIcon::new()
        .look(Look::new().size_2p5())
        .stroke_width(GEM_STROKE as f32)
        .into_any_element()
}

fn issue_type_meta_of(issue_type: IssueTypeId) -> IssueTypeMeta {
    match issue_type {
        IssueTypeId::Task => IssueTypeMeta {
            name: "Task",
            color: "var(--info)",
            glyph: task_glyph,
        },
        IssueTypeId::Bug => IssueTypeMeta {
            name: "Bug",
            color: "var(--destructive)",
            glyph: bug_glyph,
        },
        IssueTypeId::Story => IssueTypeMeta {
            name: "Story",
            color: "var(--success)",
            glyph: story_glyph,
        },
    }
}

pub struct IssueTypeGem {
    key: Key,
    issue_type: IssueTypeId,
}

component!(IssueTypeGem);

#[allow(dead_code)]
impl IssueTypeGem {
    #[track_caller]
    pub fn new(issue_type: IssueTypeId) -> Self {
        Self {
            key: Key::here(),
            issue_type,
        }
    }
}

impl RenderOnce for IssueTypeGem {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { issue_type, .. } = self;

        let meta = issue_type_meta_of(issue_type);
        let gem_style = Look::new().var("gem", css_color(meta.color));
        div()
            .look(cn([
                gem_style,
                Look::new()
                    .using(|look, vars| look.gem_plate(vars.color_or("gem", vars.current())))
                    .flex()
                    .size_4()
                    .flex_shrink_0()
                    .items_center()
                    .justify_center()
                    .rounded(px(5.0)),
            ]))
            .role(Role::Image)
            .aria_label(meta.name)
            .child((meta.glyph)())
    }
}

fn kind_glyph_of(kind: NotificationKind) -> AnyElement {
    match kind {
        NotificationKind::Mention => AtSignIcon::new()
            .look(Look::new().size_2p5())
            .stroke_width(BADGE_STROKE as f32)
            .into_any_element(),
        NotificationKind::Comment => MessageCircleIcon::new()
            .look(Look::new().size_2p5())
            .stroke_width(BADGE_STROKE as f32)
            .into_any_element(),
        NotificationKind::Assigned => UserIcon::new()
            .look(Look::new().size_2p5())
            .stroke_width(BADGE_STROKE as f32)
            .into_any_element(),
        NotificationKind::Status => CircleDashedIcon::new()
            .look(Look::new().size_2p5())
            .stroke_width(BADGE_STROKE as f32)
            .into_any_element(),
    }
}

fn badge_material_of(kind: NotificationKind) -> Look {
    if kind == NotificationKind::Mention {
        return Look::new().chip_3d(theme().primary);
    }
    Look::new().keycap_3d().text_color(theme().muted_foreground)
}

pub struct SenderAvatar {
    key: Key,
    person: Person,
    kind: NotificationKind,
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
        }
    }
}

impl RenderOnce for SenderAvatar {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { person, kind, .. } = self;

        let own_badge_look = cn([badge_look(), badge_material_of(kind)]);
        div()
            .look(Look::new().relative().flex().flex_shrink_0())
            .child(Avatar::new().look(Look::new().size_7()).seed(person.name))
            .child(
                div()
                    .look(
                        Look::new()
                            .bg(theme().popover)
                            .absolute()
                            .right_neg_1p5()
                            .bottom_neg_1p5()
                            .flex()
                            .rounded_full()
                            .p_0p5(),
                    )
                    .data("aria-hidden", true)
                    .child(div().look(own_badge_look).child(kind_glyph_of(kind))),
            )
    }
}
