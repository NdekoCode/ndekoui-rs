use leptos::prelude::*;

use crate::components::ui::alert_dialog::{
    AlertDialog, AlertDialogAction, AlertDialogCancel, AlertDialogContent, AlertDialogDescription,
    AlertDialogFooter, AlertDialogHeader, AlertDialogTitle, AlertDialogTrigger,
};
use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};

/// An alert dialog that asks before an invoice goes out.
#[component]
pub fn Dialog01() -> impl IntoView {
    let class = button_variants(ButtonVariant::Outline, ButtonSize::Default);
    view! {
        <AlertDialog>
            <AlertDialogTrigger class=class>"Send invoice"</AlertDialogTrigger>
            <AlertDialogContent>
                <AlertDialogHeader>
                    <AlertDialogTitle>"Send invoice INV-2041?"</AlertDialogTitle>
                    <AlertDialogDescription>
                        "Fernhill Studio receives it by email and can pay online right away. You can still edit it until it is paid."
                    </AlertDialogDescription>
                </AlertDialogHeader>
                <AlertDialogFooter>
                    <AlertDialogCancel>"Cancel"</AlertDialogCancel>
                    <AlertDialogAction>"Send invoice"</AlertDialogAction>
                </AlertDialogFooter>
            </AlertDialogContent>
        </AlertDialog>
    }
}
