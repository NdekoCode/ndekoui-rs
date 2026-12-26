use leptos::prelude::*;
use ndekoui_leptos::icons::TrashIcon;

use crate::components::ui::alert_dialog::{
    AlertDialog, AlertDialogAction, AlertDialogCancel, AlertDialogContent, AlertDialogDescription,
    AlertDialogFooter, AlertDialogHeader, AlertDialogTitle, AlertDialogTrigger,
};
use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};

#[component]
pub fn AlertDialogDemo() -> impl IntoView {
    let trigger_class = button_variants(ButtonVariant::Outline, ButtonSize::Default);
    view! {
        <AlertDialog>
            <AlertDialogTrigger class=trigger_class>
                <TrashIcon />
                "Delete project"
            </AlertDialogTrigger>
            <AlertDialogContent>
                <AlertDialogHeader>
                    <AlertDialogTitle>"Delete Website redesign?"</AlertDialogTitle>
                    <AlertDialogDescription>
                        "Its tasks and files go with it. This cannot be undone."
                    </AlertDialogDescription>
                </AlertDialogHeader>
                <AlertDialogFooter>
                    <AlertDialogCancel>"Keep project"</AlertDialogCancel>
                    <AlertDialogAction variant=ButtonVariant::Destructive>
                        "Delete project"
                    </AlertDialogAction>
                </AlertDialogFooter>
            </AlertDialogContent>
        </AlertDialog>
    }
}

pub fn render() -> AnyView {
    view! { <AlertDialogDemo /> }.into_any()
}
