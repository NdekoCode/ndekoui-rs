use leptos::prelude::*;
use ndekoui_leptos::icons::Trash2Icon;

use crate::components::ui::alert_dialog::{
    AlertDialog, AlertDialogAction, AlertDialogCancel, AlertDialogContent, AlertDialogDescription,
    AlertDialogFooter, AlertDialogHeader, AlertDialogTitle, AlertDialogTrigger,
};
use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::status_orb::{StatusOrb, StatusOrbTone};

/// An alert dialog with an error orb that names what gets deleted.
#[component]
pub fn Dialog02() -> impl IntoView {
    let class = button_variants(ButtonVariant::Outline, ButtonSize::Default);
    view! {
        <AlertDialog>
            <AlertDialogTrigger class=class>"Delete account"</AlertDialogTrigger>
            <AlertDialogContent>
                <div class="flex flex-col gap-4 max-sm:items-center max-sm:text-center sm:flex-row">
                    <StatusOrb
                        tone=StatusOrbTone::Error
                        glyph=|| view! { <Trash2Icon stroke_width=2.25 /> }
                    />
                    <AlertDialogHeader>
                        <AlertDialogTitle>"Delete your account?"</AlertDialogTitle>
                        <AlertDialogDescription>
                            "Your profile, your 3 workspaces and every file you uploaded are removed for good. This cannot be undone."
                        </AlertDialogDescription>
                    </AlertDialogHeader>
                </div>
                <AlertDialogFooter>
                    <AlertDialogCancel>"Cancel"</AlertDialogCancel>
                    <AlertDialogAction variant=ButtonVariant::Destructive>
                        "Delete account"
                    </AlertDialogAction>
                </AlertDialogFooter>
            </AlertDialogContent>
        </AlertDialog>
    }
}
