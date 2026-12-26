use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::{CheckIcon, ChevronsUpDownIcon};
use ndekoui_leptos::position::Align;
use ndekoui_leptos::toast::{self, ToastAction, ToastOptions};

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::mesh_tile::{MeshTile, MeshTileSize};
use crate::components::ui::popover::{OpenChangeReason, Popover, PopoverContent, PopoverTrigger};
use crate::components::workspace_switcher::parts::workspace::{
    SWITCH_CHEVRON, SWITCH_TRIGGER, WorkspaceFace, count_text,
};

#[derive(Clone, Copy, PartialEq, Eq)]
struct Invitation {
    name: &'static str,
    host: &'static str,
}

const INVITATIONS: [Invitation; 2] = [
    Invitation {
        name: "Lumen Books",
        host: "Rosa Lind",
    },
    Invitation {
        name: "Northlight Dental",
        host: "Mika Sorel",
    },
];

const OWN: [&str; 2] = ["Halden", "Kestrel Studio"];

const ROW: &str = "hover:bg-foreground/5 focus-visible:ring-ring/25 flex h-8 w-full items-center gap-2.5 rounded-md px-2 text-left text-[13px] outline-none transition-colors duration-150 focus-visible:ring-[3px] [&_svg]:size-4 [&_svg]:shrink-0";

const HEADING: &str = "text-muted-foreground px-2 pt-2 pb-1 text-xs font-medium";

const INVITATION: &str = "flex items-center gap-2.5 px-2 py-1.5 transition-opacity duration-200 starting:opacity-0 motion-reduce:transition-none";

const DOT: &str = "bg-primary ring-card absolute top-1.5 left-8 size-2.5 rounded-full ring-2";

fn hint_of(waiting: u32) -> String {
    if waiting == 0 {
        return "No invitation waiting".to_string();
    }
    count_text(waiting, "invitation", "invitations")
}

#[component]
fn InvitationRow(
    invitation: Invitation,
    on_accept: Callback<Invitation>,
    on_decline: Callback<Invitation>,
) -> impl IntoView {
    view! {
        <li class=INVITATION>
            <MeshTile seed=invitation.name class="size-7 rounded-md" />
            <div class="min-w-0 flex-1">
                <p class="truncate text-[13px] font-medium">{invitation.name}</p>
                <p class="text-muted-foreground truncate text-xs">"From " {invitation.host}</p>
            </div>
            <Button
                variant=ButtonVariant::Ghost
                size=ButtonSize::Sm
                attr:aria-label=format!("Decline {}", invitation.name)
                on_click=move |_: ev::MouseEvent| on_decline.run(invitation)
            >
                "Decline"
            </Button>
            <Button
                variant=ButtonVariant::Outline
                size=ButtonSize::Sm
                attr:aria-label=format!("Join {}", invitation.name)
                on_click=move |_: ev::MouseEvent| on_accept.run(invitation)
            >
                "Join"
            </Button>
        </li>
    }
}

#[component]
fn OwnRow(
    name: &'static str,
    chosen: RwSignal<&'static str>,
    is_open: RwSignal<bool>,
) -> impl IntoView {
    let is_chosen = move || chosen.get() == name;
    let choose = move |_: ev::MouseEvent| {
        chosen.set(name);
        is_open.set(false);
    };
    view! {
        <button
            type="button"
            class=ROW
            aria-pressed=move || is_chosen().to_string()
            on:click=choose
        >
            <MeshTile seed=name size=MeshTileSize::Sm class="size-5 rounded-sm" />
            <span class="min-w-0 flex-1 truncate">{name}</span>
            <Show when=is_chosen>
                <CheckIcon />
            </Show>
        </button>
    }
}

#[component]
pub fn WorkspaceSwitcher06() -> impl IntoView {
    let own = RwSignal::new(OWN.to_vec());
    let waiting = RwSignal::new(INVITATIONS.to_vec());
    let chosen = RwSignal::new(OWN[0]);
    let is_open = RwSignal::new(false);
    let name = Signal::derive(move || chosen.get().to_string());
    let hint = Signal::derive(move || {
        let count = waiting.with(Vec::len) as u32;
        hint_of(count)
    });
    let has_waiting = Memo::new(move |_| !waiting.with(Vec::is_empty));
    let accept = Callback::new(move |invitation: Invitation| {
        waiting.update(|waiting| waiting.retain(|other| *other != invitation));
        own.update(|own| own.push(invitation.name));
        toast::success("You joined the workspace", ToastOptions::new());
    });
    let decline = Callback::new(move |invitation: Invitation| {
        waiting.update(|waiting| waiting.retain(|other| *other != invitation));
        let undo = ToastAction::new("Undo", move |_: &ev::MouseEvent| {
            waiting.update(|waiting| waiting.push(invitation));
        });
        toast::message("Invitation declined", ToastOptions::new().action(undo));
    });
    view! {
        <div class="relative w-full max-w-72">
            <Popover
                open=is_open
                on_open_change=move |(next, _): (bool, OpenChangeReason)| is_open.set(next)
            >
                <PopoverTrigger class=SWITCH_TRIGGER>
                    <WorkspaceFace name=name hint=hint />
                    <ChevronsUpDownIcon class=SWITCH_CHEVRON />
                    <Show when=move || has_waiting.get()>
                        <span aria-hidden="true" class=DOT></span>
                    </Show>
                </PopoverTrigger>
                <PopoverContent
                    align=Align::Start
                    class="w-80 max-w-[calc(100vw-2rem)] p-1"
                >
                    <div role="group" aria-label="Your workspaces">
                        <For each=move || own.get() key=|name| *name let:name>
                            <OwnRow name=name chosen=chosen is_open=is_open />
                        </For>
                    </div>
                    <Show when=move || has_waiting.get()>
                        <p class=HEADING>"Invitations"</p>
                        <ul>
                            <For
                                each=move || waiting.get()
                                key=|invitation| invitation.name
                                let:invitation
                            >
                                <InvitationRow
                                    invitation=invitation
                                    on_accept=accept
                                    on_decline=decline
                                />
                            </For>
                        </ul>
                    </Show>
                </PopoverContent>
            </Popover>
            <LiveRegion message=hint />
        </div>
    }
}
