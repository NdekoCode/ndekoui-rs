use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::Trash2Icon;
use ndekoui_dioxus::use_id;

use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::dialog::{
    Dialog, DialogClose, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle,
    DialogTrigger,
};
use crate::components::ui::input::Input;
use crate::components::ui::label::Label;
use crate::components::ui::status_orb::{StatusOrb, StatusOrbTone};

const PROJECT_NAME: &str = "Atlas Redesign";

/// Deleting a project asks for its name before the button turns on.
#[component]
pub fn Dialog08() -> Element {
    let mut typed_name = use_signal(|| "".to_string());
    let id = use_id();
    let is_confirmed = typed_name() == PROJECT_NAME;
    let class = button_variants(ButtonVariant::Outline, ButtonSize::Default);
    let class_2 = cn(&[
        &button_variants(ButtonVariant::Outline, ButtonSize::Lg),
        "flex-1",
    ]);
    let disabled = !is_confirmed;
    let class_3 = cn(&[
        &button_variants(ButtonVariant::Destructive, ButtonSize::Lg),
        "flex-1",
    ]);
    let clear_on_open = move |open: bool| {
        if open {
            typed_name.set("".to_string());
        }
    };
    let update_typed_name = move |value: String| typed_name.set(value.clone());
    rsx! {
        Dialog { on_open_change: clear_on_open,
            DialogTrigger { class, "Delete project" }
            DialogContent { class: "max-w-md",
                div { class: "flex flex-col items-center gap-4",
                    StatusOrb {
                        tone: StatusOrbTone::Error,
                        glyph: rsx! {
                            Trash2Icon { stroke_width: 2.25 }
                        },
                    }
                    DialogHeader { class: "px-8 text-center",
                        DialogTitle {
                            "Delete "
                            "{PROJECT_NAME}"
                            "?"
                        }
                        DialogDescription {
                            "The project, its 48 tasks and every file attached to them are removed for good. To confirm, type"
                            {" "}
                            span { class: "text-foreground font-medium", "{PROJECT_NAME}" }
                            "."
                        }
                    }
                }
                div { class: "grid gap-2",
                    Label { r#for: "{id}", "Project name" }
                    Input {
                        id: "{id}",
                        autocomplete: "off",
                        placeholder: PROJECT_NAME,
                        value: "{typed_name()}",
                        on_value_change: update_typed_name,
                    }
                }
                DialogFooter {
                    DialogClose { class: class_2, "Cancel" }
                    DialogClose { disabled, class: class_3, "Delete project" }
                }
            }
        }
    }
}
