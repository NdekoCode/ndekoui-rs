use gpui::{ClickEvent, Role};
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{EyeIcon, EyeOffIcon, LockIcon, UnlockIcon};
use ndekoui_gpui::prelude::*;

use crate::components::lib::words::count_of;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use super::model::{Shape, Tool};
use super::store::{Store, act};
use super::tool_dock::icon_of;

fn row_look() -> Look {
    Look::new()
        .group("layer")
        .flex()
        .h_8()
        .items_center()
        .rounded(theme().radius_md)
        .pr_0p5()
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| look.bg(theme().foreground.opacity(0.04)))
        .when_data("chosen", |look| {
            look.bg(theme().primary.opacity(0.1))
                .text_color(theme().primary_ink)
        })
}

fn pick_look() -> Look {
    Look::new()
        .flex()
        .h_full()
        .min_w_0()
        .flex_1()
        .cursor_pointer()
        .items_center()
        .gap_2()
        .rounded(theme().radius_md)
        .px_2()
        .text_left()
        .text_size(px(13.0))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.4)))
        .svg_look(|look| look.size_3p5().flex_shrink_0().opacity(0.7))
}

fn mark_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .size_7()
        .opacity(0.0)
        .group_hover("layer", |look| look.opacity(1.0))
        .focus_visible(|look| look.opacity(1.0))
        .when_data("aria-pressed", |look| look.opacity(1.0))
}

fn name_look_of(is_hidden: bool) -> Look {
    if is_hidden {
        return Look::new().text_color(theme().muted_foreground).truncate();
    }
    Look::new().truncate()
}

struct LayerRow {
    key: Key,
    store: Store,
    shape: Shape,
    is_chosen: bool,
}

component!(LayerRow);

impl LayerRow {
    #[track_caller]
    pub fn new(store: Store, shape: Shape) -> Self {
        Self {
            key: Key::here(),
            store,
            shape,
            is_chosen: false,
        }
    }

    pub fn is_chosen(mut self, is_chosen: bool) -> Self {
        self.is_chosen = is_chosen;
        self
    }
}

impl RenderOnce for LayerRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            store,
            shape,
            is_chosen,
            ..
        } = self;

        let id = shape.id;
        let icon = icon_of(Tool::Draw(shape.kind));
        let pick = {
            let id = id.clone();
            let store = store.clone();
            move |event: ClickEvent| {
                let adds = event.modifiers().shift;
                act(store, |studio| studio.select(id, adds));
            }
        };
        div()
            .look(row_look())
            .data("chosen", is_chosen)
            .child(
                html::button()
                    .look(pick_look())
                    .aria_pressed(is_chosen)
                    .on_click(pick)
                    .child(icon.draw().into_any_element())
                    .child(
                        div()
                            .look(name_look_of(shape.is_hidden))
                            .child(shape.name.clone()),
                    ),
            )
            .child(
                Button::new()
                    .look(mark_look())
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::IconSm)
                    .aria_label(format!("Lock {}", shape.name))
                    .aria_pressed(shape.is_locked)
                    .on_click({
                        let id = id.clone();
                        let store = store.clone();
                        move |_| act(store, |studio| studio.toggle_locked(id))
                    })
                    .map(|parent| {
                        if shape.is_locked {
                            return parent.child(LockIcon::new());
                        }
                        parent.child(UnlockIcon::new())
                    }),
            )
            .child(
                Button::new()
                    .look(mark_look())
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::IconSm)
                    .aria_label(format!("Hide {}", shape.name))
                    .aria_pressed(shape.is_hidden)
                    .on_click(move |_| act(store, |studio| studio.toggle_hidden(id)))
                    .map(|parent| {
                        if shape.is_hidden {
                            return parent.child(EyeOffIcon::new());
                        }
                        parent.child(EyeIcon::new())
                    }),
            )
    }
}

pub struct Layers {
    key: Key,
    store: Store,
}

component!(Layers);

#[allow(dead_code)]
impl Layers {
    #[track_caller]
    pub fn new(store: Store) -> Self {
        Self {
            key: Key::here(),
            store,
        }
    }
}

impl RenderOnce for Layers {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { store, .. } = self;

        let studio = store.read();
        let shapes: Vec<Shape> = studio.shapes.iter().rev().cloned().collect();
        let count = count_of(shapes.len(), "layer", None);
        div()
            .look(
                Look::new()
                    .flex()
                    .min_h_0()
                    .w_full()
                    .flex_1()
                    .flex_col()
                    .gap_2(),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .h_8()
                            .flex_shrink_0()
                            .items_center()
                            .justify_between()
                            .px_2(),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child("Layers"),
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
                            .child(count),
                    ),
            )
            .map(|parent| {
                if shapes.is_empty() {
                    return parent.child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .px_2()
                                    .text_size(px(13.0))
                                    .balance(),
                            )
                            .child("The page is empty. Pick a shape below and draw on it."),
                    );
                }
                parent.child(
                    div()
                        .look(
                            Look::new()
                                .flex()
                                .min_h_0()
                                .flex_1()
                                .flex_col()
                                .gap_px()
                                .overflow_y_scroll(),
                        )
                        .role(Role::List)
                        .children(shapes.into_iter().map(|shape| {
                            LayerRow::new(store, shape.clone())
                                .key(shape.id.to_string())
                                .is_chosen(studio.is_selected(shape.id))
                        })),
                )
            })
    }
}
