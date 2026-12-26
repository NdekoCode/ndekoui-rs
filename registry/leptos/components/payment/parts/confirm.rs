#![allow(dead_code, reason = "each screen uses only some of the parts")]

use leptos::ev;
use leptos::prelude::*;

use crate::components::ui::alert_dialog::{
    AlertDialog, AlertDialogAction, AlertDialogCancel, AlertDialogContent, AlertDialogDescription,
    AlertDialogFooter, AlertDialogHeader, AlertDialogTitle,
};
use crate::components::ui::button::ButtonVariant;

#[component]
pub fn Confirm(
    #[prop(into)] is_open: Signal<bool>,
    #[prop(into)] title: Signal<String>,
    #[prop(into)] text: Signal<String>,
    #[prop(into)] action: Signal<String>,
    #[prop(into, default = "Cancel".into())] cancel: Signal<String>,
    #[prop(into)] on_close: Callback<()>,
    #[prop(into)] on_confirm: Callback<()>,
) -> impl IntoView {
    let change_open = move |next: bool| {
        if !next {
            on_close.run(());
        }
    };
    let confirm = Callback::new(move |_: ev::MouseEvent| {
        on_close.run(());
        on_confirm.run(());
    });
    view! {
        <AlertDialog open=is_open on_open_change=change_open>
            <AlertDialogContent>
                <AlertDialogHeader>
                    <AlertDialogTitle>{move || title.get()}</AlertDialogTitle>
                    <AlertDialogDescription>{move || text.get()}</AlertDialogDescription>
                </AlertDialogHeader>
                <AlertDialogFooter>
                    <AlertDialogCancel>{move || cancel.get()}</AlertDialogCancel>
                    <AlertDialogAction variant=ButtonVariant::Destructive on_click=confirm>
                        {move || action.get()}
                    </AlertDialogAction>
                </AlertDialogFooter>
            </AlertDialogContent>
        </AlertDialog>
    }
}
