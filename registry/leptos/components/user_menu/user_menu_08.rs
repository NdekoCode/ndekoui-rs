use leptos::prelude::*;
use ndekoui_leptos::icons::{ChevronsUpDownIcon, CreditCardIcon, UserRoundPlusIcon, UsersIcon};

use crate::components::ui::company_mark::{CompanyMark, CompanyMarkSize};
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuLabel, DropdownMenuRadioGroup,
    DropdownMenuRadioItem, DropdownMenuSeparator, DropdownMenuTrigger,
};
use crate::components::ui::live_region::LiveRegion;
use crate::components::user_menu::parts::face::{
    FACE_CHEVRON, FACE_TRIGGER, Face, FaceStage, notice,
};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Role {
    Owner,
    Editor,
    Viewer,
}

impl Role {
    fn label(self) -> &'static str {
        match self {
            Self::Owner => "Owner",
            Self::Editor => "Editor",
            Self::Viewer => "Viewer",
        }
    }

    fn can_invite(self) -> bool {
        self != Self::Viewer
    }

    fn can_pay(self) -> bool {
        self == Self::Owner
    }
}

struct Organisation {
    name: &'static str,
    role: Role,
}

static ORGANISATIONS: [Organisation; 3] = [
    Organisation {
        name: "Halden",
        role: Role::Owner,
    },
    Organisation {
        name: "Harbor Freight Co",
        role: Role::Editor,
    },
    Organisation {
        name: "Kestrel Studio",
        role: Role::Viewer,
    },
];

const REASON: &str = "text-muted-foreground ml-auto text-xs";

fn organisation_of(name: &str) -> &'static Organisation {
    let found = ORGANISATIONS
        .iter()
        .find(|organisation| organisation.name == name);
    found.unwrap_or(&ORGANISATIONS[0])
}

fn hint_of(organisation: &Organisation) -> String {
    let role = organisation.role.label();
    format!("{role} at {}", organisation.name)
}

#[component]
pub fn UserMenu08() -> impl IntoView {
    let chosen = RwSignal::new(ORGANISATIONS[0].name.to_string());
    let organisation = Signal::derive(move || organisation_of(&chosen.get()));
    let hint = Signal::derive(move || hint_of(organisation.get()));
    let cannot_invite = Signal::derive(move || !organisation.get().role.can_invite());
    let cannot_pay = Signal::derive(move || !organisation.get().role.can_pay());
    let options = || {
        let options = ORGANISATIONS.iter().map(|option| {
            view! {
                <DropdownMenuRadioItem value=option.name>
                    <CompanyMark seed=option.name size=CompanyMarkSize::Sm />
                    <span class="min-w-0 flex-1 truncate">{option.name}</span>
                    <span class="text-muted-foreground text-xs">{option.role.label()}</span>
                </DropdownMenuRadioItem>
            }
        });
        options.collect_view()
    };
    view! {
        <FaceStage>
            <DropdownMenu>
                <DropdownMenuTrigger class=FACE_TRIGGER>
                    <Face name="Naomi Adler" hint=hint />
                    <ChevronsUpDownIcon class=FACE_CHEVRON />
                </DropdownMenuTrigger>
                <DropdownMenuContent class="w-68">
                    <DropdownMenuLabel>"Work as"</DropdownMenuLabel>
                    <DropdownMenuRadioGroup
                        value=chosen
                        on_value_change=move |next: String| chosen.set(next)
                    >
                        {options()}
                    </DropdownMenuRadioGroup>
                    <DropdownMenuSeparator />
                    <DropdownMenuItem on_click=notice("The list of members would open here")>
                        <UsersIcon />
                        "Members"
                    </DropdownMenuItem>
                    <DropdownMenuItem
                        disabled=cannot_invite
                        on_click=notice("The invitation form would open here")
                    >
                        <UserRoundPlusIcon />
                        "Invite"
                        <Show when=move || cannot_invite.get()>
                            <span class=REASON>"Editors only"</span>
                        </Show>
                    </DropdownMenuItem>
                    <DropdownMenuItem
                        disabled=cannot_pay
                        on_click=notice("Billing would open here")
                    >
                        <CreditCardIcon />
                        "Billing"
                        <Show when=move || cannot_pay.get()>
                            <span class=REASON>"Owner only"</span>
                        </Show>
                    </DropdownMenuItem>
                </DropdownMenuContent>
            </DropdownMenu>
            <LiveRegion message=hint />
        </FaceStage>
    }
}
