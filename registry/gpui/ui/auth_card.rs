#![allow(dead_code, reason = "a screen uses only some of the parts")]

use gpui::{BoxShadow, FocusHandle, FontWeight, Role, black};
use ndekoui_gpui::icons::LoaderCircleIcon;
use ndekoui_gpui::motion::{
    Carry, CubicBezier, Length, PresenceMode, PresenceMotion, PresenceRow, Target, Transition,
    use_presence, use_presence_list, use_row_presence, use_swap,
};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::theme::theme;
use ndekoui_gpui::time::wait_ms;

use crate::components::ui::animated_size::{AnimatedSize, AnimatedSizeAs, SizeAxis};
use crate::components::ui::button::{Button, ButtonSize};
use crate::components::ui::field::{ErrorMatch, FieldError};

const EASE_OUT_STRONG: CubicBezier = CubicBezier::new(0.23, 1.0, 0.32, 1.0);

const STEP_IN: Transition = Transition::tween(0.2, EASE_OUT_STRONG);

const STEP_OUT: Transition = Transition::tween(0.15, EASE_OUT_STRONG);

const SWAP_TRANSITION: Transition = Transition::tween(0.15, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

const STEP_HIDDEN: Target = Target {
    opacity: Some(0.0),
    scale: Some(0.98),
    blur: Some(2.0),
    ..Target::NONE
};

const SWAP_HIDDEN: Target = Target {
    opacity: Some(0.0),
    scale: Some(0.6),
    blur: Some(2.0),
    ..Target::NONE
};

const SHOWN: Target = Target {
    opacity: Some(1.0),
    scale: Some(1.0),
    blur: Some(0.0),
    ..Target::NONE
};

const FOLDED: Target = Target {
    height: Some(Length::Px(0.0)),
    opacity: Some(0.0),
    ..Target::NONE
};

const UNFOLDED: Target = Target {
    height: Some(Length::Auto),
    opacity: Some(1.0),
    ..Target::NONE
};

const FADE_HIDDEN: Target = Target {
    opacity: Some(0.0),
    ..Target::NONE
};

const FADE_SHOWN: Target = Target {
    opacity: Some(1.0),
    ..Target::NONE
};

const STEP_VARIANTS: PresenceMotion = PresenceMotion {
    initial: STEP_HIDDEN,
    animate: SHOWN,
    exit: STEP_HIDDEN,
    transition: STEP_IN,
    delay: 0.0,
    exit_transition: STEP_OUT,
    exit_delay: 0.0,
};

const SWAP_VARIANTS: PresenceMotion = PresenceMotion {
    initial: SWAP_HIDDEN,
    animate: SHOWN,
    exit: SWAP_HIDDEN,
    transition: SWAP_TRANSITION,
    delay: 0.0,
    exit_transition: SWAP_TRANSITION,
    exit_delay: 0.0,
};

const ERROR_VARIANTS: PresenceMotion = PresenceMotion {
    initial: FOLDED,
    animate: UNFOLDED,
    exit: FOLDED,
    transition: STEP_IN,
    delay: 0.0,
    exit_transition: STEP_OUT,
    exit_delay: 0.0,
};

const FADE_VARIANTS: PresenceMotion = PresenceMotion {
    initial: FADE_HIDDEN,
    animate: FADE_SHOWN,
    exit: FADE_HIDDEN,
    transition: STEP_IN,
    delay: 0.0,
    exit_transition: STEP_OUT,
    exit_delay: 0.0,
};

fn shell() -> Look {
    Look::new()
        .w_full()
        .max_w(rems(25.0))
        .min_w_0()
        .p_1()
        .rounded(theme().radius_2xl)
        .bg(theme().foreground.opacity(0.035))
        .ring(theme().hairline, theme().border)
}

fn card() -> Look {
    let tint = theme().foreground.opacity(0.03);
    let fall = BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0));
    Look::new()
        .p_6()
        .rounded(theme().radius_xl)
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .shadow_css(&[fall])
        .dark(move |look| look.bg(theme().card.blend(tint)))
}

fn footer_look() -> Look {
    Look::new()
        .px_6()
        .py_3()
        .text_center()
        .text_size(px(13.0))
        .text_color(theme().muted_foreground)
        .balance()
}

fn step_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    STEP_VARIANTS
}

fn swap_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    SWAP_VARIANTS
}

fn error_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    ERROR_VARIANTS
}

/// The heading of the step on screen, focused when a step takes the place of another.
#[derive(Clone)]
struct StepTitle(FocusHandle);

struct StepRow {
    key: Key,
    presence: Option<PresenceRow>,
    motion: PresenceMotion,
    children: Vec<AnyElement>,
}

component!(StepRow);

impl StepRow {
    #[track_caller]
    fn new() -> Self {
        Self {
            key: Key::here(),
            presence: None,
            motion: STEP_VARIANTS,
            children: Vec::new(),
        }
    }

    fn presence(mut self, presence: PresenceRow) -> Self {
        self.presence = Some(presence);
        self
    }

    fn motion(mut self, motion: PresenceMotion) -> Self {
        self.motion = motion;
        self
    }
}

impl ParentElement for StepRow {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for StepRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let row = self.presence.expect("a step row has a presence");
        let presence = use_row_presence(window, cx, row, self.motion);
        let look = Look::new().flex().flex_col().gap_6();
        div()
            .look(cn([look, presence.look()]))
            .children(self.children)
            .carried(presence)
    }
}

pub struct StepSwap {
    key: Key,
    step_key: &'static str,
    children: Vec<AnyElement>,
}

component!(StepSwap);
ndekoui_gpui::default_new!(StepSwap);

impl StepSwap {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            step_key: "",
            children: Vec::new(),
        }
    }

    pub fn step_key(mut self, step_key: &'static str) -> Self {
        self.step_key = step_key;
        self
    }

    /// What the step shows, drawn for this step only.
    pub fn content<E: IntoElement>(mut self, content: impl Fn() -> E + 'static) -> Self {
        self.children.push(content().into_any_element());
        self
    }
}

impl ParentElement for StepSwap {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

fn key_of_step(step: &&'static str) -> &'static str {
    step
}

impl RenderOnce for StepSwap {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let should_reduce_motion = prefers_reduced_motion(cx);
        let motion = step_variants_of(should_reduce_motion);
        let step = self.step_key;
        let frame = window.use_keyed_state("frame", cx, |_, cx| cx.focus_handle());
        let frame = frame.read(cx).clone();
        let title = window.use_keyed_state("title", cx, |_, cx| cx.focus_handle());
        let title = title.read(cx).clone();
        let shown_step = use_hook(window, cx, || CopyValue::new(step));
        let has_changed = shown_step.get() != step;
        let had_focus = frame.contains_focused(window, cx);
        if has_changed {
            shown_step.set(step);
        }
        if has_changed && had_focus {
            let title = title.clone();
            window.defer(cx, move |window, cx| title.focus(window, cx));
        }
        let list = use_swap(window, cx, &step, key_of_step);
        let mut children = self.children;
        let mut rows = Vec::new();
        for row in list.rows() {
            let is_shown = row.item == step;
            let mut step_row = StepRow::new()
                .key(row.key)
                .presence(row.presence)
                .motion(motion);
            if is_shown {
                step_row = step_row.children(std::mem::take(&mut children));
            }
            rows.push(step_row);
        }
        let steps = div()
            .track_focus(&frame)
            .relative()
            .flex()
            .flex_col()
            .gap_6()
            .children(rows);
        provide(StepTitle(title), steps)
    }
}

pub struct AuthCard {
    key: Key,
    look: Look,
    footer: Option<AnyElement>,
    children: Vec<AnyElement>,
}

component!(AuthCard);
ndekoui_gpui::default_new!(AuthCard);

impl AuthCard {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            look: Look::new(),
            footer: None,
            children: Vec::new(),
        }
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }

    pub fn footer(mut self, footer: impl IntoElement) -> Self {
        self.footer = Some(footer.into_any_element());
        self
    }
}

impl ParentElement for AuthCard {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for AuthCard {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let content_look = Look::new().relative().flex().flex_col().gap_6();
        let content = AnimatedSize::new()
            .content_look(content_look)
            .children(self.children);
        let footer = self
            .footer
            .map(|footer| div().look(footer_look()).child(footer));
        div()
            .look(cn([shell(), self.look]))
            .child(div().look(card()).child(content))
            .children(footer)
    }
}

pub struct AuthMark {
    key: Key,
    children: Vec<AnyElement>,
}

component!(AuthMark);
ndekoui_gpui::default_new!(AuthMark);

impl AuthMark {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            children: Vec::new(),
        }
    }
}

impl ParentElement for AuthMark {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for AuthMark {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let look = Look::new()
            .flex()
            .size(px(44.0))
            .items_center()
            .justify_center()
            .rounded(theme().radius_lg)
            .text_color(theme().foreground)
            .svg_look(|look| look.size_5());
        div().flex().child(
            div()
                .look(cn([Look::new().keycap_3d(), look]))
                .children(self.children),
        )
    }
}

pub struct AuthHead {
    key: Key,
    mark: Option<AnyElement>,
    title: SharedString,
    look: Look,
    children: Vec<AnyElement>,
}

component!(AuthHead);
ndekoui_gpui::default_new!(AuthHead);

impl AuthHead {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            mark: None,
            title: SharedString::default(),
            look: Look::new(),
            children: Vec::new(),
        }
    }

    pub fn mark(mut self, mark: impl IntoElement) -> Self {
        self.mark = Some(mark.into_any_element());
        self
    }

    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = title.into();
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl ParentElement for AuthHead {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for AuthHead {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let title_look = Look::new()
            .text_size(px(18.0))
            .line_height(px(28.0))
            .font_weight(FontWeight::SEMIBOLD)
            .balance();
        let title = div()
            .id("title")
            .role(Role::Heading)
            .aria_level(2)
            .when_some(try_use_context::<StepTitle>(window, cx), |title, step| {
                title.track_focus(&step.0.tab_stop(false))
            })
            .look(title_look)
            .child(self.title);
        let text_look = Look::new()
            .text_size(px(13.0))
            .line_height(px(19.5))
            .text_color(theme().muted_foreground);
        let text = div().look(text_look).children(self.children);
        let words = div()
            .flex()
            .flex_col()
            .gap(px(6.0))
            .child(title)
            .child(text);
        let look = Look::new()
            .flex()
            .flex_col()
            .items_center()
            .gap_4()
            .text_center();
        div()
            .look(cn([look, self.look]))
            .children(self.mark)
            .child(words)
    }
}

fn divider_line() -> gpui::Div {
    div().flex_1().h(theme().hairline).bg(theme().border)
}

pub struct AuthDivider {
    key: Key,
    label: SharedString,
}

component!(AuthDivider);
ndekoui_gpui::default_new!(AuthDivider);

impl AuthDivider {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            label: SharedString::default(),
        }
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }
}

impl RenderOnce for AuthDivider {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        div()
            .flex()
            .items_center()
            .gap_3()
            .text_size(px(12.0))
            .line_height(px(16.0))
            .text_color(theme().muted_foreground)
            .child(divider_line())
            .child(self.label)
            .child(divider_line())
    }
}

pub struct ErrorPresence {
    key: Key,
    error: Option<String>,
}

component!(ErrorPresence);
ndekoui_gpui::default_new!(ErrorPresence);

impl ErrorPresence {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            error: None,
        }
    }

    pub fn error(mut self, error: impl Into<Option<String>>) -> Self {
        self.error = error.into();
        self
    }
}

impl RenderOnce for ErrorPresence {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let should_reduce_motion = prefers_reduced_motion(cx);
        let motion = error_variants_of(should_reduce_motion);
        let has_error = self.error.is_some();
        let presence = use_presence(window, cx, has_error, motion);
        let kept_error = use_hook(window, cx, || CopyValue::new(String::new()));
        if let Some(text) = self.error {
            kept_error.set(text);
        }
        if !presence.is_mounted() {
            return div().into_any_element();
        }
        let error = FieldError::new()
            .matching(ErrorMatch::Always)
            .look(Look::new().pt(px(6.0)))
            .child(kept_error.get());
        let look = Look::new().overflow_hidden();
        div()
            .look(cn([look, presence.look()]))
            .child(error)
            .child(presence.probe())
            .into_any_element()
    }
}

fn spinners_of(is_working: bool) -> Vec<&'static str> {
    if is_working {
        return vec!["spinner"];
    }
    Vec::new()
}

fn key_of_spinner(spinner: &&'static str) -> &'static str {
    spinner
}

struct SpinnerRow {
    key: Key,
    presence: Option<PresenceRow>,
    motion: PresenceMotion,
}

component!(SpinnerRow);

impl SpinnerRow {
    #[track_caller]
    fn new() -> Self {
        Self {
            key: Key::here(),
            presence: None,
            motion: SWAP_VARIANTS,
        }
    }

    fn presence(mut self, presence: PresenceRow) -> Self {
        self.presence = Some(presence);
        self
    }

    fn motion(mut self, motion: PresenceMotion) -> Self {
        self.motion = motion;
        self
    }
}

impl RenderOnce for SpinnerRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let row = self.presence.expect("a spinner row has a presence");
        let presence = use_row_presence(window, cx, row, self.motion);
        let spin = Look::new().animate(Animation::Spin);
        div()
            .look(cn([Look::new().flex(), presence.look()]))
            .child(LoaderCircleIcon::new().look(spin))
            .carried(presence)
    }
}

struct LabelRow {
    key: Key,
    label: SharedString,
    presence: Option<PresenceRow>,
    motion: PresenceMotion,
    look: Look,
}

component!(LabelRow);

impl LabelRow {
    #[track_caller]
    fn new() -> Self {
        Self {
            key: Key::here(),
            label: SharedString::default(),
            presence: None,
            motion: SWAP_VARIANTS,
            look: Look::new(),
        }
    }

    fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }

    fn presence(mut self, presence: PresenceRow) -> Self {
        self.presence = Some(presence);
        self
    }

    fn motion(mut self, motion: PresenceMotion) -> Self {
        self.motion = motion;
        self
    }

    fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for LabelRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let row = self.presence.expect("a label row has a presence");
        let presence = use_row_presence(window, cx, row, self.motion);
        let look = Look::new().whitespace_nowrap();
        div()
            .look(cn([look, self.look, presence.look()]))
            .child(self.label)
            .carried(presence)
    }
}

pub struct SubmitButton {
    key: Key,
    label: SharedString,
    working_label: SharedString,
    is_working: bool,
    disabled: bool,
    look: Look,
}

component!(SubmitButton);
ndekoui_gpui::default_new!(SubmitButton);

impl SubmitButton {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            label: SharedString::default(),
            working_label: SharedString::default(),
            is_working: false,
            disabled: false,
            look: Look::new(),
        }
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }

    pub fn working_label(mut self, working_label: impl Into<SharedString>) -> Self {
        self.working_label = working_label.into();
        self
    }

    pub fn is_working(mut self, is_working: bool) -> Self {
        self.is_working = is_working;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for SubmitButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let is_working = self.is_working;
        let is_blocked = is_working || self.disabled;
        let should_reduce_motion = prefers_reduced_motion(cx);
        let motion = swap_variants_of(should_reduce_motion);
        let mut shown_label = self.label;
        if is_working {
            shown_label = self.working_label;
        }
        let spinners = spinners_of(is_working);
        let spinner_list = use_presence_list(
            window,
            cx,
            &spinners,
            key_of_spinner,
            PresenceMode::PopLayout,
        );
        let spinner_rows = spinner_list.rows().into_iter().map(|row| {
            SpinnerRow::new()
                .key(row.key)
                .presence(row.presence)
                .motion(motion)
        });
        let label_list = use_swap(window, cx, &shown_label, SharedString::clone);
        let label_rows = label_list.rows().into_iter().map(|row| {
            LabelRow::new()
                .key(row.key)
                .label(row.item)
                .presence(row.presence)
                .motion(motion)
        });
        let content_look = Look::new().relative().flex().items_center().gap_2();
        let content = AnimatedSize::new()
            .r#as(AnimatedSizeAs::Span)
            .axis(SizeAxis::Width)
            .content_look(content_look)
            .children(spinner_rows)
            .children(label_rows);
        let mut look = Look::new().w_full();
        if is_working {
            look = look.disabled(|look| look.opacity(1.0));
        }
        Button::new()
            .r#type("submit")
            .size(ButtonSize::Lg)
            .disabled(is_blocked)
            .focusable_when_disabled(true)
            .look(cn([look, self.look]))
            .child(content)
    }
}

pub struct SwapLabel {
    key: Key,
    text: SharedString,
}

component!(SwapLabel);
ndekoui_gpui::default_new!(SwapLabel);

impl SwapLabel {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            text: SharedString::default(),
        }
    }

    pub fn text(mut self, text: impl Into<SharedString>) -> Self {
        self.text = text.into();
        self
    }
}

impl RenderOnce for SwapLabel {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let should_reduce_motion = prefers_reduced_motion(cx);
        let motion = swap_variants_of(should_reduce_motion);
        let list = use_swap(window, cx, &self.text, SharedString::clone);
        let rows = list.rows().into_iter().map(|row| {
            LabelRow::new()
                .key(row.key)
                .label(row.item)
                .presence(row.presence)
                .motion(motion)
                .look(Look::new().tabular())
        });
        AnimatedSize::new()
            .r#as(AnimatedSizeAs::Span)
            .axis(SizeAxis::Width)
            .content_look(Look::new().relative().flex())
            .children(rows)
    }
}

fn stop(timer: CopyValue<Option<Task>>) {
    let running = timer.write().take();
    if let Some(task) = running {
        task.cancel();
    }
}

/// Counts down to zero, one each second, from the number written in the signal.
#[track_caller]
pub fn use_countdown(window: &mut Window, cx: &mut App) -> Signal<u32> {
    let seconds = use_signal(window, cx, || 0_u32);
    let timer = use_hook(window, cx, || CopyValue::new(None::<Task>));
    use_effect(window, cx, move || {
        stop(timer);
        let current = seconds.get();
        if current == 0 {
            return;
        }
        let tick = spawn(async move {
            wait_ms(1000).await;
            seconds.set(current - 1);
        });
        timer.set(Some(tick));
    });
    use_drop(window, cx, move || stop(timer));
    seconds
}

pub fn clock_of(total_seconds: u32) -> String {
    let minutes = total_seconds / 60;
    let seconds = total_seconds % 60;
    format!("{minutes}:{seconds:02}")
}
