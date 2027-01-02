use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{ChevronDownIcon, CircleCheckIcon};
use ndekoui_gpui::prelude::*;

use crate::components::lib::agent_run::series_color_of;
use crate::components::lib::demonstration::pressed_solid_of;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::{Fold, Swap};
use crate::components::ui::drawn_check::{DrawnCheck, DrawnCheckEntrance, DrawnCheckTone};
use crate::components::ui::mesh_tile::MeshTile;
use crate::components::ui::morph_button::{MorphButton, MorphLabels, MorphState};

use super::data::{
    CODER, LineKind, NOTE_REPLY, OLD_REPLY, OLD_THREAD_LINE, PULL_REQUEST, REVIEWER_NAME,
    SUGGESTION, SUGGESTION_REPLY,
};
use super::session::{ReplyStatus, Thread};

fn chevron_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .ml_auto()
        .size_4()
        .transition(Moves::MOVE, 200, Curve::OutStrong)
}

pub fn sign_of(kind: LineKind) -> &'static str {
    match kind {
        LineKind::Same => " ",
        LineKind::Added => "+",
        LineKind::Removed => "-",
    }
}

pub fn line_tint_of(kind: LineKind) -> Look {
    match kind {
        LineKind::Same => Look::new(),
        LineKind::Added => Look::new().bg(theme().success.opacity(0.1)),
        LineKind::Removed => Look::new().bg(theme().destructive.opacity(0.1)),
    }
}

struct CoderTile {
    key: Key,
}

component!(CoderTile);

impl CoderTile {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for CoderTile {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let color = series_color_of(CODER.series);

        MeshTile::new()
            .look(Look::new().size_6().rounded(theme().radius_md))
            .seed(CODER.name)
            .color(color)
    }
}

struct TypingDots {
    key: Key,
}

component!(TypingDots);

impl TypingDots {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for TypingDots {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(Look::new().flex().h_6().items_center().gap_1())
            .role(Role::Status)
            .child(
                div()
                    .look(Look::new().sr_only())
                    .child("Coder is writing a reply"),
            )
            .child(
                div().look(
                    Look::new()
                        .bg(theme().muted_foreground)
                        .size_1p5()
                        .animate(Animation::Pulse)
                        .rounded_full(),
                ),
            )
            .child(
                div().look(
                    Look::new()
                        .bg(theme().muted_foreground)
                        .size_1p5()
                        .animate(Animation::Pulse)
                        .rounded_full()
                        .animation_delay(160),
                ),
            )
            .child(
                div().look(
                    Look::new()
                        .bg(theme().muted_foreground)
                        .size_1p5()
                        .animate(Animation::Pulse)
                        .rounded_full()
                        .animation_delay(320),
                ),
            )
    }
}

fn morph_state_of(apply: MorphState) -> MorphState {
    if apply == MorphState::Busy {
        return MorphState::Busy;
    }
    MorphState::Idle
}

fn pressed_quiet_of(is_pressed: bool) -> Look {
    if is_pressed {
        return Look::new().scale(0.94).bg(theme().foreground.opacity(0.07));
    }
    Look::new()
}

struct SuggestionBlock {
    key: Key,
    apply: MorphState,
    is_pressed: bool,
    on_apply: EventHandler<()>,
}

component!(SuggestionBlock);

impl SuggestionBlock {
    #[track_caller]
    pub fn new(apply: MorphState) -> Self {
        Self {
            key: Key::here(),
            apply,
            is_pressed: false,
            on_apply: Callback::new(|_| {}),
        }
    }

    pub fn is_pressed(mut self, is_pressed: bool) -> Self {
        self.is_pressed = is_pressed;
        self
    }

    pub fn on_apply(mut self, on_apply: impl Fn(()) + 'static) -> Self {
        self.on_apply = Callback::new(on_apply);
        self
    }
}

impl RenderOnce for SuggestionBlock {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            apply,
            is_pressed,
            on_apply,
            ..
        } = self;

        let is_applied = apply == MorphState::Done;
        let applied_key = is_applied.to_string();
        let morph_state = morph_state_of(apply);
        let apply_look = pressed_solid_of(is_pressed);

        div()
            .look(
                Look::new()
                    .bg(theme().foreground.opacity(0.04))
                    .flex()
                    .flex_col()
                    .gap_2()
                    .rounded(theme().radius_lg)
                    .p_2(),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .px_1()
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child("Suggested change"),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .bg(theme().card)
                            .overflow_hidden()
                            .rounded(theme().radius_md)
                            .py_1()
                            .font_family(MONO)
                            .text_xs()
                            .line_height(rems(1.25))
                            .dark(|look| look.bg(theme().foreground.opacity(0.04))),
                    )
                    .role(Role::List)
                    .children(SUGGESTION.into_iter().map(|line| {
                        div()
                            .id(line.key)
                            .look(cn([
                                Look::new().flex().gap_2().px_2(),
                                line_tint_of(line.kind),
                            ]))
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .w_3()
                                            .flex_shrink_0()
                                            .select_none(),
                                    )
                                    .data("aria-hidden", true)
                                    .child(sign_of(line.kind)),
                            )
                            .child(
                                div()
                                    .look(cn([
                                        Look::new().font_family(MONO),
                                        Look::new().whitespace_normal(),
                                    ]))
                                    .child(line.text),
                            )
                    })),
            )
            .child(
                div()
                    .look(Look::new().flex().min_h_7().items_center().px_1())
                    .child(Swap::new().swap_key(applied_key).content(move || {
                        if is_applied {
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().success_foreground)
                                        .flex()
                                        .items_center()
                                        .gap_1p5()
                                        .text_xs()
                                        .line_height(rems(1.0))
                                        .font_weight(FontWeight::MEDIUM),
                                )
                                .child(
                                    DrawnCheck::new()
                                        .tone(DrawnCheckTone::Success)
                                        .entrance(DrawnCheckEntrance::Draw),
                                )
                                .child("Applied in")
                                .child(
                                    div()
                                        .look(cn([
                                            Look::new().font_family(MONO),
                                            Look::new().font_family(MONO),
                                        ]))
                                        .child(PULL_REQUEST.commit),
                                )
                                .into_any_element()
                        } else {
                            MorphButton::new()
                                .look(apply_look.clone())
                                .r#type("button")
                                .size(ButtonSize::Sm)
                                .state(morph_state)
                                .labels(MorphLabels::new("Apply suggestion", "Applying", "Applied"))
                                .on_click({
                                    let on_apply = on_apply.clone();
                                    move |_| on_apply.call(())
                                })
                                .into_any_element()
                        }
                    })),
            )
    }
}

fn reply_text_of(thread: &Thread) -> &'static str {
    if thread.line_key == OLD_THREAD_LINE {
        return OLD_REPLY;
    }
    if thread.reply == ReplyStatus::Suggestion {
        return SUGGESTION_REPLY;
    }
    NOTE_REPLY
}

fn chevron_of(is_folded: bool) -> Look {
    if is_folded {
        return Look::new().rotate(0.0);
    }
    Look::new().rotate(180.0)
}

pub struct ReviewThread {
    key: Key,
    thread: Thread,
    pressed: Option<&'static str>,
    on_apply: EventHandler<&'static str>,
    on_resolve: EventHandler<&'static str>,
    on_toggle_fold: EventHandler<&'static str>,
}

component!(ReviewThread);

#[allow(dead_code)]
impl ReviewThread {
    #[track_caller]
    pub fn new(thread: Thread) -> Self {
        Self {
            key: Key::here(),
            thread,
            pressed: None,
            on_apply: Callback::new(|_| {}),
            on_resolve: Callback::new(|_| {}),
            on_toggle_fold: Callback::new(|_| {}),
        }
    }

    pub fn pressed(mut self, pressed: &'static str) -> Self {
        self.pressed = Some(pressed);
        self
    }

    pub fn on_apply(mut self, on_apply: impl Fn(&'static str) + 'static) -> Self {
        self.on_apply = Callback::new(on_apply);
        self
    }

    pub fn on_resolve(mut self, on_resolve: impl Fn(&'static str) + 'static) -> Self {
        self.on_resolve = Callback::new(on_resolve);
        self
    }

    pub fn on_toggle_fold(mut self, on_toggle_fold: impl Fn(&'static str) + 'static) -> Self {
        self.on_toggle_fold = Callback::new(on_toggle_fold);
        self
    }
}

impl RenderOnce for ReviewThread {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            thread,
            pressed,
            on_apply,
            on_resolve,
            on_toggle_fold,
            ..
        } = self;

        let line_key = thread.line_key;
        let is_typing = thread.reply == ReplyStatus::Typing;
        let has_suggestion = thread.reply == ReplyStatus::Suggestion;
        let is_open = !thread.is_folded;
        let reply_text = reply_text_of(&thread);
        let is_apply_pressed = pressed == Some("apply");
        let is_resolve_pressed = pressed == Some("resolve");
        let resolve_look = pressed_quiet_of(is_resolve_pressed);
        let own_chevron_look = cn([chevron_look(), chevron_of(thread.is_folded)]);
        let comment = thread.comment.clone();

        div()
            .look(
                Look::new()
                    .bg(theme().card)
                    .ring(theme().hairline, theme().border)
                    .rounded(theme().radius_lg)
                    .font_family(FONT)
                    .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04))
                        .blur_radius(px(2.0))])
                    .dark(|look| look.bg(theme().foreground.opacity(0.04))),
            )
            .when(thread.is_resolved, |parent| {
                parent.child(
                    html::button()
                        .look(
                            Look::new()
                                .flex()
                                .h_9()
                                .w_full()
                                .cursor_pointer()
                                .items_center()
                                .gap_2()
                                .rounded(theme().radius_lg)
                                .px_3()
                                .text_left()
                                .text_xs()
                                .line_height(rems(1.0))
                                .hover(|look| look.bg(theme().foreground.opacity(0.03)))
                                .focus_visible(|look| {
                                    look.ring(px(3.0), theme().ring.opacity(0.25))
                                }),
                        )
                        .aria_expanded(is_open)
                        .on_click({
                            let line_key = line_key;
                            move |_| on_toggle_fold.call(line_key)
                        })
                        .child(
                            CircleCheckIcon::new().look(
                                Look::new()
                                    .text_color(theme().success_foreground)
                                    .size_4()
                                    .flex_shrink_0(),
                            ),
                        )
                        .child(
                            div()
                                .look(Look::new().font_weight(FontWeight::MEDIUM))
                                .child("Resolved conversation"),
                        )
                        .child(
                            div()
                                .look(Look::new().text_color(theme().muted_foreground))
                                .child("2 comments"),
                        )
                        .child(ChevronDownIcon::new().look(own_chevron_look)),
                )
            })
            .child(
                Fold::new().open(is_open).child(
                    div()
                        .look(Look::new().flex().flex_col().gap_3().p_3())
                        .child(
                            div()
                                .look(Look::new().flex().gap_2p5())
                                .child(Avatar::new().look(Look::new().size_6()).seed(REVIEWER_NAME))
                                .child(
                                    div()
                                        .look(Look::new().flex().min_w_0().flex_col())
                                        .child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .text_xs()
                                                        .line_height(rems(1.5))
                                                        .font_weight(FontWeight::MEDIUM),
                                                )
                                                .child(REVIEWER_NAME),
                                        )
                                        .child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .text_size(px(13.0))
                                                        .line_height(relative(1.625)),
                                                )
                                                .child(comment),
                                        ),
                                ),
                        )
                        .child(
                            div()
                                .look(Look::new().flex().gap_2p5())
                                .child(CoderTile::new())
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .flex()
                                                .min_w_0()
                                                .flex_1()
                                                .flex_col()
                                                .gap_2(),
                                        )
                                        .child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .text_xs()
                                                        .line_height(rems(1.5))
                                                        .font_weight(FontWeight::MEDIUM),
                                                )
                                                .child(CODER.name),
                                        )
                                        .map(|parent| {
                                            if is_typing {
                                                return parent.child(TypingDots::new());
                                            }
                                            parent.child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .text_size(px(13.0))
                                                            .line_height(relative(1.625))
                                                            .transition(
                                                                Moves::OPACITY,
                                                                300,
                                                                Curve::Default,
                                                            )
                                                            .starting(|look| look.opacity(0.0)),
                                                    )
                                                    .child(reply_text),
                                            )
                                        })
                                        .when(has_suggestion, |parent| {
                                            parent.child(
                                                SuggestionBlock::new(thread.apply)
                                                    .is_pressed(is_apply_pressed)
                                                    .on_apply({
                                                        let line_key = line_key;
                                                        move |_| on_apply.call(line_key)
                                                    }),
                                            )
                                        }),
                                ),
                        )
                        .when(!thread.is_resolved, |parent| {
                            parent.child(
                                div().look(Look::new().flex().justify_end()).child(
                                    Button::new()
                                        .look(resolve_look)
                                        .r#type("button")
                                        .variant(ButtonVariant::Outline)
                                        .size(ButtonSize::Sm)
                                        .disabled(is_typing)
                                        .on_click(move |_| on_resolve.call(line_key))
                                        .child("Resolve conversation"),
                                ),
                            )
                        }),
                ),
            )
    }
}
