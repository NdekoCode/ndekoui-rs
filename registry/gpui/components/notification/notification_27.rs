use gpui::Role;
use ndekoui_gpui::css::css_color;
use ndekoui_gpui::drawing::Roots;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{
    ArrowRightIcon, CheckIcon, ChevronDownIcon, CircleAlertIcon, EclipseIcon, EyeIcon, MailIcon,
};
use ndekoui_gpui::motion::use_presence;
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use super::parts::collapse::row_collapse_of;
use super::parts::people::{PEOPLE, Person};
use super::parts::sender_avatar::{NotificationKind, SenderAvatar};
use super::parts::swap::Swap;
use super::parts::unread_dot::UnreadDot;

const GLYPH_STROKE: f64 = 2.25;

fn chip_look() -> Look {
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
        .whitespace_nowrap()
}

fn task_link_look() -> Look {
    Look::new()
        .mx_neg_1p5()
        .flex()
        .min_w_0()
        .items_center()
        .gap_2()
        .rounded(theme().radius_md)
        .px_1p5()
        .py_1()
        .hover(|look| look.bg(theme().foreground.opacity(0.04)))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

fn task_type_look() -> Look {
    Look::new()
        .gem_plate(theme().destructive)
        .flex()
        .size_4()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .rounded(px(5.0))
}

fn quote_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.025))
        .ring(theme().hairline, theme().border)
        .rounded(theme().radius_lg)
        .px_3()
        .py_2()
        .text_size(px(13.0))
        .line_height(rems(1.25))
}

fn card_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .relative()
        .flex()
        .w_full()
        .max_w(rems(26.0))
        .flex_col()
        .gap_3()
        .rounded(theme().radius_xl)
        .p_4()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
}

fn chevron_look() -> Look {
    Look::new().transition(Moves::MOVE, 200, Curve::OutStrong)
}

#[derive(Clone, Copy)]
struct StatusMeta {
    label: &'static str,
    color: &'static str,
    glyph: fn() -> AnyElement,
}

fn in_progress_glyph() -> AnyElement {
    EclipseIcon::new()
        .look(Look::new().size_3())
        .stroke_width(GLYPH_STROKE as f32)
        .into_any_element()
}

fn in_review_glyph() -> AnyElement {
    EyeIcon::new()
        .look(Look::new().size_3())
        .stroke_width(GLYPH_STROKE as f32)
        .into_any_element()
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Status {
    InProgress,
    InReview,
}

fn status_meta_of(status: Status) -> StatusMeta {
    match status {
        Status::InProgress => StatusMeta {
            label: "In progress",
            color: "var(--warning)",
            glyph: in_progress_glyph,
        },
        Status::InReview => StatusMeta {
            label: "In review",
            color: "var(--primary)",
            glyph: in_review_glyph,
        },
    }
}

#[derive(Clone, Copy, PartialEq)]
struct EarlierUpdate {
    id: &'static str,
    kind: NotificationKind,
    person: Person,
    text: &'static str,
    quote: Option<&'static str>,
    age: &'static str,
}

const EARLIER_UPDATES: [EarlierUpdate; 2] = [
    EarlierUpdate {
        id: "comment",
        kind: NotificationKind::Comment,
        person: PEOPLE.mei,
        text: "commented",
        quote: Some("The empty week only shows on Safari when the month starts on a Sunday"),
        age: "Yesterday",
    },
    EarlierUpdate {
        id: "assigned",
        kind: NotificationKind::Assigned,
        person: PEOPLE.sana,
        text: "assigned it to you",
        quote: None,
        age: "Mon",
    },
];

fn earlier_label_of(count: usize, is_open: bool) -> String {
    if is_open {
        return "Hide earlier updates".to_string();
    }
    if count == 1 {
        return "Show 1 earlier update".to_string();
    }
    format!("Show {count} earlier updates")
}

fn read_label_of(is_unread: bool) -> &'static str {
    if is_unread {
        return "Mark as read";
    }
    "Mark as unread"
}

fn name_tone_of(is_unread: bool) -> Look {
    if is_unread {
        return Look::new().text_color(theme().foreground);
    }
    Look::new()
}

fn chevron_turn_of(is_open: bool) -> Look {
    if is_open {
        return Look::new().rotate(180.0);
    }
    Look::new()
}

struct StatusChip {
    key: Key,
    status: Status,
}

component!(StatusChip);

impl StatusChip {
    #[track_caller]
    pub fn new(status: Status) -> Self {
        Self {
            key: Key::here(),
            status,
        }
    }
}

impl RenderOnce for StatusChip {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { status, .. } = self;

        let status = status_meta_of(status);
        let chip_style = Look::new().var("chip", css_color(status.color));
        div()
            .look(cn([chip_style, chip_look()]))
            .child((status.glyph)())
            .child(status.label)
    }
}

struct TaskChip {
    key: Key,
}

component!(TaskChip);

impl TaskChip {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for TaskChip {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        html::anchor()
            .look(task_link_look())
            .href("#")
            .child(
                div()
                    .look(task_type_look())
                    .role(Role::Image)
                    .aria_label("Bug")
                    .child(
                        CircleAlertIcon::new()
                            .look(Look::new().size_2p5())
                            .stroke_width(2.5),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .flex_shrink_0()
                            .text_xs()
                            .line_height(rems(1.0))
                            .tabular(),
                    )
                    .child("FRN-148"),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .truncate()
                            .text_size(px(13.0))
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .child("Booking calendar skips a week"),
            )
    }
}

struct EarlierRow {
    key: Key,
    update: EarlierUpdate,
}

component!(EarlierRow);

impl EarlierRow {
    #[track_caller]
    pub fn new(update: EarlierUpdate) -> Self {
        Self {
            key: Key::here(),
            update,
        }
    }
}

impl RenderOnce for EarlierRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { update, .. } = self;

        div()
            .look(Look::new().flex().items_start().gap_3())
            .child(SenderAvatar::new(update.person, update.kind))
            .child(
                div()
                    .look(Look::new().flex().min_w_0().flex_1().flex_col().gap_1p5())
                    .child(
                        html::inline()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_size(px(13.0))
                                    .line_height(rems(1.25)),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().foreground)
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(update.person.name),
                            )
                            .child(format!(" {}", update.text))
                            .child(
                                div()
                                    .look(Look::new().text_xs().line_height(rems(1.0)).tabular())
                                    .child(format!(" · {}", update.age)),
                            ),
                    )
                    .when_some(update.quote, |parent, quote| {
                        parent.child(div().look(quote_look()).child(quote))
                    }),
            )
    }
}

pub struct Notification27 {
    key: Key,
}

component!(Notification27);
ndekoui_gpui::default_new!(Notification27);

#[allow(dead_code)]
impl Notification27 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Notification27 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let is_unread = use_signal(window, cx, || true);
        let is_earlier_open = use_signal(window, cx, || false);
        let read_label = read_label_of(is_unread());
        let collapse = row_collapse_of(should_reduce_motion());
        let earlier = use_presence(window, cx, is_earlier_open(), collapse);
        let name_tone = name_tone_of(is_unread());
        let name_look = cn([
            Look::new().font_weight(FontWeight::MEDIUM).transition(
                Moves::COLORS,
                200,
                Curve::Default,
            ),
            name_tone,
        ]);
        let chevron_turn = chevron_turn_of(is_earlier_open());
        let own_chevron_look = cn([chevron_look(), chevron_turn]);
        let earlier_label = earlier_label_of(EARLIER_UPDATES.len(), is_earlier_open());
        let swap_key = is_unread().to_string();
        div()
            .look(card_look())
            .role(Role::Article)
            .aria_label("Updates on FRN-148")
            .child(
                div()
                    .look(Look::new().flex().items_center().gap_2())
                    .child(TaskChip::new())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .ml_auto()
                                    .flex()
                                    .flex_shrink_0()
                                    .items_center()
                                    .gap_2(),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0))
                                            .tabular(),
                                    )
                                    .child("4m"),
                            )
                            .child(UnreadDot::new().is_unread(is_unread())),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().items_start().gap_3())
                    .child(SenderAvatar::new(PEOPLE.leo, NotificationKind::Status))
                    .child(
                        div()
                            .look(Look::new().flex().min_w_0().flex_col().gap_1p5())
                            .child(
                                html::inline()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_size(px(13.0))
                                            .line_height(rems(1.25)),
                                    )
                                    .child(div().look(name_look).child("Léo Martin"))
                                    .child(" changed the status"),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().flex_wrap().items_center().gap_1p5())
                                    .child(StatusChip::new(Status::InProgress))
                                    .child(ArrowRightIcon::new().look(
                                        Look::new().text_color(theme().muted_foreground).size_3p5(),
                                    ))
                                    .child(div().look(Look::new().sr_only()).child("to"))
                                    .child(StatusChip::new(Status::InReview)),
                            ),
                    ),
            )
            .when(earlier.is_mounted(), |parent| {
                parent.child(
                    div()
                        .look(cn([
                            Look::new().mx_neg_1().mb_neg_3().overflow_hidden().px_1(),
                            earlier.look(),
                        ]))
                        .child(
                            div()
                                .look(Look::new().flex().flex_col().gap_3().pb_3())
                                .role(Role::List)
                                .aria_label("Earlier updates")
                                .children(
                                    EARLIER_UPDATES
                                        .into_iter()
                                        .map(|update| EarlierRow::new(update).key(update.id)),
                                ),
                        )
                        .carried(earlier),
                )
            })
            .child(
                div()
                    .look(
                        Look::new()
                            .mx_neg_1p5()
                            .flex()
                            .items_center()
                            .justify_between()
                            .gap_2(),
                    )
                    .child(
                        Button::new()
                            .look(Look::new().text_color(theme().muted_foreground))
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::Sm)
                            .aria_expanded(is_earlier_open())
                            .on_click(move |_| is_earlier_open.toggle())
                            .child(ChevronDownIcon::new().look(own_chevron_look))
                            .child(earlier_label),
                    )
                    .child(
                        Button::new()
                            .look(Look::new().text_color(theme().muted_foreground))
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::Sm)
                            .on_click({
                                let is_unread = is_unread.clone();
                                move |_| is_unread.toggle()
                            })
                            .child(Swap::new().swap_key(swap_key).content(move || {
                                Roots::new()
                                    .when(is_unread(), |parent| {
                                        parent.child(CheckIcon::new().look(Look::new().size_4()))
                                    })
                                    .when(!is_unread(), |parent| {
                                        parent.child(MailIcon::new().look(Look::new().size_4()))
                                    })
                            }))
                            .child(read_label),
                    ),
            )
    }
}
