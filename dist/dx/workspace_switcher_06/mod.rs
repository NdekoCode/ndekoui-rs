use dioxus::prelude::*;
use ndekoui_dioxus::icons::{CheckIcon, ChevronsUpDownIcon};
use ndekoui_dioxus::position::Align;
use ndekoui_dioxus::toast::{self, ToastAction, ToastOptions};

use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::live_region::LiveRegion;
use crate::components::mesh_tile::{MeshTile, MeshTileSize};
use crate::components::popover::{OpenChangeReason, Popover, PopoverContent, PopoverTrigger};
use crate::components::workspace_switcher_06::parts::workspace::{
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
    on_accept: EventHandler<Invitation>,
    on_decline: EventHandler<Invitation>,
) -> Element {
    rsx! {
        li { class: INVITATION,
            MeshTile { seed: invitation.name, class: "size-7 rounded-md" }
            div { class: "min-w-0 flex-1",
                p { class: "truncate text-[13px] font-medium", "{invitation.name}" }
                p { class: "text-muted-foreground truncate text-xs", "From {invitation.host}" }
            }
            Button {
                variant: ButtonVariant::Ghost,
                size: ButtonSize::Sm,
                aria_label: "Decline {invitation.name}",
                onclick: move |_| on_decline.call(invitation),
                "Decline"
            }
            Button {
                variant: ButtonVariant::Outline,
                size: ButtonSize::Sm,
                aria_label: "Join {invitation.name}",
                onclick: move |_| on_accept.call(invitation),
                "Join"
            }
        }
    }
}

#[component]
pub fn WorkspaceSwitcher06() -> Element {
    let mut own = use_signal(|| OWN.to_vec());
    let mut waiting = use_signal(|| INVITATIONS.to_vec());
    let mut chosen = use_signal(|| OWN[0]);
    let mut is_open = use_signal(|| false);
    let hint = hint_of(waiting.read().len() as u32);
    let has_waiting = !waiting.read().is_empty();
    let accept = move |invitation: Invitation| {
        waiting.write().retain(|other| *other != invitation);
        own.write().push(invitation.name);
        toast::success("You joined the workspace", ToastOptions::new());
    };
    let decline = move |invitation: Invitation| {
        waiting.write().retain(|other| *other != invitation);
        let undo = ToastAction::new("Undo", move |_: &MouseEvent| {
            let mut waiting = waiting;
            waiting.write().push(invitation);
        });
        toast::message("Invitation declined", ToastOptions::new().action(undo));
    };
    rsx! {
        div { class: "relative w-full max-w-72",
            Popover {
                open: is_open(),
                on_open_change: move |(next, _): (bool, OpenChangeReason)| is_open.set(next),
                PopoverTrigger { class: SWITCH_TRIGGER,
                    WorkspaceFace { name: chosen(), hint: hint.clone() }
                    ChevronsUpDownIcon { class: SWITCH_CHEVRON }
                    if has_waiting {
                        span { aria_hidden: "true", class: DOT }
                    }
                }
                PopoverContent { align: Align::Start, class: "w-80 max-w-[calc(100vw-2rem)] p-1",
                    div { role: "group", aria_label: "Your workspaces",
                        for name in own() {
                            button {
                                key: "{name}",
                                r#type: "button",
                                class: ROW,
                                aria_pressed: (chosen() == name).to_string(),
                                onclick: move |_| {
                                    chosen.set(name);
                                    is_open.set(false);
                                },
                                MeshTile { seed: name, size: MeshTileSize::Sm, class: "size-5 rounded-sm" }
                                span { class: "min-w-0 flex-1 truncate", "{name}" }
                                if chosen() == name {
                                    CheckIcon {}
                                }
                            }
                        }
                    }
                    if has_waiting {
                        p { class: HEADING, "Invitations" }
                        ul {
                            for invitation in waiting() {
                                InvitationRow {
                                    key: "{invitation.name}",
                                    invitation,
                                    on_accept: accept,
                                    on_decline: decline,
                                }
                            }
                        }
                    }
                }
            }
            LiveRegion { message: hint }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
