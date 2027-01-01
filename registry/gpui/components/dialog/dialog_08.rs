use ndekoui_gpui::icons::Trash2Icon;
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::dialog::{
    Dialog, DialogClose, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle,
    DialogTrigger,
};
use crate::components::ui::input::Input;
use crate::components::ui::label::Label;
use crate::components::ui::status_orb::{StatusOrb, StatusOrbTone};

const PROJECT_NAME: &str = "Atlas Redesign";

pub struct Dialog08 {
    key: Key,
}

component!(Dialog08);
ndekoui_gpui::default_new!(Dialog08);

#[allow(dead_code)]
impl Dialog08 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Dialog08 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let typed_name = use_signal(window, cx, || "".to_string());
        let id = use_id(window, cx);
        let is_confirmed = typed_name() == PROJECT_NAME;
        let look = button_variants(ButtonVariant::Outline, ButtonSize::Default);
        let look_2 = cn([
            button_variants(ButtonVariant::Outline, ButtonSize::Lg),
            Look::new().flex_1(),
        ]);
        let disabled = !is_confirmed;
        let look_3 = cn([
            button_variants(ButtonVariant::Destructive, ButtonSize::Lg),
            Look::new().flex_1(),
        ]);
        let clear_on_open = {
            let typed_name = typed_name.clone();
            move |open: bool| {
                if open {
                    typed_name.set("".to_string());
                }
            }
        };
        let update_typed_name = {
            let typed_name = typed_name.clone();
            move |value: String| typed_name.set(value.clone())
        };
        Dialog::new()
            .on_open_change(clear_on_open)
            .child(DialogTrigger::new().look(look).child("Delete project"))
            .child(
                DialogContent::new()
                    .look(Look::new().max_w(rems(28.0)))
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().items_center().gap_4())
                            .child(
                                StatusOrb::new()
                                    .tone(StatusOrbTone::Error)
                                    .glyph(
                                        Trash2Icon::new().stroke_width(2.25).into_any_element(),
                                    ),
                            )
                            .child(
                                DialogHeader::new()
                                    .look(Look::new().px_8().text_center())
                                    .child(
                                        DialogTitle::new().child(format!("Delete {PROJECT_NAME}?")),
                                    )
                                    .child(
                                        DialogDescription::new()
                                            .child(
                                                "The project, its 48 tasks and every file attached to them are removed for good. To confirm, type",
                                            )
                                            .child(" ")
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .text_color(theme().foreground)
                                                            .font_weight(FontWeight::MEDIUM),
                                                    )
                                                    .child(PROJECT_NAME),
                                            )
                                            .child("."),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .look(Look::new().grid().gap_2())
                            .child(Label::new().r#for(id.clone()).child("Project name"))
                            .child(
                                Input::new()
                                    .id(id)
                                    .placeholder(PROJECT_NAME)
                                    .value(typed_name())
                                    .on_value_change(update_typed_name),
                            ),
                    )
                    .child(
                        DialogFooter::new()
                            .child(DialogClose::new().look(look_2).child("Cancel"))
                            .child(
                                DialogClose::new()
                                    .look(look_3)
                                    .disabled(disabled)
                                    .child("Delete project"),
                            ),
                    ),
            )
    }
}
