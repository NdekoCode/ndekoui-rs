use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

use crate::components::lib::demonstration::pressed_quiet_of;

fn toggle_look() -> Look {
    Look::new()
        .flex()
        .h_7()
        .cursor_pointer()
        .items_center()
        .gap_2()
        .rounded(theme().radius_md)
        .px_1p5()
        .text_xs()
        .line_height(rems(1.0))
        .hover(|look| look.bg(theme().foreground.opacity(0.05)))
        .focus_visible(|look| look.ring_color(theme().ring.opacity(0.25)))
}

fn toggle_motion_look() -> Look {
    Look::new()
        .transition(Moves::COLORS | Moves::MOVE, 150, Curve::OutStrong)
        .focus_visible(|look| look.ring_width(px(3.0)))
        .active(|look| look.scale(0.97))
}

#[derive(Clone, Debug, PartialEq)]
pub struct LegendEntry {
    pub id: String,
    pub label: String,
    pub color: Hsla,
    pub is_off: bool,
}

fn key_opacity_of(is_off: bool) -> Look {
    if is_off {
        return Look::new().opacity(0.3);
    }
    Look::new()
}

fn label_tone_of(is_off: bool) -> Look {
    if is_off {
        return Look::new().text_color(theme().muted_foreground);
    }
    Look::new().text_color(theme().foreground)
}

struct LegendKey {
    key: Key,
    color: Hsla,
    is_off: bool,
}

component!(LegendKey);

impl LegendKey {
    #[track_caller]
    pub fn new(color: Hsla) -> Self {
        Self {
            key: Key::here(),
            color,
            is_off: false,
        }
    }

    pub fn is_off(mut self, is_off: bool) -> Self {
        self.is_off = is_off;
        self
    }
}

impl RenderOnce for LegendKey {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { color, is_off, .. } = self;

        let looks = cn([
            Look::new()
                .h_0p5()
                .w_3()
                .flex_shrink_0()
                .rounded_full()
                .transition(Moves::OPACITY, 150, Curve::Default),
            key_opacity_of(is_off),
        ]);
        div()
            .look(cn([looks, Look::new().bg(color)]))
            .data("aria-hidden", true)
    }
}

pub struct Legend {
    key: Key,
    entries: Vec<LegendEntry>,
    label: String,
    on_toggle: Option<Callback<String>>,
    pressed_id: Option<String>,
    look: Option<Look>,
}

component!(Legend);

#[allow(dead_code)]
impl Legend {
    #[track_caller]
    pub fn new(entries: Vec<LegendEntry>) -> Self {
        Self {
            key: Key::here(),
            entries,
            label: String::new(),
            on_toggle: None,
            pressed_id: None,
            look: None,
        }
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }

    pub fn on_toggle(mut self, on_toggle: impl Fn(String) + 'static) -> Self {
        self.on_toggle = Some(Callback::new(on_toggle));
        self
    }

    pub fn pressed_id(mut self, pressed_id: impl Into<String>) -> Self {
        self.pressed_id = Some(pressed_id.into());
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = Some(look);
        self
    }
}

impl RenderOnce for Legend {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            entries,
            label,
            on_toggle,
            pressed_id,
            look,
            ..
        } = self;

        let looks = cn([
            Look::new()
                .mx_neg_1p5()
                .flex()
                .flex_wrap()
                .gap_x_1()
                .gap_y_0p5(),
            look.clone().unwrap_or_default(),
        ]);
        div()
            .look(looks)
            .role(Role::List)
            .aria_label(label)
            .children(entries.into_iter().map(|entry| {
                div().id(entry.id.clone()).map(|parent| {
                    if let Some(on_toggle) = on_toggle.clone() {
                        return parent.child(
                            html::button()
                                .look(cn([
                                    toggle_look(),
                                    toggle_motion_look(),
                                    label_tone_of(entry.is_off),
                                    pressed_quiet_of(
                                        pressed_id.as_deref() == Some(entry.id.as_str()),
                                    ),
                                ]))
                                .aria_pressed(!entry.is_off)
                                .on_click({
                                    let id = entry.id.clone();
                                    move |_| on_toggle.call(id.clone())
                                })
                                .child(LegendKey::new(entry.color).is_off(entry.is_off))
                                .child(entry.label.clone()),
                        );
                    }
                    parent.child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .h_7()
                                    .items_center()
                                    .gap_2()
                                    .px_1p5()
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(LegendKey::new(entry.color).is_off(entry.is_off))
                            .child(entry.label.clone()),
                    )
                })
            }))
    }
}
