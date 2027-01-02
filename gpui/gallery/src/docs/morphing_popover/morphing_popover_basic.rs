use gpui::FocusHandle;
use ndekoui_gpui::control;
use ndekoui_gpui::motion::{MorphOptions, use_morph};
use ndekoui_gpui::prelude::*;

use crate::components::core::morphing_popover::{
    MorphingPopover, MorphingPopoverContent, MorphingPopoverTrigger,
};
use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::input::Input;
use crate::components::ui::label::Label;

const LABEL: &str = "morphing-popover-basic-label";

pub struct MorphingPopoverBasic {
    key: Key,
}

component!(MorphingPopoverBasic);
ndekoui_gpui::default_new!(MorphingPopoverBasic);

#[allow(dead_code)]
impl MorphingPopoverBasic {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for MorphingPopoverBasic {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let trigger_look = button_variants(ButtonVariant::Outline, ButtonSize::default());

        MorphingPopover::new()
            .child(
                MorphingPopoverTrigger::new()
                    .look(trigger_look)
                    .as_child(true)
                    .child(TriggerLabel::new()),
            )
            .child(
                MorphingPopoverContent::new()
                    .look(Look::new().w_80().p_4())
                    .child(Dimensions::new()),
            )
    }
}

struct TriggerLabel {
    key: Key,
}

component!(TriggerLabel);

impl TriggerLabel {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for TriggerLabel {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let label = use_morph(
            window,
            cx,
            MorphOptions {
                keeps_size: true,
                ..MorphOptions::source(LABEL)
            },
        );

        div().child("Open popover").carried(label)
    }
}

struct Dimensions {
    key: Key,
}

component!(Dimensions);

impl Dimensions {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Dimensions {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let heading = use_morph(
            window,
            cx,
            MorphOptions {
                keeps_size: true,
                ..MorphOptions::layer(LABEL)
            },
        );
        let take_focus = |field: FocusHandle| control::focus(&field);

        div()
            .look(Look::new().grid().gap_4())
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_y_2())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().foreground)
                                    .text_sm()
                                    .line_height(relative(1.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child("Dimensions")
                            .carried(heading),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_size(px(13.0)),
                            )
                            .child("Set the dimensions for the layer."),
                    ),
            )
            .child(
                div()
                    .look(Look::new().grid().gap_2())
                    .child(
                        div()
                            .look(Look::new().grid().grid_cols(3).items_center().gap_4())
                            .child(Label::new().r#for("width").child("Width"))
                            .child(
                                Input::new()
                                    .look(Look::new().col_span(2))
                                    .id("width")
                                    .default_value("100%")
                                    .on_mounted(take_focus),
                            ),
                    )
                    .child(
                        div()
                            .look(Look::new().grid().grid_cols(3).items_center().gap_4())
                            .child(Label::new().r#for("maxWidth").child("Max. width"))
                            .child(
                                Input::new()
                                    .look(Look::new().col_span(2))
                                    .id("maxWidth")
                                    .default_value("300px"),
                            ),
                    )
                    .child(
                        div()
                            .look(Look::new().grid().grid_cols(3).items_center().gap_4())
                            .child(Label::new().r#for("height").child("Height"))
                            .child(
                                Input::new()
                                    .look(Look::new().col_span(2))
                                    .id("height")
                                    .default_value("25px"),
                            ),
                    )
                    .child(
                        div()
                            .look(Look::new().grid().grid_cols(3).items_center().gap_4())
                            .child(Label::new().r#for("maxHeight").child("Max. height"))
                            .child(
                                Input::new()
                                    .look(Look::new().col_span(2))
                                    .id("maxHeight")
                                    .default_value("none"),
                            ),
                    ),
            )
    }
}
