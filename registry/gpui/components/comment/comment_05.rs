use gpui::{FocusHandle, Role};
use ndekoui_gpui::control;
use ndekoui_gpui::icons::{CheckIcon, ChevronDownIcon};
use ndekoui_gpui::prelude::*;

use crate::components::ui::animated_size::{AnimatedSize, AnimatedSizeAs, SizeAxis};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use super::parts::comment_model::{CommentItem, comment_of, comment_word_of};
use super::parts::comment_parts::CommentBlock;
use super::parts::motion_parts::Swap;
use super::parts::people::{CURRENT_USER_ID, actor_name_of};

fn section_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.025))
        .w_full()
        .max_w(rems(28.0))
        .rounded(theme().radius_xl)
        .p_3()
        .transition(Moves::COLORS, 200, Curve::Default)
}

fn resolved_glyph_look() -> Look {
    Look::new()
        .bg(theme().success.opacity(0.15))
        .text_color(theme().success_foreground)
        .flex()
        .size_5()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .rounded_full()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ThreadState {
    Open,
    Resolved,
    Peeking,
}

fn thread() -> Vec<CommentItem> {
    vec![
        comment_of(
            "t1",
            "tomas",
            "2026-11-05T09:10:00",
            "Do we round amounts before or after the totals row? Rounding each line first can leave the total one cent off.",
        ),
        comment_of(
            "t2",
            "leo",
            "2026-11-05T09:26:00",
            "After. The totals use the raw values, and each line is rounded only when it is written.",
        ),
        comment_of(
            "t3",
            "sana",
            "2026-11-05T09:40:00",
            "That matches what finance does in the ledger. Good to resolve.",
        ),
    ]
}

fn section_look_of(is_folded: bool) -> Look {
    if is_folded {
        return cn([
            section_look(),
            Look::new().bg(theme().success.opacity(0.06)),
        ]);
    }
    section_look()
}

fn footer_key_of(state: ThreadState) -> String {
    if state == ThreadState::Open {
        return "resolve".to_string();
    }
    "reopen".to_string()
}

fn resolved_by() -> String {
    let name = actor_name_of(CURRENT_USER_ID);
    format!("Resolved by {name}")
}

fn focus_after_change(event: FocusHandle, has_acted: bool) {
    if !has_acted {
        return;
    }
    spawn(async move {
        control::focus(&event);
    });
}

struct ResolvedGlyph {
    key: Key,
    look: Look,
}

component!(ResolvedGlyph);

impl ResolvedGlyph {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            look: Look::new(),
        }
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for ResolvedGlyph {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { look, .. } = self;

        let looks = cn([resolved_glyph_look(), look]);
        div().look(looks).child(
            CheckIcon::new()
                .look(Look::new().size_3())
                .stroke_width(2.75),
        )
    }
}

struct ResolvedSummary {
    key: Key,
    on_show: EventHandler<()>,
    on_button_mounted: EventHandler<FocusHandle>,
}

component!(ResolvedSummary);

impl ResolvedSummary {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            on_show: Callback::new(|_| {}),
            on_button_mounted: Callback::new(|_| {}),
        }
    }

    pub fn on_show(mut self, on_show: impl Fn(()) + 'static) -> Self {
        self.on_show = Callback::new(on_show);
        self
    }

    pub fn on_button_mounted(mut self, on_button_mounted: impl Fn(FocusHandle) + 'static) -> Self {
        self.on_button_mounted = Callback::new(on_button_mounted);
        self
    }
}

impl RenderOnce for ResolvedSummary {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            on_show,
            on_button_mounted,
            ..
        } = self;

        let comments = thread();
        let count = comments.len();
        let word = comment_word_of(count);
        let first_body = comments[0].body.clone();
        div()
            .look(Look::new().flex().items_center().gap_3())
            .child(ResolvedGlyph::new())
            .child(
                div()
                    .look(Look::new().min_w_0().flex_1())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(resolved_by()),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .truncate()
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(format!("{count} {word} · {first_body}")),
                    ),
            )
            .child(
                Button::new()
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::Sm)
                    .on_click(move |_| on_show.call(()))
                    .on_mounted(move |event| on_button_mounted.call(event))
                    .child("Show thread"),
            )
    }
}

struct ThreadBody {
    key: Key,
}

component!(ThreadBody);

impl ThreadBody {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for ThreadBody {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let comments = thread();
        div()
            .look(Look::new().flex().flex_col().gap_3())
            .role(Role::List)
            .children(comments.into_iter().map(|comment| {
                div()
                    .id(comment.id.clone())
                    .child(CommentBlock::new(comment))
            }))
    }
}

pub struct Comment05 {
    key: Key,
}

component!(Comment05);
ndekoui_gpui::default_new!(Comment05);

#[allow(dead_code)]
impl Comment05 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Comment05 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = use_signal(window, cx, || ThreadState::Open);
        let has_acted = use_signal(window, cx, || false);
        let current = state();
        let is_folded = current == ThreadState::Resolved;
        let is_peeking = current == ThreadState::Peeking;
        let is_open = current == ThreadState::Open;
        let move_to = {
            let has_acted = has_acted.clone();
            move |next: ThreadState| {
                has_acted.set(true);
                state.set(next);
            }
        };
        let toggle_resolved = {
            let is_open = is_open.clone();
            let move_to = move_to.clone();
            move |_| {
                if is_open {
                    move_to(ThreadState::Resolved);
                    return;
                }
                move_to(ThreadState::Open);
            }
        };
        let focus_mounted = move |event: FocusHandle| focus_after_change(event, *has_acted.peek());
        div()
            .look(section_look_of(is_folded))
            .role(Role::Region)
            .aria_label("Discussion thread")
            .child(AnimatedSize::new().map(|parent| {
                if is_folded {
                    return parent.child(
                        ResolvedSummary::new()
                            .on_show(move |_| move_to(ThreadState::Peeking))
                            .on_button_mounted(focus_mounted),
                    );
                }
                parent.child(
                    div()
                        .look(Look::new().flex().flex_col().gap_3())
                        .when(is_peeking, |parent| {
                            parent.child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .flex()
                                            .items_center()
                                            .gap_2()
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child(ResolvedGlyph::new().look(Look::new().size_4()))
                                    .child(resolved_by()),
                            )
                        })
                        .child(ThreadBody::new())
                        .child(
                            div()
                                .look(Look::new().flex().items_center().justify_end().gap_1())
                                .when(is_peeking, |parent| {
                                    parent.child(
                                        Button::new()
                                            .variant(ButtonVariant::Ghost)
                                            .size(ButtonSize::Sm)
                                            .on_click(move |_| move_to(ThreadState::Resolved))
                                            .child(
                                                ChevronDownIcon::new()
                                                    .look(Look::new().rotate(180.0)),
                                            )
                                            .child("Fold"),
                                    )
                                })
                                .child(
                                    Button::new()
                                        .variant(ButtonVariant::Outline)
                                        .size(ButtonSize::Sm)
                                        .on_click(toggle_resolved)
                                        .on_mounted(focus_mounted)
                                        .child(
                                            AnimatedSize::new()
                                                .r#as(AnimatedSizeAs::Span)
                                                .axis(SizeAxis::Width)
                                                .child(
                                                    Swap::new()
                                                        .swap_key(footer_key_of(current))
                                                        .content(move || {
                                                            if is_open {
                                                                div()
                                                                    .look(
                                                                        Look::new()
                                                                            .flex()
                                                                            .items_center()
                                                                            .gap_2(),
                                                                    )
                                                                    .child(CheckIcon::new())
                                                                    .child("Resolve thread")
                                                                    .into_any_element()
                                                            } else {
                                                                "Reopen".into_any_element()
                                                            }
                                                        }),
                                                ),
                                        ),
                                ),
                        ),
                )
            }))
    }
}
