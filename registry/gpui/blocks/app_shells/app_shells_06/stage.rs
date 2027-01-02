use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

use super::model::{Align, Editor, Layer, Scale};

fn screen_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .container_named("screen")
        .mx_auto()
        .flex()
        .aspect_ratio(16.0 / 9.0)
        .w_full()
        .max_w(rems(48.0))
        .flex_col()
        .justify_center()
        .gap_1()
        .rounded(theme().radius_xl)
        .p(relative(0.05))
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
}

fn layer_look() -> Look {
    Look::new()
        .w_full()
        .cursor_pointer()
        .rounded(theme().radius_md)
        .px_2()
        .py_1()
        .transition(Moves::COLORS | Moves::SHADOW, 150, Curve::Default)
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

fn scale_look_of(scale: Scale) -> Look {
    match scale {
        Scale::Small => Look::new()
            .text_xs()
            .line_height(rems(1.0))
            .at_container_named("screen", px(512.0), |look| {
                look.text_sm().line_height(rems(1.25))
            }),
        Scale::Medium => Look::new()
            .text_sm()
            .line_height(rems(1.25))
            .at_container_named("screen", px(512.0), |look| {
                look.text_xl().line_height(rems(1.75))
            }),
        Scale::Large => Look::new()
            .text_xl()
            .line_height(rems(1.75))
            .font_weight(FontWeight::SEMIBOLD)
            .balance()
            .at_container_named("screen", px(512.0), |look| {
                look.text_size(rems(2.25)).line_height(rems(2.5))
            }),
    }
}

fn align_look_of(align: Align) -> Look {
    match align {
        Align::Start => Look::new().text_left(),
        Align::Middle => Look::new().text_center(),
        Align::End => Look::new().text_right(),
    }
}

fn selection_look_of(is_selected: bool) -> Look {
    if is_selected {
        return Look::new()
            .ring(px(2.0), theme().primary)
            .bg(theme().primary.opacity(0.05));
    }
    Look::new().hover(|look| look.bg(theme().foreground.opacity(0.04)))
}

struct StageLayer {
    key: Key,
    layer: Layer,
    editor: Signal<Editor>,
}

component!(StageLayer);

impl StageLayer {
    #[track_caller]
    pub fn new(layer: Layer, editor: Signal<Editor>) -> Self {
        Self {
            key: Key::here(),
            layer,
            editor,
        }
    }
}

impl RenderOnce for StageLayer {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { layer, editor, .. } = self;

        let editor = editor;
        let id = layer.id;
        let is_selected = editor.read().selected == Some(id);
        html::button()
            .look(cn([
                layer_look(),
                scale_look_of(layer.scale),
                align_look_of(layer.align),
                selection_look_of(is_selected),
            ]))
            .aria_pressed(is_selected)
            .on_click(move |_| editor.write().select(id))
            .child(layer.text.clone())
    }
}

pub struct Stage {
    key: Key,
    editor: Signal<Editor>,
}

component!(Stage);

#[allow(dead_code)]
impl Stage {
    #[track_caller]
    pub fn new(editor: Signal<Editor>) -> Self {
        Self {
            key: Key::here(),
            editor,
        }
    }
}

impl RenderOnce for Stage {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { editor, .. } = self;

        let screen = editor.read().screen();
        let layers = screen.layers.into_iter();
        let shown: Vec<Layer> = layers.filter(|layer| layer.is_visible).collect();
        let is_empty = shown.is_empty();
        div()
            .look(screen_look())
            .role(Role::Group)
            .aria_label(format!("Preview of {}", screen.name))
            .children(
                shown
                    .into_iter()
                    .map(|layer| StageLayer::new(layer.clone(), editor).key(layer.id.to_string())),
            )
            .when(is_empty, |parent| {
                parent.child(
                    div()
                        .look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .text_center()
                                .text_size(px(13.0))
                                .balance(),
                        )
                        .child("This screen is blank. Show a layer or add one from the list."),
                )
            })
    }
}
