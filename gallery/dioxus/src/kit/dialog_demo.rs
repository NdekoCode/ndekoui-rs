//! The dialog's demo, as `DialogDemo` in `app/kit/_demos/overlays-live.tsx`
//! draws it in ndekoui.

use dioxus::prelude::*;
use ndekoui_dioxus::icons::UserRoundPlusIcon;

use crate::components::lib::recipes::ControlSize;
use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::dialog::{
    Dialog, DialogClose, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle,
    DialogTrigger,
};
use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;
use crate::components::ui::label::Label;
use crate::components::ui::switch::Switch;
use crate::components::ui::textarea::Textarea;

/// An invitation to a workspace, with an optional personal note.
#[component]
pub fn DialogDemo() -> Element {
    let mut has_note = use_signal(|| false);
    let trigger_class = button_variants(ButtonVariant::Outline, ButtonSize::Default);
    let cancel_class = button_variants(ButtonVariant::Outline, ButtonSize::Lg);
    let send_class = button_variants(ButtonVariant::Default, ButtonSize::Lg);
    rsx! {
        Dialog {
            DialogTrigger { class: trigger_class,
                UserRoundPlusIcon {}
                "Invite people"
            }
            DialogContent {
                DialogHeader {
                    DialogTitle { "Invite people to Atlas" }
                    DialogDescription { "They get an email with a link to join the workspace." }
                }
                Field {
                    FieldLabel { "Email addresses" }
                    Input {
                        placeholder: "omar@example.com, priya@example.com",
                        size: ControlSize::Lg,
                    }
                }
                Label {
                    Switch {
                        checked: has_note(),
                        on_checked_change: move |checked: bool| has_note.set(checked),
                    }
                    "Add a personal note"
                }
                if has_note() {
                    Field {
                        FieldLabel { "Note" }
                        Textarea { placeholder: "The roadmap is in Docs, start there" }
                    }
                }
                DialogFooter {
                    DialogClose { class: cancel_class, "Cancel" }
                    DialogClose { class: send_class, "Send invites" }
                }
            }
        }
    }
}

/// The demo, for its tile on the kit page.
pub fn render() -> Element {
    rsx! {
        DialogDemo {}
    }
}
