#![allow(dead_code, reason = "each screen uses only some of the parts")]

use dioxus::prelude::*;

use crate::components::ui::alert_dialog::{
    AlertDialog, AlertDialogAction, AlertDialogCancel, AlertDialogContent, AlertDialogDescription,
    AlertDialogFooter, AlertDialogHeader, AlertDialogTitle,
};
use crate::components::ui::button::ButtonVariant;

#[component]
pub fn Confirm(
    is_open: bool,
    #[props(into)] title: String,
    #[props(into)] text: String,
    #[props(into)] action: String,
    #[props(into, default = "Cancel".to_string())] cancel: String,
    on_close: EventHandler<()>,
    on_confirm: EventHandler<()>,
) -> Element {
    let change_open = move |next: bool| {
        if !next {
            on_close.call(());
        }
    };
    let confirm = move |_| {
        on_close.call(());
        on_confirm.call(());
    };
    rsx! {
        AlertDialog { open: is_open, on_open_change: change_open,
            AlertDialogContent {
                AlertDialogHeader {
                    AlertDialogTitle { "{title}" }
                    AlertDialogDescription { "{text}" }
                }
                AlertDialogFooter {
                    AlertDialogCancel { "{cancel}" }
                    AlertDialogAction { variant: ButtonVariant::Destructive, onclick: confirm, "{action}" }
                }
            }
        }
    }
}
