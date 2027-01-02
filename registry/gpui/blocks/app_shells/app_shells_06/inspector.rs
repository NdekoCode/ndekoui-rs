use ndekoui_gpui::html;
use ndekoui_gpui::icons::{ArrowDownIcon, ArrowUpIcon, MousePointerClickIcon, Trash2Icon};
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::empty_state::EmptyState;
use crate::components::ui::field::Field;
use crate::components::ui::label::Label;
use crate::components::ui::segments::{Segment, Segments};
use crate::components::ui::sidebar::{Sidebar, SidebarContent, SidebarHeader, SidebarSide};
use crate::components::ui::switch::Switch;
use crate::components::ui::textarea::Textarea;

use super::model::{ALIGNS, Editor, Layer, SCALES, align_named, scale_named};

fn scale_segments() -> Vec<Segment> {
    let scales = SCALES.iter();
    let segments = scales.map(|scale| Segment::new(scale.label(), scale.label()));
    segments.collect()
}

fn align_segments() -> Vec<Segment> {
    let aligns = ALIGNS.iter();
    let segments = aligns.map(|align| Segment::new(align.label(), align.label()));
    segments.collect()
}

struct LayerForm {
    key: Key,
    layer: Layer,
    editor: Signal<Editor>,
}

component!(LayerForm);

impl LayerForm {
    #[track_caller]
    pub fn new(layer: Layer, editor: Signal<Editor>) -> Self {
        Self {
            key: Key::here(),
            layer,
            editor,
        }
    }
}

impl RenderOnce for LayerForm {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { layer, editor, .. } = self;

        let editor = editor;
        let id = layer.id;
        let switch_id = use_id(window, cx);
        let words_id = use_id(window, cx);
        div()
            .look(Look::new().flex().flex_col().gap_5().px_4().pb_4())
            .child(
                Field::new()
                    .look(Look::new().gap_0())
                    .child(
                        Label::new()
                            .look(Look::new().mb_1p5())
                            .r#for(words_id.clone())
                            .child("Words on screen"),
                    )
                    .child(
                        Textarea::new()
                            .value(layer.text.clone())
                            .id(words_id)
                            .rows(3)
                            .on_value_change({
                                let editor = editor.clone();
                                move |text: String| editor.write().change_text(text)
                            }),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_1p5())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child("Size"),
                    )
                    .child(
                        Segments::new()
                            .label("Size")
                            .value(layer.scale.label())
                            .segments(scale_segments())
                            .on_value_change({
                                let editor = editor.clone();
                                move |label: String| {
                                    editor.write().change_scale(scale_named(&label))
                                }
                            }),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_1p5())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child("Alignment"),
                    )
                    .child(
                        Segments::new()
                            .label("Alignment")
                            .value(layer.align.label())
                            .segments(align_segments())
                            .on_value_change({
                                let editor = editor.clone();
                                move |label: String| {
                                    editor.write().change_align(align_named(&label))
                                }
                            }),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().items_center().justify_between().gap_3())
                    .child(
                        html::label()
                            .look(
                                Look::new()
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .r#for(switch_id.clone())
                            .child("Shown on screen"),
                    )
                    .child(
                        Switch::new()
                            .id(switch_id)
                            .checked(layer.is_visible)
                            .on_checked_change({
                                let editor = editor.clone();
                                move |_: bool| editor.write().toggle_visible(id)
                            }),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().items_center().gap_1())
                    .child(
                        Button::new()
                            .variant(ButtonVariant::Outline)
                            .size(ButtonSize::IconSm)
                            .disabled(!editor.read().can_move_up())
                            .aria_label("Move the layer up")
                            .on_click({
                                let editor = editor.clone();
                                move |_| editor.write().move_up()
                            })
                            .child(ArrowUpIcon::new()),
                    )
                    .child(
                        Button::new()
                            .variant(ButtonVariant::Outline)
                            .size(ButtonSize::IconSm)
                            .disabled(!editor.read().can_move_down())
                            .aria_label("Move the layer down")
                            .on_click({
                                let editor = editor.clone();
                                move |_| editor.write().move_down()
                            })
                            .child(ArrowDownIcon::new()),
                    )
                    .child(
                        Button::new()
                            .look(Look::new().text_color(theme().destructive_ink).ml_auto())
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::Sm)
                            .on_click(move |_| editor.write().remove())
                            .child(Trash2Icon::new())
                            .child("Remove layer"),
                    ),
            )
    }
}

pub struct Inspector {
    key: Key,
    editor: Signal<Editor>,
}

component!(Inspector);

#[allow(dead_code)]
impl Inspector {
    #[track_caller]
    pub fn new(editor: Signal<Editor>) -> Self {
        Self {
            key: Key::here(),
            editor,
        }
    }
}

impl RenderOnce for Inspector {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { editor, .. } = self;

        let layer = editor.read().layer();
        Sidebar::new()
            .side(SidebarSide::Right)
            .label("Inspector")
            .width("17rem")
            .child(
                SidebarHeader::new().child(
                    div()
                        .look(
                            Look::new()
                                .flex()
                                .h_8()
                                .items_center()
                                .px_2()
                                .text_sm()
                                .line_height(rems(1.25))
                                .font_weight(FontWeight::SEMIBOLD),
                        )
                        .child("Inspector"),
                ),
            )
            .child(SidebarContent::new().map(|parent| {
                if let Some(layer) = layer {
                    return parent.child(LayerForm::new(layer, editor));
                }
                parent.child(
                    EmptyState::new()
                        .icon(MousePointerClickIcon::new().into_any_element())
                        .title("No layer selected")
                        .description("Pick a layer on the screen to change it here."),
                )
            }))
    }
}
