#![allow(dead_code, reason = "a screen uses only some of the parts")]

use gpui::{FocusHandle, Role};
use ndekoui_gpui::control;
use ndekoui_gpui::effect::{on_cleanup, start_interval, start_timeout, use_cleanup_effect};
use ndekoui_gpui::prelude::*;

use crate::components::ui::progress::Progress;

fn card_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .flex()
        .w_full()
        .min_w_0()
        .flex_col()
        .gap_4()
        .rounded(theme().radius_xl)
        .p_4()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
        .sm(|look| look.p_5())
}

fn head_look() -> Look {
    Look::new()
        .flex()
        .flex_wrap()
        .items_start()
        .justify_between()
        .gap_x_4()
        .gap_y_2()
}

fn note_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .text_xs()
        .line_height(rems(1.0))
}

pub fn well_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.03))
        .rounded(theme().radius_lg)
}

pub fn hint_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .text_xs()
        .line_height(rems(1.0))
}

pub fn enter_look() -> Look {
    Look::new()
        .transition(Moves::OPACITY | Moves::MOVE, 200, Curve::OutStrong)
        .motion_reduce(|look| look.translate_y(px(0.0)).transition_moves(Moves::OPACITY))
        .starting(|look| look.translate_y(rems(0.25)).opacity(0.0))
}

pub fn pick_look() -> Look {
    Look::new()
        .rounded(theme().radius_md)
        .text_left()
        .transition(
            Moves::COLORS | Moves::OPACITY | Moves::MOVE,
            150,
            Curve::Default,
        )
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .active(|look| look.scale(0.99))
        .motion_reduce(|look| look.active(|look| look.scale(1.0)))
}

pub struct PanelCard {
    key: Key,
    title: String,
    hint: Option<String>,
    note: Option<String>,
    look: Option<Look>,
    action: Option<AnyElement>,
    children: Vec<AnyElement>,
}

component!(PanelCard);
ndekoui_gpui::default_new!(PanelCard);

#[allow(dead_code)]
impl PanelCard {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            title: String::new(),
            hint: None,
            note: None,
            look: None,
            action: None,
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

    pub fn note(mut self, note: impl Into<String>) -> Self {
        self.note = Some(note.into());
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = Some(look);
        self
    }

    pub fn action(mut self, action: impl IntoElement) -> Self {
        self.action = Some(action.into_any_element());
        self
    }
}

impl ParentElement for PanelCard {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for PanelCard {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            title,
            hint,
            note,
            look,
            action,
            children,
            ..
        } = self;

        let extra = look.unwrap_or_default();
        let card = cn([card_look(), extra]);
        div()
            .look(card)
            .role(Role::Region)
            .aria_label(title.clone())
            .child(
                div()
                    .look(head_look())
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
                                parent.child(div().look(note_look()).child(hint))
                            }),
                    )
                    .children(action),
            )
            .children(children)
            .when_some(note, |parent, note| {
                parent.child(div().look(note_look()).child(note))
            })
    }
}

pub struct Meter {
    key: Key,
    value: f64,
    label: String,
    look: Option<Look>,
}

component!(Meter);
ndekoui_gpui::default_new!(Meter);

#[allow(dead_code)]
impl Meter {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            value: 0.0,
            label: String::new(),
            look: None,
        }
    }

    pub fn value(mut self, value: f64) -> Self {
        self.value = value;
        self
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

impl RenderOnce for Meter {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            value, label, look, ..
        } = self;

        Progress::new()
            .look(look.unwrap_or_default())
            .value(value)
            .aria_label(label)
    }
}

#[track_caller]
pub fn use_steps(
    window: &mut Window,
    cx: &mut App,
    is_running: Signal<bool>,
    step_ms: u64,
    on_step: impl FnMut() + Copy + 'static,
) {
    use_cleanup_effect(window, cx, move || {
        if !is_running() {
            return;
        }
        let timer = start_interval(on_step, step_ms);
        on_cleanup(move || timer.clear());
    });
}

#[track_caller]
pub fn use_delay(
    window: &mut Window,
    cx: &mut App,
    is_waiting: Signal<bool>,
    delay_ms: u64,
    on_end: impl FnMut() + Copy + 'static,
) {
    use_cleanup_effect(window, cx, move || {
        if !is_waiting() {
            return;
        }
        let timer = start_timeout(on_end, delay_ms);
        on_cleanup(move || timer.clear());
    });
}

pub fn focus_on_mount(event: FocusHandle) {
    let node = event;
    spawn(async move {
        control::focus(&node);
    });
}
