use gpui::{Empty, Role};
use ndekoui_gpui::effect::{on_cleanup, start_timeout, use_cleanup_effect};
use ndekoui_gpui::icons::{CircleCheckIcon, InfoIcon, TriangleAlertIcon};
use ndekoui_gpui::prelude::*;

use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::morph_button::MorphState;
use crate::components::ui::status_orb::{StatusOrb, StatusOrbTone};

pub fn surface_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .rounded(theme().radius_xl)
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
        .dark(|look| look.bg(theme().foreground.opacity(0.03)))
}

pub fn link_row_look() -> Look {
    Look::new()
        .flex()
        .w_full()
        .min_w_0()
        .cursor_pointer()
        .items_center()
        .gap_3()
        .rounded(theme().radius_lg)
        .px_2p5()
        .py_2()
        .text_left()
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| look.bg(theme().foreground.opacity(0.04)))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .disabled(|look| look.pointer_events_none().opacity(0.5))
}

fn picked_row_look() -> Look {
    Look::new().bg(theme().foreground.opacity(0.05))
}

pub fn inset_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.03))
        .rounded(theme().radius_lg)
        .p_3()
}

fn panel_look() -> Look {
    Look::new().w_full().min_w_0().max_w(rems(28.0))
}

fn panel_body_look() -> Look {
    Look::new().flex().flex_col().gap_4().p_6()
}

fn result_look() -> Look {
    Look::new()
        .flex()
        .flex_col()
        .items_center()
        .gap_3()
        .py_4()
        .text_center()
        .transition(Moves::OPACITY | Moves::MOVE, 200, Curve::OutStrong)
        .starting(|look| look.translate_y(rems(0.25)).opacity(0.0))
}

fn callout_look() -> Look {
    Look::new()
        .flex()
        .gap_2p5()
        .rounded(theme().radius_lg)
        .p_3()
        .text_size(px(13.0))
        .svg_look(|look| look.mt_0p5().size_4().flex_shrink_0())
}

fn empty_look() -> Look {
    Look::new()
        .flex()
        .flex_col()
        .items_center()
        .gap_2()
        .px_4()
        .py_8()
        .text_center()
        .transition(Moves::OPACITY, 200, Curve::Default)
        .starting(|look| look.opacity(0.0))
}

fn empty_tile_look() -> Look {
    Look::new()
        .keycap_3d()
        .text_color(theme().muted_foreground)
        .flex()
        .size_10()
        .items_center()
        .justify_center()
        .rounded(theme().radius_lg)
        .svg_look(|look| look.size_5())
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CalloutTone {
    #[default]
    Info,
    Warning,
    Danger,
    Success,
}

impl CalloutTone {
    fn look(self) -> Look {
        match self {
            Self::Info => Look::new()
                .bg(theme().foreground.opacity(0.04))
                .text_color(theme().muted_foreground),
            Self::Warning => Look::new()
                .bg(theme().warning.opacity(0.1))
                .text_color(theme().warning_foreground),
            Self::Danger => Look::new()
                .bg(theme().destructive.opacity(0.1))
                .text_color(theme().destructive_ink),
            Self::Success => Look::new()
                .bg(theme().success.opacity(0.1))
                .text_color(theme().success_foreground),
        }
    }
}

pub fn picked_row_of(is_picked: bool) -> Look {
    if is_picked {
        return cn([link_row_look(), picked_row_look()]);
    }
    link_row_look()
}

pub fn morph_state_of(is_busy: bool) -> MorphState {
    if is_busy {
        return MorphState::Busy;
    }
    MorphState::Idle
}

pub fn orb_tone_of(is_good: bool) -> StatusOrbTone {
    if is_good {
        return StatusOrbTone::Success;
    }
    StatusOrbTone::Error
}

#[track_caller]
pub fn use_work(
    window: &mut Window,
    cx: &mut App,
    is_working: Signal<bool>,
    delay_ms: u64,
    on_done: impl FnOnce() + Clone + 'static,
) {
    use_cleanup_effect(window, cx, move || {
        if !is_working() {
            return;
        }
        let done = on_done.clone();
        let finish = {
            let is_working = is_working.clone();
            move || {
                is_working.set(false);
                done();
            }
        };
        let timer = start_timeout(finish, delay_ms);
        on_cleanup(move || timer.clear());
    });
}

pub struct Panel {
    key: Key,
    title: String,
    hint: Option<String>,
    action: Option<AnyElement>,
    look: Option<Look>,
    children: Vec<AnyElement>,
}

component!(Panel);
ndekoui_gpui::default_new!(Panel);

#[allow(dead_code)]
impl Panel {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            title: String::new(),
            hint: None,
            action: None,
            look: None,
            children: Vec::new(),
        }
    }

    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = title.into();
        self
    }

    pub fn hint(mut self, hint: impl Into<String>) -> Self {
        self.hint = Some(hint.into());
        self
    }

    pub fn action(mut self, action: impl IntoElement) -> Self {
        self.action = Some(action.into_any_element());
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = Some(look);
        self
    }
}

impl ParentElement for Panel {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Panel {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            title,
            hint,
            action,
            look,
            children,
            ..
        } = self;

        let caller_looks = look.unwrap_or_default();
        let looks = cn([surface_look(), panel_look(), caller_looks]);
        div()
            .look(looks)
            .role(Role::Region)
            .aria_label(title.clone())
            .child(
                AnimatedSize::new()
                    .content_look(panel_body_look())
                    .child(
                        div()
                            .look(Look::new().flex().items_start().justify_between().gap_3())
                            .child(
                                div()
                                    .look(Look::new().flex().min_w_0().flex_col().gap_0p5())
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_sm()
                                                    .line_height(rems(1.25))
                                                    .font_weight(FontWeight::MEDIUM)
                                                    .balance(),
                                            )
                                            .child(title),
                                    )
                                    .when_some(hint, |parent, hint| {
                                        parent.child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .text_color(theme().muted_foreground)
                                                        .text_xs()
                                                        .line_height(rems(1.0)),
                                                )
                                                .child(hint),
                                        )
                                    }),
                            )
                            .children(action),
                    )
                    .children(children),
            )
    }
}

pub struct DetailRow {
    key: Key,
    label: String,
    children: Vec<AnyElement>,
}

component!(DetailRow);
ndekoui_gpui::default_new!(DetailRow);

#[allow(dead_code)]
impl DetailRow {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            label: String::new(),
            children: Vec::new(),
        }
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }
}

impl ParentElement for DetailRow {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for DetailRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            label, children, ..
        } = self;

        div()
            .look(
                Look::new()
                    .flex()
                    .items_baseline()
                    .justify_between()
                    .gap_4()
                    .text_size(px(13.0)),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .flex_shrink_0(),
                    )
                    .child(label),
            )
            .child(
                div()
                    .look(Look::new().min_w_0().text_right().tabular())
                    .children(children),
            )
    }
}

fn callout_icon(tone: CalloutTone) -> AnyElement {
    match tone {
        CalloutTone::Info => InfoIcon::new().into_any_element(),
        CalloutTone::Success => CircleCheckIcon::new().into_any_element(),
        CalloutTone::Warning | CalloutTone::Danger => TriangleAlertIcon::new().into_any_element(),
    }
}

pub struct Callout {
    key: Key,
    tone: CalloutTone,
    children: Vec<AnyElement>,
}

component!(Callout);
ndekoui_gpui::default_new!(Callout);

#[allow(dead_code)]
impl Callout {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            tone: Default::default(),
            children: Vec::new(),
        }
    }

    pub fn tone(mut self, tone: CalloutTone) -> Self {
        self.tone = tone;
        self
    }
}

impl ParentElement for Callout {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Callout {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { tone, children, .. } = self;

        let looks = cn([callout_look(), tone.look()]);
        div()
            .look(looks)
            .role(Role::Note)
            .child(callout_icon(tone))
            .child(div().look(Look::new().min_w_0()).children(children))
    }
}

pub struct EmptyNote {
    key: Key,
    icon: AnyElement,
    title: String,
    hint: String,
    children: Vec<AnyElement>,
}

component!(EmptyNote);
ndekoui_gpui::default_new!(EmptyNote);

#[allow(dead_code)]
impl EmptyNote {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            icon: Empty.into_any_element(),
            title: String::new(),
            hint: String::new(),
            children: Vec::new(),
        }
    }

    pub fn icon(mut self, icon: impl IntoElement) -> Self {
        self.icon = icon.into_any_element();
        self
    }

    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = title.into();
        self
    }

    pub fn hint(mut self, hint: impl Into<String>) -> Self {
        self.hint = hint.into();
        self
    }
}

impl ParentElement for EmptyNote {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for EmptyNote {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            icon,
            title,
            hint,
            children,
            ..
        } = self;

        div()
            .look(empty_look())
            .child(
                div()
                    .look(empty_tile_look())
                    .data("aria-hidden", true)
                    .child(icon),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_size(px(13.0))
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .child(title),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child(hint),
            )
            .children(children)
    }
}

pub struct Outcome {
    key: Key,
    tone: StatusOrbTone,
    title: String,
    text: String,
    children: Vec<AnyElement>,
}

component!(Outcome);

#[allow(dead_code)]
impl Outcome {
    #[track_caller]
    pub fn new(tone: StatusOrbTone) -> Self {
        Self {
            key: Key::here(),
            tone,
            title: String::new(),
            text: String::new(),
            children: Vec::new(),
        }
    }

    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = title.into();
        self
    }

    pub fn text(mut self, text: impl Into<String>) -> Self {
        self.text = text.into();
        self
    }
}

impl ParentElement for Outcome {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Outcome {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            tone,
            title,
            text,
            children,
            ..
        } = self;

        div()
            .look(result_look())
            .role(Role::Status)
            .child(StatusOrb::new().tone(tone))
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_1())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_sm()
                                    .line_height(rems(1.25))
                                    .font_weight(FontWeight::MEDIUM)
                                    .balance(),
                            )
                            .child(title),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_size(px(13.0)),
                            )
                            .child(text),
                    ),
            )
            .children(children)
    }
}

pub struct Illustrative {
    key: Key,
    text: String,
}

component!(Illustrative);
ndekoui_gpui::default_new!(Illustrative);

#[allow(dead_code)]
impl Illustrative {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            text: "Illustrative prices".to_string(),
        }
    }

    pub fn text(mut self, text: impl Into<String>) -> Self {
        self.text = text.into();
        self
    }
}

impl RenderOnce for Illustrative {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { text, .. } = self;

        div()
            .look(
                Look::new()
                    .text_color(theme().muted_foreground)
                    .text_xs()
                    .line_height(rems(1.0)),
            )
            .child(text)
    }
}
