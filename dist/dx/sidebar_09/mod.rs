use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{
    CheckIcon, EllipsisIcon, MessageCircleIcon, NoteEditIcon, PencilIcon, PinIcon, PinOffIcon,
    Trash2Icon,
};
use ndekoui_dioxus::position::Align;
use ndekoui_dioxus::toast::{self, ToastAction, ToastOptions};

use crate::components::sidebar_09::parts::demo::{DemoFrame, PageBar};
use crate::components::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuItemVariant,
    DropdownMenuSeparator, DropdownMenuTrigger,
};
use crate::components::input::Input;
use crate::components::sidebar::{
    SIDEBAR_ACTION, SIDEBAR_ACTION_ON_HOVER, Sidebar, SidebarBreakpoint, SidebarContent,
    SidebarGroup, SidebarGroupLabel, SidebarHeader, SidebarInset, SidebarMenu, SidebarMenuButton,
    SidebarMenuItem, SidebarProvider,
};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Group {
    Pinned,
    Today,
    Yesterday,
    LastWeek,
}

impl Group {
    const ALL: [Self; 4] = [Self::Pinned, Self::Today, Self::Yesterday, Self::LastWeek];

    fn label(self) -> &'static str {
        match self {
            Self::Pinned => "Pinned",
            Self::Today => "Today",
            Self::Yesterday => "Yesterday",
            Self::LastWeek => "Last week",
        }
    }
}

#[derive(Clone, PartialEq)]
struct Chat {
    id: u32,
    title: String,
    day: Group,
    is_pinned: bool,
}

fn chat(id: u32, title: &str, day: Group) -> Chat {
    Chat {
        id,
        title: title.to_string(),
        day,
        is_pinned: false,
    }
}

fn first_chats() -> Vec<Chat> {
    let mut plan = chat(1, "Launch plan for the store", Group::LastWeek);
    plan.is_pinned = true;
    vec![
        plan,
        chat(2, "Reply to a late delivery", Group::Today),
        chat(3, "Names for the autumn range", Group::Today),
        chat(4, "Explain a balance sheet", Group::Yesterday),
        chat(5, "Regex for order numbers", Group::Yesterday),
        chat(6, "Packing list, trade fair", Group::LastWeek),
    ]
}

fn group_of(chat: &Chat) -> Group {
    if chat.is_pinned {
        return Group::Pinned;
    }
    chat.day
}

fn chats_in(chats: &[Chat], group: Group) -> Vec<Chat> {
    let found = chats.iter().filter(|chat| group_of(chat) == group);
    found.cloned().collect()
}

fn next_id_of(chats: &[Chat]) -> u32 {
    let highest = chats.iter().map(|chat| chat.id).max();
    highest.unwrap_or_default() + 1
}

fn title_of(chats: &[Chat], id: Option<u32>) -> Option<String> {
    let id = id?;
    let found = chats.iter().find(|chat| chat.id == id)?;
    Some(found.title.clone())
}

fn rename(chats: &mut [Chat], id: u32, title: &str) {
    let trimmed = title.trim();
    if trimmed.is_empty() {
        return;
    }
    for chat in chats.iter_mut() {
        if chat.id == id {
            chat.title = trimmed.to_string();
        }
    }
}

fn flip_pin(chats: &mut [Chat], id: u32) {
    for chat in chats.iter_mut() {
        if chat.id == id {
            chat.is_pinned = !chat.is_pinned;
        }
    }
}

fn take_out(chats: &mut Vec<Chat>, id: u32) -> Option<(usize, Chat)> {
    let index = chats.iter().position(|chat| chat.id == id)?;
    let removed = chats.remove(index);
    Some((index, removed))
}

fn put_back(chats: &mut Vec<Chat>, index: usize, chat: Chat) {
    let place = index.min(chats.len());
    chats.insert(place, chat);
}

fn pin_label_of(is_pinned: bool) -> &'static str {
    if is_pinned {
        return "Unpin";
    }
    "Pin"
}

const ENTERING: &str =
    "transition-opacity duration-200 starting:opacity-0 motion-reduce:transition-none";

const NO_CHAT: &str = "text-muted-foreground px-4 py-8 text-center text-[13px]";

const WELCOME: &str =
    "flex flex-1 flex-col items-center justify-center gap-2 px-6 pb-12 text-center";

async fn focus_field(event: MountedEvent) {
    let _ = event.set_focus(true).await;
}

#[component]
fn RenameField(
    title: String,
    on_save: EventHandler<String>,
    on_cancel: EventHandler<()>,
) -> Element {
    let mut draft = use_signal(|| title);
    let follow_keys = move |event: KeyboardEvent| match event.key() {
        Key::Enter => on_save.call(draft()),
        Key::Escape => {
            event.stop_propagation();
            on_cancel.call(());
        }
        _ => {}
    };
    rsx! {
        div { class: "relative flex items-center",
            Input {
                class: "h-8 pr-8 pl-2",
                aria_label: "Chat title",
                value: draft(),
                on_value_change: move |text: String| draft.set(text),
                onkeydown: follow_keys,
                onmounted: move |event: MountedEvent| {
                    spawn(focus_field(event));
                },
            }
            button {
                r#type: "button",
                class: SIDEBAR_ACTION,
                aria_label: "Save the title",
                onclick: move |_| on_save.call(draft()),
                CheckIcon {}
            }
        }
    }
}

#[component]
fn ChatRow(
    chat: Chat,
    chats: Signal<Vec<Chat>>,
    active: Signal<Option<u32>>,
    editing: Signal<Option<u32>>,
) -> Element {
    let mut chats = chats;
    let mut active = active;
    let mut editing = editing;
    let id = chat.id;
    let is_editing = editing() == Some(id);
    let action_class = cn(&[SIDEBAR_ACTION, SIDEBAR_ACTION_ON_HOVER]);
    let start_rename = move |_: MouseEvent| {
        editing.set(Some(id));
    };
    let pin = move |_: MouseEvent| {
        flip_pin(&mut chats.write(), id);
    };
    let delete = move |_: MouseEvent| {
        let Some((index, removed)) = take_out(&mut chats.write(), id) else {
            return;
        };
        if active() == Some(id) {
            active.set(None);
        }
        let restore = move |_: &MouseEvent| {
            let mut chats = chats;
            put_back(&mut chats.write(), index, removed.clone());
        };
        let undo = ToastAction::new("Undo", restore);
        toast::message("Chat deleted", ToastOptions::new().action(undo));
    };
    if is_editing {
        return rsx! {
            SidebarMenuItem {
                RenameField {
                    title: chat.title.clone(),
                    on_save: move |title: String| {
                        rename(&mut chats.write(), id, &title);
                        editing.set(None);
                    },
                    on_cancel: move |()| editing.set(None),
                }
            }
        };
    }
    rsx! {
        SidebarMenuItem { class: ENTERING,
            SidebarMenuButton {
                is_active: active() == Some(id),
                class: "pr-9 font-normal",
                onclick: move |_| active.set(Some(id)),
                span { class: "min-w-0 flex-1 truncate", "{chat.title}" }
            }
            DropdownMenu {
                DropdownMenuTrigger { class: action_class, aria_label: "Actions for {chat.title}",
                    EllipsisIcon {}
                }
                DropdownMenuContent { align: Align::End, class: "w-36",
                    DropdownMenuItem { onclick: start_rename,
                        PencilIcon {}
                        "Rename"
                    }
                    DropdownMenuItem { onclick: pin,
                        if chat.is_pinned {
                            PinOffIcon {}
                        } else {
                            PinIcon {}
                        }
                        "{pin_label_of(chat.is_pinned)}"
                    }
                    DropdownMenuSeparator {}
                    DropdownMenuItem { variant: DropdownMenuItemVariant::Destructive, onclick: delete,
                        Trash2Icon {}
                        "Delete"
                    }
                }
            }
        }
    }
}

#[component]
pub fn Sidebar09() -> Element {
    let mut chats = use_signal(first_chats);
    let mut active = use_signal(|| Some(2_u32));
    let editing = use_signal(|| None::<u32>);
    let is_empty = chats.read().is_empty();
    let open_title = title_of(&chats.read(), active());
    let bar_title = open_title.clone().unwrap_or_else(|| "New chat".to_string());
    let start_chat = move |_: MouseEvent| {
        let id = next_id_of(&chats.peek());
        chats
            .write()
            .insert(0, chat(id, "Untitled chat", Group::Today));
        active.set(Some(id));
    };
    rsx! {
        DemoFrame {
            SidebarProvider { contained: true, breakpoint: SidebarBreakpoint::Compact, class: "h-full",
                Sidebar { label: "Chats",
                    SidebarHeader {
                        SidebarMenu {
                            SidebarMenuItem {
                                SidebarMenuButton { onclick: start_chat,
                                    NoteEditIcon {}
                                    "New chat"
                                }
                            }
                        }
                    }
                    SidebarContent {
                        if is_empty {
                            p { class: NO_CHAT, "Your chats will be listed here" }
                        }
                        for group in Group::ALL {
                            if !chats_in(&chats.read(), group).is_empty() {
                                SidebarGroup { key: "{group.label()}", class: "py-1",
                                    SidebarGroupLabel { "{group.label()}" }
                                    SidebarMenu {
                                        for row in chats_in(&chats.read(), group) {
                                            ChatRow { key: "{row.id}", chat: row, chats, active, editing }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                SidebarInset {
                    PageBar { title: bar_title }
                    div { class: WELCOME,
                        MessageCircleIcon { class: "text-muted-foreground size-5" }
                        if open_title.is_some() {
                            p { class: "text-[13px] font-medium", "The conversation would open here" }
                        } else {
                            p { class: "text-[13px] font-medium", "Pick a chat or start a new one" }
                        }
                    }
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
