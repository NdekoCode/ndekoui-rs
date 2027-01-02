use gpui::Role;
use ndekoui_gpui::css::css_color;
use ndekoui_gpui::icons::{
    AtSignIcon, BookmarkIcon, CheckIcon, CircleAlertIcon, CircleCheckIcon, CircleDashedIcon,
    CircleIcon, EclipseIcon, EyeIcon, Icon, MessageCircleIcon, UserRoundPlusIcon,
};
use ndekoui_gpui::prelude::*;

use crate::components::ui::avatar::Avatar;

use super::data::{IssueType, NotificationKind, Person, StatusId};

const GEM_STROKE: f64 = 2.5;

const CHIP_STROKE: f64 = 2.25;

struct Meta {
    label: &'static str,
    color: &'static str,
    glyph: Icon,
}

struct KindMeta {
    color: &'static str,
    glyph: Icon,
}

fn issue_type_meta_of(issue_type: IssueType) -> Meta {
    match issue_type {
        IssueType::Task => Meta {
            label: "Task",
            color: "var(--info)",
            glyph: CheckIcon,
        },
        IssueType::Bug => Meta {
            label: "Bug",
            color: "var(--destructive)",
            glyph: CircleAlertIcon,
        },
        IssueType::Story => Meta {
            label: "Story",
            color: "var(--success)",
            glyph: BookmarkIcon,
        },
    }
}

fn kind_meta_of(kind: NotificationKind) -> KindMeta {
    match kind {
        NotificationKind::Mention { .. } => KindMeta {
            color: "var(--info)",
            glyph: AtSignIcon,
        },
        NotificationKind::Comment { .. } => KindMeta {
            color: "var(--success)",
            glyph: MessageCircleIcon,
        },
        NotificationKind::Assigned { .. } => KindMeta {
            color: "var(--primary)",
            glyph: UserRoundPlusIcon,
        },
        NotificationKind::Status { .. } => KindMeta {
            color: "var(--muted-foreground)",
            glyph: CircleDashedIcon,
        },
    }
}

fn status_meta_of(status: StatusId) -> Meta {
    match status {
        StatusId::Todo => Meta {
            label: "Todo",
            color: "var(--info)",
            glyph: CircleIcon,
        },
        StatusId::InProgress => Meta {
            label: "In progress",
            color: "var(--warning)",
            glyph: EclipseIcon,
        },
        StatusId::InReview => Meta {
            label: "In review",
            color: "var(--primary)",
            glyph: EyeIcon,
        },
        StatusId::Done => Meta {
            label: "Done",
            color: "var(--success)",
            glyph: CircleCheckIcon,
        },
    }
}

fn glyph_of(icon: Icon, stroke_width: f64, look: Look) -> AnyElement {
    icon.draw()
        .look(look)
        .stroke_width(stroke_width as f32)
        .into_any_element()
}

pub struct IssueTypeGem {
    key: Key,
    issue_type: IssueType,
}

component!(IssueTypeGem);

#[allow(dead_code)]
impl IssueTypeGem {
    #[track_caller]
    pub fn new(issue_type: IssueType) -> Self {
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
        let glyph = glyph_of(meta.glyph, GEM_STROKE, Look::new().size_2p5());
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
            .aria_label(meta.label)
            .child(glyph)
    }
}

pub struct PersonAvatar {
    key: Key,
    person: Person,
    look: Look,
}

component!(PersonAvatar);

#[allow(dead_code)]
impl PersonAvatar {
    #[track_caller]
    pub fn new(person: Person) -> Self {
        Self {
            key: Key::here(),
            person,
            look: Look::new(),
        }
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for PersonAvatar {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { person, look, .. } = self;

        let looks = cn([Look::new().size_7().text_size(px(10.0)), look]);
        Avatar::new().look(looks).seed(person.name)
    }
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

        let meta = kind_meta_of(kind);
        let badge_style = Look::new().var("chip", css_color(meta.color));
        let glyph = glyph_of(meta.glyph, CHIP_STROKE, Look::new().size_2p5());
        div()
            .look(Look::new().relative().flex().flex_shrink_0())
            .child(PersonAvatar::new(person))
            .child(
                div()
                    .look(
                        Look::new()
                            .bg(theme().card)
                            .absolute()
                            .right_neg_1()
                            .bottom_neg_1()
                            .flex()
                            .rounded_full()
                            .p_px(),
                    )
                    .data("aria-hidden", true)
                    .child(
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
                            .child(glyph),
                    ),
            )
    }
}

pub struct StatusChip {
    key: Key,
    status: StatusId,
}

component!(StatusChip);

#[allow(dead_code)]
impl StatusChip {
    #[track_caller]
    pub fn new(status: StatusId) -> Self {
        Self {
            key: Key::here(),
            status,
        }
    }
}

impl RenderOnce for StatusChip {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { status, .. } = self;

        let meta = status_meta_of(status);
        let chip_style = Look::new().var("chip", css_color(meta.color));
        let glyph = glyph_of(meta.glyph, CHIP_STROKE, Look::new().size_3());
        div()
            .look(cn([
                chip_style,
                Look::new()
                    .using(|look, vars| look.chip_3d(vars.color_or("chip", vars.current())))
                    .flex()
                    .h_5()
                    .items_center()
                    .gap_1()
                    .rounded(theme().radius_md)
                    .px_1p5()
                    .text_xs()
                    .line_height(rems(1.0))
                    .font_weight(FontWeight::MEDIUM)
                    .whitespace_nowrap(),
            ]))
            .child(glyph)
            .child(meta.label)
    }
}
