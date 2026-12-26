use leptos::prelude::*;
use ndekoui_leptos::icons::{
    ChevronsUpDownIcon, LifeBuoyIcon, LogOutIcon, SettingsIcon, UserIcon, UserRoundPlusIcon,
};

use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuLabel, DropdownMenuSeparator,
    DropdownMenuTrigger,
};
use crate::components::user_menu::parts::face::{
    FACE_CHEVRON, FACE_TRIGGER, Face, FaceStage, notice,
};

#[component]
pub fn UserMenu01() -> impl IntoView {
    view! {
        <FaceStage>
            <DropdownMenu>
                <DropdownMenuTrigger class=FACE_TRIGGER>
                    <Face name="Naomi Adler" hint="Business plan" />
                    <ChevronsUpDownIcon class=FACE_CHEVRON />
                </DropdownMenuTrigger>
                <DropdownMenuContent class="w-61">
                    <DropdownMenuLabel class="truncate">"naomi@halden.example"</DropdownMenuLabel>
                    <DropdownMenuItem on_click=notice("Your profile would open here")>
                        <UserIcon />
                        "Profile"
                    </DropdownMenuItem>
                    <DropdownMenuItem on_click=notice("The preferences would open here")>
                        <SettingsIcon />
                        "Preferences"
                    </DropdownMenuItem>
                    <DropdownMenuItem on_click=notice("The invitation form would open here")>
                        <UserRoundPlusIcon />
                        "Invite a colleague"
                    </DropdownMenuItem>
                    <DropdownMenuSeparator />
                    <DropdownMenuItem on_click=notice("The help center would open here")>
                        <LifeBuoyIcon />
                        "Help center"
                    </DropdownMenuItem>
                    <DropdownMenuItem on_click=notice("You would be signed out here")>
                        <LogOutIcon />
                        "Sign out"
                    </DropdownMenuItem>
                </DropdownMenuContent>
            </DropdownMenu>
        </FaceStage>
    }
}
