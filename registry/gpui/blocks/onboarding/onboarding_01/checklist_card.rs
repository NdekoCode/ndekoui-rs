use gpui::Role;
use ndekoui_gpui::drawing::{Drawing, RenderRoots, Roots, roots};
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{ChevronDownIcon, LockIcon};
use ndekoui_gpui::prelude::*;

use crate::components::core::motion_number::MotionNumber;
use crate::components::lib::demonstration::{pressed_quiet_of, pressed_solid_of};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::{Fold, Swap};
use crate::components::ui::drawn_check::{
    DrawnCheck, DrawnCheckEntrance, DrawnCheckPace, DrawnCheckTone,
};

use super::calm_check::CalmCheck;
use super::data::{STEPS, SetupStep, StepId, WORKSPACE_NAME};
use super::progress_ring::ProgressRing;
use super::session::{ChecklistState, StepStatus, TOTAL, View, status_of};

fn number_look() -> Look {
    Look::new()
        .flex()
        .size(px(18.0))
        .items_center()
        .justify_center()
        .rounded_full()
        .text_size(px(11.0))
        .line_height(relative(1.0))
        .font_weight(FontWeight::MEDIUM)
        .tabular()
}

fn row_look() -> Look {
    Look::new()
        .flex()
        .h_10()
        .w_full()
        .items_center()
        .gap_2p5()
        .rounded(theme().radius_lg)
        .px_2()
        .text_left()
        .transition(Moves::COLORS, 150, Curve::Default)
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

fn how_to_toggle_look() -> Look {
    Look::new()
        .text_color(theme().primary_ink)
        .mx_neg_1()
        .flex()
        .h_6()
        .w_fit()
        .cursor_pointer()
        .items_center()
        .gap_1()
        .rounded(theme().radius_sm)
        .px_1()
        .text_xs()
        .line_height(rems(1.0))
        .font_weight(FontWeight::MEDIUM)
        .transition(Moves::COLORS | Moves::MOVE, 150, Curve::Default)
        .hover(|look| look.bg(theme().foreground.opacity(0.05)))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

fn row_chevron_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .size_3p5()
        .flex_shrink_0()
        .transition(Moves::MOVE, 200, Curve::OutStrong)
}

fn how_to_chevron_look() -> Look {
    Look::new()
        .size_3p5()
        .transition(Moves::MOVE, 200, Curve::OutStrong)
}

fn row_tone_of(status: StepStatus) -> Look {
    if status == StepStatus::Locked {
        return Look::new()
            .text_color(theme().muted_foreground)
            .cursor_not_allowed();
    }
    Look::new()
        .cursor_pointer()
        .hover(|look| look.bg(theme().foreground.opacity(0.04)))
}

fn chevron_turn_of(is_open: bool) -> Look {
    if is_open {
        return Look::new().rotate(180.0);
    }
    Look::new().rotate(0.0)
}

fn steps_left_line_of(left: usize) -> String {
    if left == 0 {
        return String::from("Every step is done");
    }
    if left == 1 {
        return String::from("1 step left");
    }
    format!("{left} steps left")
}

fn status_word_of(status: StepStatus) -> &'static str {
    match status {
        StepStatus::Done => "done",
        StepStatus::Current => "current",
        StepStatus::Locked => "locked",
    }
}

fn is_pressed_as(pressed: Option<&str>, prefix: &str, id: StepId) -> bool {
    let Some(pressed) = pressed else {
        return false;
    };
    let control = format!("{prefix}-{id}");
    pressed == control
}

fn inert_of(is_open: bool) -> Option<bool> {
    if is_open {
        return None;
    }
    Some(true)
}

fn mark_view_of(status: StepStatus, number: usize, starts_at_rest: bool) -> AnyElement {
    match status {
        StepStatus::Done => DrawnCheck::new()
            .tone(DrawnCheckTone::Success)
            .entrance(DrawnCheckEntrance::Draw)
            .pace(DrawnCheckPace::Calm)
            .starts_at_rest(starts_at_rest)
            .into_any_element(),
        StepStatus::Current => {
            let look = cn([
                number_look(),
                Look::new()
                    .bg(theme().primary)
                    .text_color(theme().primary_foreground),
            ]);
            div()
                .look(look)
                .child(number.to_string())
                .into_any_element()
        }
        StepStatus::Locked => {
            let look = cn([
                number_look(),
                Look::new()
                    .bg(theme().foreground.opacity(0.06))
                    .text_color(theme().muted_foreground),
            ]);
            div()
                .look(look)
                .child(number.to_string())
                .into_any_element()
        }
    }
}

struct StepMark {
    key: Key,
    status: StepStatus,
    number: usize,
}

component!(StepMark);

impl StepMark {
    #[track_caller]
    pub fn new(status: StepStatus) -> Self {
        Self {
            key: Key::here(),
            status,
            number: 0,
        }
    }

    pub fn number(mut self, number: usize) -> Self {
        self.number = number;
        self
    }
}

impl RenderOnce for StepMark {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { status, number, .. } = self;

        let has_rendered = use_hook(window, cx, || CopyValue::new(false));
        use_effect(window, cx, {
            let has_rendered = has_rendered.clone();
            move || has_rendered.set(true)
        });
        let starts_at_rest = !has_rendered.cloned();
        let swap_key = status_word_of(status);
        let mark = Drawing::new(move || mark_view_of(status, number, starts_at_rest));
        Swap::new()
            .look(Look::new().size(px(18.0)).flex_shrink_0().justify_center())
            .swap_key(swap_key)
            .content(move || mark.clone())
    }
}

struct HowTo {
    key: Key,
    step_id: StepId,
    lines: &'static [&'static str],
    is_open: bool,
    is_pressed: bool,
    on_toggle: EventHandler<StepId>,
}

component!(HowTo);

impl HowTo {
    #[track_caller]
    pub fn new(lines: &'static [&'static str]) -> Self {
        Self {
            key: Key::here(),
            step_id: "",
            lines,
            is_open: false,
            is_pressed: false,
            on_toggle: Callback::new(|_| {}),
        }
    }

    pub fn step_id(mut self, step_id: StepId) -> Self {
        self.step_id = step_id;
        self
    }

    pub fn is_open(mut self, is_open: bool) -> Self {
        self.is_open = is_open;
        self
    }

    pub fn is_pressed(mut self, is_pressed: bool) -> Self {
        self.is_pressed = is_pressed;
        self
    }

    pub fn on_toggle(mut self, on_toggle: impl Fn(StepId) + 'static) -> Self {
        self.on_toggle = Callback::new(on_toggle);
        self
    }
}

impl RenderOnce for HowTo {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            step_id,
            lines,
            is_open,
            is_pressed,
            on_toggle,
            ..
        } = self;

        let how_to_id = use_id(window, cx);
        let toggle_look = cn([how_to_toggle_look(), pressed_quiet_of(is_pressed)]);
        let chevron_look = cn([how_to_chevron_look(), chevron_turn_of(is_open)]);
        div()
            .look(Look::new().flex().w_full().flex_col())
            .child(
                html::button()
                    .look(toggle_look)
                    .aria_expanded(is_open)
                    .on_click(move |_| on_toggle.call(step_id))
                    .child("How it works")
                    .child(ChevronDownIcon::new().look(chevron_look)),
            )
            .child(
                Fold::new().open(is_open).id(how_to_id.clone()).child(
                    div()
                        .look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .flex()
                                .flex_col()
                                .gap_1()
                                .pl_4()
                                .pt_1p5()
                                .text_xs()
                                .line_height(rems(1.25)),
                        )
                        .role(Role::List)
                        .children(
                            lines.iter().map(|line| {
                                div().id(*line).look(Look::new().pl_0p5()).child(*line)
                            }),
                        ),
                ),
            )
    }
}

struct StepRow {
    key: Key,
    step: &'static SetupStep,
    number: usize,
    status: StepStatus,
    is_open: bool,
    is_how_to_open: bool,
    pressed: Option<&'static str>,
    on_toggle: EventHandler<StepId>,
    on_toggle_how_to: EventHandler<StepId>,
    on_complete: EventHandler<StepId>,
}

component!(StepRow);

impl StepRow {
    #[track_caller]
    pub fn new(step: &'static SetupStep, status: StepStatus) -> Self {
        Self {
            key: Key::here(),
            step,
            number: 0,
            status,
            is_open: false,
            is_how_to_open: false,
            pressed: None,
            on_toggle: Callback::new(|_| {}),
            on_toggle_how_to: Callback::new(|_| {}),
            on_complete: Callback::new(|_| {}),
        }
    }

    pub fn number(mut self, number: usize) -> Self {
        self.number = number;
        self
    }

    pub fn is_open(mut self, is_open: bool) -> Self {
        self.is_open = is_open;
        self
    }

    pub fn is_how_to_open(mut self, is_how_to_open: bool) -> Self {
        self.is_how_to_open = is_how_to_open;
        self
    }

    pub fn pressed(mut self, pressed: &'static str) -> Self {
        self.pressed = Some(pressed);
        self
    }

    pub fn on_toggle(mut self, on_toggle: impl Fn(StepId) + 'static) -> Self {
        self.on_toggle = Callback::new(on_toggle);
        self
    }

    pub fn on_toggle_how_to(mut self, on_toggle_how_to: impl Fn(StepId) + 'static) -> Self {
        self.on_toggle_how_to = Callback::new(on_toggle_how_to);
        self
    }

    pub fn on_complete(mut self, on_complete: impl Fn(StepId) + 'static) -> Self {
        self.on_complete = Callback::new(on_complete);
        self
    }
}

impl RenderOnce for StepRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            step,
            number,
            status,
            is_open,
            is_how_to_open,
            pressed,
            on_toggle,
            on_toggle_how_to,
            on_complete,
            ..
        } = self;

        let body_id = use_id(window, cx);
        let is_locked = status == StepStatus::Locked;
        let is_current = status == StepStatus::Current;
        let own_row_look = cn([row_look(), row_tone_of(status)]);
        let chevron_look = cn([row_chevron_look(), chevron_turn_of(is_open)]);
        let is_how_to_pressed = is_pressed_as(pressed, "howto", step.id);
        let is_cta_pressed = is_pressed_as(pressed, "cta", step.id);
        div()
            .child(
                html::button()
                    .look(own_row_look)
                    .data("step-row", true)
                    .aria_expanded(is_open)
                    .disabled(is_locked)
                    .on_click({
                        let step = step;
                        move |_| on_toggle.call(step.id)
                    })
                    .child(StepMark::new(status).number(number))
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .min_w_0()
                                    .flex_1()
                                    .truncate()
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(step.title),
                    )
                    .map(|parent| {
                        if is_locked {
                            return parent
                                .child(LockIcon::new().look(Look::new().size_3p5().flex_shrink_0()))
                                .child(div().look(Look::new().sr_only()).child("Locked"));
                        }
                        parent.child(ChevronDownIcon::new().look(chevron_look))
                    }),
            )
            .child(
                Fold::new().open(is_open).id(body_id.clone()).child(
                    div()
                        .look(
                            Look::new()
                                .flex()
                                .flex_col()
                                .items_start()
                                .gap_2p5()
                                .pl(rems(2.375))
                                .pr_2()
                                .pb_2p5(),
                        )
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .text_xs()
                                        .line_height(rems(1.25)),
                                )
                                .child(step.detail),
                        )
                        .when_some(step.how_to, |parent, lines| {
                            parent.child(
                                HowTo::new(lines)
                                    .step_id(step.id)
                                    .is_open(is_how_to_open)
                                    .is_pressed(is_how_to_pressed)
                                    .on_toggle(move |event| on_toggle_how_to.call(event)),
                            )
                        })
                        .when_some(step.action, |parent, label| {
                            parent.when(is_current, |parent| {
                                parent.child(
                                    Button::new()
                                        .look(pressed_solid_of(is_cta_pressed))
                                        .r#type("button")
                                        .size(ButtonSize::Sm)
                                        .data("step-cta", true)
                                        .data(format!("step-cta={}", step.id), true)
                                        .on_click(move |_| on_complete.call(step.id))
                                        .child(label),
                                )
                            })
                        }),
                ),
            )
    }
}

struct Reveal {
    key: Key,
    is_open: bool,
    children: Vec<AnyElement>,
}

component!(Reveal);

impl Reveal {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            is_open: false,
            children: Vec::new(),
        }
    }

    pub fn is_open(mut self, is_open: bool) -> Self {
        self.is_open = is_open;
        self
    }
}

impl ParentElement for Reveal {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Reveal {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            is_open, children, ..
        } = self;

        let inert = inert_of(is_open);
        let content = html::tag().inert(inert.is_some()).children(children);
        Fold::new().open(is_open).child(content)
    }
}

pub struct ChecklistCard {
    key: Key,
    state: ChecklistState,
    pressed: Option<&'static str>,
    on_toggle: EventHandler<StepId>,
    on_toggle_how_to: EventHandler<StepId>,
    on_complete: EventHandler<StepId>,
    on_snooze: EventHandler<()>,
    on_dismiss: EventHandler<()>,
}

roots!(ChecklistCard);

#[allow(dead_code)]
impl ChecklistCard {
    #[track_caller]
    pub fn new(state: ChecklistState) -> Self {
        Self {
            key: Key::here(),
            state,
            pressed: None,
            on_toggle: Callback::new(|_| {}),
            on_toggle_how_to: Callback::new(|_| {}),
            on_complete: Callback::new(|_| {}),
            on_snooze: Callback::new(|_| {}),
            on_dismiss: Callback::new(|_| {}),
        }
    }

    pub fn pressed(mut self, pressed: &'static str) -> Self {
        self.pressed = Some(pressed);
        self
    }

    pub fn on_toggle(mut self, on_toggle: impl Fn(StepId) + 'static) -> Self {
        self.on_toggle = Callback::new(on_toggle);
        self
    }

    pub fn on_toggle_how_to(mut self, on_toggle_how_to: impl Fn(StepId) + 'static) -> Self {
        self.on_toggle_how_to = Callback::new(on_toggle_how_to);
        self
    }

    pub fn on_complete(mut self, on_complete: impl Fn(StepId) + 'static) -> Self {
        self.on_complete = Callback::new(on_complete);
        self
    }

    pub fn on_snooze(mut self, on_snooze: impl Fn(()) + 'static) -> Self {
        self.on_snooze = Callback::new(on_snooze);
        self
    }

    pub fn on_dismiss(mut self, on_dismiss: impl Fn(()) + 'static) -> Self {
        self.on_dismiss = Callback::new(on_dismiss);
        self
    }
}

impl RenderRoots for ChecklistCard {
    fn render_roots(self, _: &mut Window, _: &mut App) -> Roots {
        let Self {
            state,
            pressed,
            on_toggle,
            on_toggle_how_to,
            on_complete,
            on_snooze,
            on_dismiss,
            ..
        } = self;

        let done_count = state.done.len();
        let left = TOTAL - done_count;
        let is_complete = state.view == View::Complete;
        let number_value = done_count as f64;
        let left_line = steps_left_line_of(left);
        let is_snooze_pressed = pressed == Some("snooze");
        let snooze_look = cn([
            Look::new().text_color(theme().muted_foreground),
            pressed_quiet_of(is_snooze_pressed),
        ]);
        Roots::new()
            .child(
                Reveal::new()
                    .is_open(is_complete)
                    .when(
                        is_complete,
                        |parent| {
                            parent
                                .child(
                                    html::tag()
                                        .look(Look::new().flex().items_center().gap_3().p_4())
                                        .data("complete", true)
                                        .tabindex(-1)
                                        .child(CalmCheck::new())
                                        .child(
                                            div()
                                                .look(Look::new().flex().min_w_0().flex_col().gap_0p5())
                                                .child(
                                                    div()
                                                        .look(
                                                            Look::new()
                                                                .text_sm()
                                                                .line_height(rems(1.25))
                                                                .font_weight(FontWeight::MEDIUM),
                                                        )
                                                        .child(format!("{WORKSPACE_NAME} is set up")),
                                                )
                                                .child(
                                                    div()
                                                        .look(
                                                            Look::new()
                                                                .text_color(theme().muted_foreground)
                                                                .text_xs()
                                                                .line_height(rems(1.0)),
                                                        )
                                                        .child("This guide stays under Setup guide in the top bar"),
                                                ),
                                        ),
                                )
                        },
                    ),
            )
            .child(
                Reveal::new()
                    .is_open(!is_complete)
                    .child(
                        div()
                            .look(
                                Look::new().flex().items_center().gap_3().p_3p5().pb_2(),
                            )
                            .child(
                                ProgressRing::new()
                                    .done(done_count)
                                    .total(TOTAL)
                                    .child(
                                        MotionNumber::new()
                                            .look(
                                                Look::new()
                                                    .text_xs()
                                                    .line_height(relative(1.0))
                                                    .font_weight(FontWeight::SEMIBOLD),
                                            )
                                            .value(number_value),
                                    ),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new().flex().min_w_0().flex_1().flex_col().gap_0p5(),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .truncate()
                                                    .text_sm()
                                                    .line_height(rems(1.25))
                                                    .font_weight(FontWeight::MEDIUM),
                                            )
                                            .child(format!("Set up {WORKSPACE_NAME}")),
                                    )
                                    .child(
                                        html::inline()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .text_xs()
                                                    .line_height(rems(1.0))
                                                    .tabular(),
                                            )
                                            .child(
                                                div()
                                                    .look(Look::new().sr_only())
                                                    .child(format!("{done_count} of {TOTAL} steps done. ")),
                                            )
                                            .child(left_line),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().px_1p5())
                            .role(Role::List)
                            .children(
                                STEPS
                                    .iter()
                                    .enumerate()
                                    .map(|(index, step)| {
                                        StepRow::new(step, status_of(&state.done, step.id))
                                            .key(step.id)
                                            .number(index + 1)
                                            .is_open(state.open_id == Some(step.id))
                                            .is_how_to_open(state.how_to_id == Some(step.id))
                                            .when_some(
                                                pressed,
                                                |parent, pressed| parent.pressed(pressed),
                                            )
                                            .on_toggle({
                                                let on_toggle = on_toggle.clone();
                                                move |event| on_toggle.call(event)
                                            })
                                            .on_toggle_how_to({
                                                let on_toggle_how_to = on_toggle_how_to.clone();
                                                move |event| on_toggle_how_to.call(event)
                                            })
                                            .on_complete({
                                                let on_complete = on_complete.clone();
                                                move |event| on_complete.call(event)
                                            })
                                    }),
                            ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .items_center()
                                    .justify_end()
                                    .gap_1()
                                    .p_1p5()
                                    .pt_1(),
                            )
                            .child(
                                Button::new()
                                    .look(snooze_look)
                                    .r#type("button")
                                    .variant(ButtonVariant::Ghost)
                                    .size(ButtonSize::Sm)
                                    .on_click(move |_| on_snooze.call(()))
                                    .child("Snooze"),
                            )
                            .child(
                                Button::new()
                                    .look(Look::new().text_color(theme().muted_foreground))
                                    .r#type("button")
                                    .variant(ButtonVariant::Ghost)
                                    .size(ButtonSize::Sm)
                                    .on_click(move |_| on_dismiss.call(()))
                                    .child("Dismiss"),
                            ),
                    ),
            )
    }
}
