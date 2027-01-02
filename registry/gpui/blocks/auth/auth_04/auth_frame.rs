use gpui::{Empty, Role};
use ndekoui_gpui::drawing::{Drawing, RenderRoots, Roots, roots};
use ndekoui_gpui::motion::{
    Length, PresenceMotion, PresenceRow, Target, Transition, use_presence, use_row_presence,
    use_swap,
};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::{html, paint};

use crate::components::lib::motion_presets::EASE_OUT_STRONG;
use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::field::{ErrorMatch, FieldError};

use super::data::PRODUCT_NAME;

const STEP_IN: Transition = Transition::tween(0.2, EASE_OUT_STRONG);

const STEP_OUT: Transition = Transition::tween(0.15, EASE_OUT_STRONG);

const STEP_HIDDEN: Target = Target {
    opacity: Some(0.0),
    scale: Some(0.98),
    blur: Some(2.0),
    ..Target::NONE
};

const STEP_SHOWN: Target = Target {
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
    animate: STEP_SHOWN,
    exit: STEP_HIDDEN,
    transition: STEP_IN,
    delay: 0.0,
    exit_transition: STEP_OUT,
    exit_delay: 0.0,
};

const PROBLEM_VARIANTS: PresenceMotion = PresenceMotion {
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
        .p_5()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
        .at_container(px(448.0), |look| look.p_7())
        .dark(|look| look.bg(theme().foreground.opacity(0.03)))
}

fn step_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    STEP_VARIANTS
}

fn problem_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    PROBLEM_VARIANTS
}

struct ProductMark {
    key: Key,
}

component!(ProductMark);

impl ProductMark {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for ProductMark {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        paint::vector(24.0, 24.0)
            .look(Look::new().size_6().flex_shrink_0())
            .data("aria-hidden", true)
            .shape(paint::rect(0.0, 0.0, 24.0, 24.0, 6.0).look(Look::new().fill(theme().primary)))
            .shape(
                paint::path("M5 10q1.75-2.6 3.5 0t3.5 0 3.5 0 3.5 0")
                    .look(cn([
                        Look::new().stroke_width(px(1.8)),
                        Look::new().stroke(theme().primary_foreground),
                    ]))
                    .attribute("fill", "none")
                    .attribute("stroke-opacity", "0.7")
                    .attribute("stroke-linecap", "round"),
            )
            .shape(
                paint::path("M5 15.5q1.75-2.6 3.5 0t3.5 0 3.5 0 3.5 0")
                    .look(cn([
                        Look::new().stroke_width(px(1.8)),
                        Look::new().stroke(theme().primary_foreground),
                    ]))
                    .attribute("fill", "none")
                    .attribute("stroke-linecap", "round"),
            )
    }
}

pub struct AuthFrame {
    key: Key,
    probes: Vec<AnyElement>,
    aside: AnyElement,
    footer: &'static str,
    announcer: AnyElement,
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
            probes: Vec::new(),
            aside: Empty.into_any_element(),
            footer: "",
            announcer: Empty.into_any_element(),
            children: Vec::new(),
        }
    }

    /// What measures or watches the element for its caller.
    pub fn probe(mut self, probe: impl IntoElement) -> Self {
        self.probes.push(probe.into_any_element());
        self
    }

    pub fn aside(mut self, aside: impl IntoElement) -> Self {
        self.aside = aside.into_any_element();
        self
    }

    pub fn footer(mut self, footer: &'static str) -> Self {
        self.footer = footer;
        self
    }

    pub fn announcer(mut self, announcer: impl IntoElement) -> Self {
        self.announcer = announcer.into_any_element();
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
            probes,
            aside,
            footer,
            announcer,
            children,
            ..
        } = self;

        html::tag()
            .look(
                Look::new()
                    .bg(theme().sidebar)
                    .text_color(theme().foreground)
                    .container()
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
                            .at_container(px(576.0), |look| look.px_6()),
                    )
                    .child(ProductMark::new())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_sm()
                                    .line_height(rems(1.25))
                                    .font_weight(FontWeight::SEMIBOLD),
                            )
                            .child(PRODUCT_NAME),
                    )
                    .child(
                        div()
                            .look(Look::new().ml_auto().flex().items_center())
                            .child(aside),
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
                            .at_container(px(576.0), |look| look.justify_center().pt_0()),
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
            .child(announcer)
            .children(probes)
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

pub struct CardHead {
    key: Key,
    mark: AnyElement,
    title: String,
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
            title: String::new(),
            children: Vec::new(),
        }
    }

    pub fn mark(mut self, mark: impl IntoElement) -> Self {
        self.mark = mark.into_any_element();
        self
    }

    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = title.into();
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
            children,
            ..
        } = self;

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
                            .data("step-heading", true)
                            .tabindex(-1)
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

pub struct FieldProblem {
    key: Key,
    problem: Option<String>,
}

component!(FieldProblem);
ndekoui_gpui::default_new!(FieldProblem);

#[allow(dead_code)]
impl FieldProblem {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            problem: None,
        }
    }

    pub fn problem(mut self, problem: impl Into<String>) -> Self {
        self.problem = Some(problem.into());
        self
    }
}

impl RenderOnce for FieldProblem {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { problem, .. } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let motion = problem_variants_of(should_reduce_motion());
        let has_problem = problem.is_some();
        let presence = use_presence(window, cx, has_problem, motion);
        let kept_problem = use_hook(window, cx, || CopyValue::new(String::new()));
        if let Some(text) = problem {
            kept_problem.set(text);
        }
        let shown_problem = kept_problem.cloned();
        if presence.is_mounted() {
            div()
                .look(cn([Look::new().overflow_hidden(), presence.look()]))
                .child(
                    FieldError::new()
                        .look(Look::new().pt_1p5())
                        .matching(ErrorMatch::Always)
                        .child(shown_problem),
                )
                .carried(presence)
                .into_any_element()
        } else {
            Empty.into_any_element()
        }
    }
}
