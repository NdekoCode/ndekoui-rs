use gpui::{Empty, FocusHandle, Role};
use ndekoui_gpui::drawing::{Drawing, RenderRoots, Roots, roots};
use ndekoui_gpui::effect::{on_cleanup, start_timeout, use_cleanup_effect};
use ndekoui_gpui::icons::LoaderCircleIcon;
use ndekoui_gpui::motion::{
    CubicBezier, Length, PresenceMode, PresenceMotion, PresenceRow, Target, Transition,
    use_presence, use_presence_list, use_row_presence, use_swap,
};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::{control, html, paint};

use crate::components::ui::animated_size::{AnimatedSize, AnimatedSizeAs, SizeAxis};
use crate::components::ui::button::{Button, ButtonSize};
use crate::components::ui::field::{ErrorMatch, FieldError};

const PRODUCT_NAME: &str = "Tidewell";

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

fn card_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .rounded(theme().radius_xl)
        .p_6()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
        .sm(|look| look.p_7())
        .dark(|look| look.bg(theme().foreground.opacity(0.03)))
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

struct BrandMark {
    key: Key,
}

component!(BrandMark);

impl BrandMark {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for BrandMark {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        paint::vector(24.0, 24.0)
            .look(Look::new().size_6().flex_shrink_0())
            .data("aria-hidden", true)
            .shape(paint::rect(0.0, 0.0, 24.0, 24.0, 6.0).look(Look::new().fill(theme().primary)))
            .shape(
                paint::path("M5 10q1.75-2.6 3.5 0t3.5 0 3.5 0 3.5 0")
                    .look(cn([
                        Look::new().stroke_width(px(1.8)),
                        Look::new().stroke(white()),
                    ]))
                    .attribute("fill", "none")
                    .attribute("stroke-opacity", "0.7")
                    .attribute("stroke-linecap", "round"),
            )
            .shape(
                paint::path("M5 15.5q1.75-2.6 3.5 0t3.5 0 3.5 0 3.5 0")
                    .look(cn([
                        Look::new().stroke_width(px(1.8)),
                        Look::new().stroke(white()),
                    ]))
                    .attribute("fill", "none")
                    .attribute("stroke-linecap", "round"),
            )
    }
}

pub struct AuthFrame {
    key: Key,
    footer: &'static str,
    children: Vec<AnyElement>,
}

component!(AuthFrame);
ndekoui_gpui::default_new!(AuthFrame);

#[allow(dead_code)]
impl AuthFrame {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            footer: "",
            children: Vec::new(),
        }
    }

    pub fn footer(mut self, footer: &'static str) -> Self {
        self.footer = footer;
        self
    }
}

impl ParentElement for AuthFrame {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for AuthFrame {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            footer, children, ..
        } = self;

        div()
            .look(
                Look::new()
                    .bg(theme().sidebar)
                    .text_color(theme().foreground)
                    .flex()
                    .min_h(vh(100.0))
                    .w_full()
                    .flex_col(),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .h(rems(3.5))
                            .flex_shrink_0()
                            .items_center()
                            .gap_2()
                            .px_4()
                            .sm(|look| look.px_6()),
                    )
                    .child(BrandMark::new())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_sm()
                                    .line_height(rems(1.25))
                                    .font_weight(FontWeight::SEMIBOLD),
                            )
                            .child(PRODUCT_NAME),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .flex_1()
                            .flex_col()
                            .items_center()
                            .px_4()
                            .pt_4()
                            .pb_16()
                            .sm(|look| look.justify_center().pt_0()),
                    )
                    .role(Role::Main)
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .w_full()
                                    .max_w(rems(25.0))
                                    .flex_col()
                                    .gap_4(),
                            )
                            .child(
                                div().look(card_look()).child(
                                    AnimatedSize::new()
                                        .content_look(Look::new().relative())
                                        .children(children),
                                ),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .px_2()
                                            .text_center()
                                            .text_xs()
                                            .line_height(rems(1.0))
                                            .balance(),
                                    )
                                    .child(footer),
                            ),
                    ),
            )
    }
}

#[derive(Clone, PartialEq)]
struct StepContent {
    key: &'static str,
    element: Drawing,
}

fn key_of_content(content: &StepContent) -> &'static str {
    content.key
}

struct StepRow {
    key: Key,
    content: StepContent,
    presence: PresenceRow,
    motion: PresenceMotion,
}

component!(StepRow);

impl StepRow {
    #[track_caller]
    pub fn new(content: StepContent, presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            content,
            presence,
            motion,
        }
    }
}

impl RenderOnce for StepRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            content,
            presence,
            motion,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        div()
            .look(cn([Look::new().flex().flex_col().gap_6(), presence.look()]))
            .child(content.element)
            .carried(presence)
    }
}

pub struct StepSwap {
    key: Key,
    step_key: &'static str,
    content: Drawing,
}

roots!(StepSwap);
ndekoui_gpui::default_new!(StepSwap);

#[allow(dead_code)]
impl StepSwap {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            step_key: "",
            content: Drawing::default(),
        }
    }

    pub fn step_key(mut self, step_key: &'static str) -> Self {
        self.step_key = step_key;
        self
    }

    pub fn content(mut self, content: impl Into<Drawing>) -> Self {
        self.content = content.into();
        self
    }
}

impl RenderRoots for StepSwap {
    fn render_roots(self, window: &mut Window, cx: &mut App) -> Roots {
        let Self {
            step_key, content, ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let motion = step_variants_of(should_reduce_motion());
        let content = StepContent {
            key: step_key,
            element: content,
        };
        let list = use_swap(window, cx, &content, key_of_content);
        let rows = list.rows();
        Roots::new().children(
            rows.into_iter()
                .map(|row| StepRow::new(row.item, row.presence, motion).key(row.key)),
        )
    }
}

pub struct MarkTile {
    key: Key,
    children: Vec<AnyElement>,
}

component!(MarkTile);
ndekoui_gpui::default_new!(MarkTile);

#[allow(dead_code)]
impl MarkTile {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            children: Vec::new(),
        }
    }
}

impl ParentElement for MarkTile {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for MarkTile {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { children, .. } = self;

        div()
            .look(
                Look::new()
                    .keycap_3d()
                    .text_color(theme().muted_foreground)
                    .flex()
                    .size_10()
                    .items_center()
                    .justify_center()
                    .rounded(theme().radius_lg),
            )
            .children(children)
    }
}

fn focus_mounted(event: FocusHandle) {
    spawn(async move {
        control::focus(&event);
    });
}

pub struct CardHead {
    key: Key,
    mark: AnyElement,
    title: &'static str,
    auto_focus_title: bool,
    children: Vec<AnyElement>,
}

component!(CardHead);
ndekoui_gpui::default_new!(CardHead);

#[allow(dead_code)]
impl CardHead {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            mark: Empty.into_any_element(),
            title: "",
            auto_focus_title: false,
            children: Vec::new(),
        }
    }

    pub fn mark(mut self, mark: impl IntoElement) -> Self {
        self.mark = mark.into_any_element();
        self
    }

    pub fn title(mut self, title: &'static str) -> Self {
        self.title = title;
        self
    }

    pub fn auto_focus_title(mut self, auto_focus_title: bool) -> Self {
        self.auto_focus_title = auto_focus_title;
        self
    }
}

impl ParentElement for CardHead {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for CardHead {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            mark,
            title,
            auto_focus_title,
            children,
            ..
        } = self;

        let mount_title = move |event: FocusHandle| {
            if auto_focus_title {
                focus_mounted(event);
            }
        };
        div()
            .look(Look::new().flex().flex_col().gap_4())
            .child(mark)
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_1p5())
                    .child(
                        html::tag()
                            .look(
                                Look::new()
                                    .text_xl()
                                    .line_height(rems(1.75))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .balance(),
                            )
                            .tabindex(-1)
                            .on_mounted(mount_title)
                            .child(title),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_size(px(13.0)),
                            )
                            .children(children),
                    ),
            )
    }
}

pub struct ErrorPresence {
    key: Key,
    error: Option<String>,
}

component!(ErrorPresence);
ndekoui_gpui::default_new!(ErrorPresence);

#[allow(dead_code)]
impl ErrorPresence {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            error: None,
        }
    }

    pub fn error(mut self, error: impl Into<String>) -> Self {
        self.error = Some(error.into());
        self
    }
}

impl RenderOnce for ErrorPresence {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { error, .. } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let motion = error_variants_of(should_reduce_motion());
        let has_error = error.is_some();
        let presence = use_presence(window, cx, has_error, motion);
        let kept_error = use_hook(window, cx, || CopyValue::new(String::new()));
        if let Some(text) = error {
            kept_error.set(text);
        }
        let shown_error = kept_error.cloned();
        if presence.is_mounted() {
            div()
                .look(cn([Look::new().overflow_hidden(), presence.look()]))
                .child(
                    FieldError::new()
                        .look(Look::new().pt_1p5())
                        .matching(ErrorMatch::Always)
                        .child(shown_error),
                )
                .carried(presence)
                .into_any_element()
        } else {
            Empty.into_any_element()
        }
    }
}

fn spinners_of(is_working: bool) -> Vec<&'static str> {
    if is_working {
        return vec!["spinner"];
    }
    Vec::new()
}

fn working_label_of(is_working: bool, label: &'static str, working_label: &'static str) -> String {
    if is_working {
        return working_label.to_string();
    }
    label.to_string()
}

struct SpinnerRow {
    key: Key,
    presence: PresenceRow,
    motion: PresenceMotion,
}

component!(SpinnerRow);

impl SpinnerRow {
    #[track_caller]
    pub fn new(presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            presence,
            motion,
        }
    }
}

impl RenderOnce for SpinnerRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            presence, motion, ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        div()
            .look(cn([Look::new().flex(), presence.look()]))
            .child(LoaderCircleIcon::new().look(Look::new().animate(Animation::Spin)))
            .carried(presence)
    }
}

struct LabelRow {
    key: Key,
    label: String,
    presence: PresenceRow,
    motion: PresenceMotion,
    look: Option<Look>,
}

component!(LabelRow);

impl LabelRow {
    #[track_caller]
    pub fn new(presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            label: String::new(),
            presence,
            motion,
            look: None,
        }
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = Some(look);
        self
    }
}

impl RenderOnce for LabelRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            label,
            presence,
            motion,
            look,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        div()
            .look(cn([look.unwrap_or_default(), presence.look()]))
            .child(label)
            .carried(presence)
    }
}

pub struct SubmitButton {
    key: Key,
    label: &'static str,
    working_label: &'static str,
    is_working: bool,
}

component!(SubmitButton);
ndekoui_gpui::default_new!(SubmitButton);

#[allow(dead_code)]
impl SubmitButton {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            label: "",
            working_label: "",
            is_working: false,
        }
    }

    pub fn label(mut self, label: &'static str) -> Self {
        self.label = label;
        self
    }

    pub fn working_label(mut self, working_label: &'static str) -> Self {
        self.working_label = working_label;
        self
    }

    pub fn is_working(mut self, is_working: bool) -> Self {
        self.is_working = is_working;
        self
    }
}

impl RenderOnce for SubmitButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            label,
            working_label,
            is_working,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let variants = swap_variants_of(should_reduce_motion());
        let spinners = spinners_of(is_working);
        let shown_label = working_label_of(is_working, label, working_label);
        let spinner_list = use_presence_list(
            window,
            cx,
            &spinners,
            |spinner: &&'static str| *spinner,
            PresenceMode::PopLayout,
        );
        let spinner_rows = spinner_list.rows();
        let label_list = use_swap(window, cx, &shown_label, String::clone);
        let label_rows = label_list.rows();
        Button::new()
            .look(
                Look::new()
                    .w_full()
                    .when_data("disabled", |look| look.opacity(1.0))
                    .sm(|look| look.w_auto()),
            )
            .r#type("submit")
            .size(ButtonSize::Lg)
            .disabled(is_working)
            .focusable_when_disabled(true)
            .child(
                AnimatedSize::new()
                    .r#as(AnimatedSizeAs::Span)
                    .axis(SizeAxis::Width)
                    .content_look(Look::new().relative().flex().items_center().gap_2())
                    .children(
                        spinner_rows
                            .into_iter()
                            .map(|row| SpinnerRow::new(row.presence, variants).key(row.key)),
                    )
                    .children(label_rows.into_iter().map(|row| {
                        LabelRow::new(row.presence, variants)
                            .key(row.key.to_string())
                            .label(row.item.to_string())
                    })),
            )
    }
}

pub struct SwapLabel {
    key: Key,
    text: String,
}

component!(SwapLabel);
ndekoui_gpui::default_new!(SwapLabel);

#[allow(dead_code)]
impl SwapLabel {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            text: String::new(),
        }
    }

    pub fn text(mut self, text: impl Into<String>) -> Self {
        self.text = text.into();
        self
    }
}

impl RenderOnce for SwapLabel {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { text, .. } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let variants = swap_variants_of(should_reduce_motion());
        let list = use_swap(window, cx, &text, String::clone);
        let rows = list.rows();
        AnimatedSize::new()
            .r#as(AnimatedSizeAs::Span)
            .axis(SizeAxis::Width)
            .content_look(Look::new().relative().flex())
            .children(rows.into_iter().map(|row| {
                LabelRow::new(row.presence, variants)
                    .key(row.key.to_string())
                    .look(Look::new().tabular())
                    .label(row.item.to_string())
            }))
    }
}

#[track_caller]
pub fn use_countdown(window: &mut Window, cx: &mut App) -> Signal<u32> {
    let seconds = use_signal(window, cx, || 0_u32);
    use_cleanup_effect(window, cx, {
        let seconds = seconds.clone();
        move || {
            let current = seconds();
            if current == 0 {
                return;
            }
            let tick = {
                let seconds = seconds.clone();
                move || seconds.set(current - 1)
            };
            let timer = start_timeout(tick, 1000);
            on_cleanup(move || timer.clear());
        }
    });
    seconds
}

pub fn clock_of(total_seconds: u32) -> String {
    let minutes = total_seconds / 60;
    let seconds = total_seconds % 60;
    format!("{minutes}:{seconds:02}")
}
