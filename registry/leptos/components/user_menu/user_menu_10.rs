use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::{
    ChevronsUpDownIcon, FileTextIcon, LogInIcon, LogOutIcon, SettingsIcon,
};

use crate::components::ui::alert_dialog::{
    AlertDialog, AlertDialogAction, AlertDialogCancel, AlertDialogContent, AlertDialogDescription,
    AlertDialogFooter, AlertDialogHeader, AlertDialogTitle,
};
use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuSeparator,
    DropdownMenuShortcut, DropdownMenuTrigger,
};
use crate::components::user_menu::parts::face::{
    FACE_CHEVRON, FACE_TRIGGER, Face, FaceStage, notice,
};

const DRAFTS: u32 = 2;

const SIGNED_OUT: &str = "flex flex-col items-center gap-3 px-3 py-5 text-center transition-opacity duration-200 starting:opacity-0 motion-reduce:transition-none";

fn drafts_text(count: u32) -> String {
    if count == 1 {
        return "1 draft is not sent yet. It stays on this computer until you come back."
            .to_string();
    }
    format!("{count} drafts are not sent yet. They stay on this computer until you come back.")
}

#[component]
pub fn UserMenu10() -> impl IntoView {
    let is_asking = RwSignal::new(false);
    let is_signed_in = RwSignal::new(true);
    let ask = move |_: ev::MouseEvent| is_asking.set(true);
    let sign_in = move |_: ev::MouseEvent| is_signed_in.set(true);
    let sign_out = move |_: ev::MouseEvent| {
        is_asking.set(false);
        is_signed_in.set(false);
    };
    let signed_out = move || {
        view! {
            <div class=SIGNED_OUT>
                <p class="text-[13px] font-medium">"You are signed out"</p>
                <Button variant=ButtonVariant::Outline on_click=sign_in>
                    <LogInIcon />
                    "Sign back in"
                </Button>
            </div>
        }
    };
    view! {
        <FaceStage>
            <Show when=move || is_signed_in.get() fallback=signed_out>
                <DropdownMenu>
                    <DropdownMenuTrigger class=FACE_TRIGGER>
                        <Face name="Rosa Lind" hint="2 drafts waiting" />
                        <ChevronsUpDownIcon class=FACE_CHEVRON />
                    </DropdownMenuTrigger>
                    <DropdownMenuContent class="w-61">
                        <DropdownMenuItem on_click=notice("Your drafts would open here")>
                            <FileTextIcon />
                            "Drafts"
                            <DropdownMenuShortcut>{DRAFTS}</DropdownMenuShortcut>
                        </DropdownMenuItem>
                        <DropdownMenuItem on_click=notice("The preferences would open here")>
                            <SettingsIcon />
                            "Preferences"
                        </DropdownMenuItem>
                        <DropdownMenuSeparator />
                        <DropdownMenuItem on_click=ask>
                            <LogOutIcon />
                            "Sign out"
                        </DropdownMenuItem>
                    </DropdownMenuContent>
                </DropdownMenu>
            </Show>
            <AlertDialog
                open=is_asking
                on_open_change=move |next: bool| is_asking.set(next)
            >
                <AlertDialogContent>
                    <AlertDialogHeader>
                        <AlertDialogTitle>"Sign out of Halden"</AlertDialogTitle>
                        <AlertDialogDescription>{drafts_text(DRAFTS)}</AlertDialogDescription>
                    </AlertDialogHeader>
                    <AlertDialogFooter>
                        <AlertDialogCancel>"Stay signed in"</AlertDialogCancel>
                        <AlertDialogAction on_click=sign_out>"Sign out"</AlertDialogAction>
                    </AlertDialogFooter>
                </AlertDialogContent>
            </AlertDialog>
        </FaceStage>
    }
}
