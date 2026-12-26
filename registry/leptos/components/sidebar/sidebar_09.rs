use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{
    CheckIcon, EllipsisIcon, MessageCircleIcon, NoteEditIcon, PencilIcon, PinIcon, PinOffIcon,
    Trash2Icon,
};
use ndekoui_leptos::position::Align;
use ndekoui_leptos::toast::{self, ToastAction, ToastOptions};

use crate::components::sidebar::parts::demo::{DemoFrame, PageBar};
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuItemVariant,
    DropdownMenuSeparator, DropdownMenuTrigger,
};
use crate::components::ui::input::Input;
use crate::components::ui::sidebar::{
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

#[component]
fn RenameField(title: String, on_save: Callback<String>, on_cancel: Callback<()>) -> impl IntoView {
    let draft = RwSignal::new(title);
    let field = NodeRef::<leptos::html::Input>::new();
    Effect::new(move |_| {
        if let Some(field) = field.get() {
            let _ = field.focus();
            field.select();
        }
    });
    let follow_keys = move |event: ev::KeyboardEvent| match event.key().as_str() {
        "Enter" => on_save.run(draft.get_untracked()),
        "Escape" => {
            event.stop_propagation();
            on_cancel.run(());
        }
        _ => {}
    };
    view! {
        <div class="relative flex items-center">
            <Input
                class="h-8 pr-8 pl-2"
                attr:aria-label="Chat title"
                value=draft
                on_value_change=move |text: String| draft.set(text)
                on:keydown=follow_keys
                node_ref=field
            />
            <button
                type="button"
                class=SIDEBAR_ACTION
                aria-label="Save the title"
                on:click=move |_| on_save.run(draft.get_untracked())
            >
                <CheckIcon />
            </button>
        </div>
    }
}

fn pin_icon(is_pinned: bool) -> AnyView {
    if is_pinned {
        return view! { <PinOffIcon /> }.into_any();
    }
    view! { <PinIcon /> }.into_any()
}

#[component]
fn ChatRow(
    chat: Chat,
    chats: RwSignal<Vec<Chat>>,
    active: RwSignal<Option<u32>>,
    editing: RwSignal<Option<u32>>,
) -> impl IntoView {
    let id = chat.id;
    let is_pinned = chat.is_pinned;
    let title = StoredValue::new(chat.title);
    let is_editing = Memo::new(move |_| editing.get() == Some(id));
    let is_active = Signal::derive(move || active.get() == Some(id));
    let action_class = StoredValue::new(cn(&[SIDEBAR_ACTION, SIDEBAR_ACTION_ON_HOVER]));
    let open = move |_: ev::MouseEvent| active.set(Some(id));
    let start_rename = move |_: ev::MouseEvent| {
        editing.set(Some(id));
    };
    let pin = move |_: ev::MouseEvent| {
        chats.update(|chats| flip_pin(chats, id));
    };
    let delete = move |_: ev::MouseEvent| {
        let taken = chats.try_update(|chats| take_out(chats, id)).flatten();
        let Some((index, removed)) = taken else {
            return;
        };
        if active.get_untracked() == Some(id) {
            active.set(None);
        }
        let restore = move |_: &ev::MouseEvent| {
            let restored = removed.clone();
            chats.update(|chats| put_back(chats, index, restored));
        };
        let undo = ToastAction::new("Undo", restore);
        toast::message("Chat deleted", ToastOptions::new().action(undo));
    };
    let save = Callback::new(move |title: String| {
        chats.update(|chats| rename(chats, id, &title));
        editing.set(None);
    });
    let cancel = Callback::new(move |()| editing.set(None));
    let field = move || {
        view! {
            <SidebarMenuItem>
                <RenameField title=title.get_value() on_save=save on_cancel=cancel />
            </SidebarMenuItem>
        }
    };
    let row = move || {
        view! {
            <SidebarMenuItem class=ENTERING>
                <SidebarMenuButton is_active=is_active class="pr-9 font-normal" on_click=open>
                    <span class="min-w-0 flex-1 truncate">{title.get_value()}</span>
                </SidebarMenuButton>
                <DropdownMenu>
                    <DropdownMenuTrigger
                        class=action_class.get_value()
                        attr:aria-label=format!("Actions for {}", title.get_value())
                    >
                        <EllipsisIcon />
                    </DropdownMenuTrigger>
                    <DropdownMenuContent align=Align::End class="w-36">
                        <DropdownMenuItem on_click=start_rename>
                            <PencilIcon />
                            "Rename"
                        </DropdownMenuItem>
                        <DropdownMenuItem on_click=pin>
                            {pin_icon(is_pinned)}
                            {pin_label_of(is_pinned)}
                        </DropdownMenuItem>
                        <DropdownMenuSeparator />
                        <DropdownMenuItem
                            variant=DropdownMenuItemVariant::Destructive
                            on_click=delete
                        >
                            <Trash2Icon />
                            "Delete"
                        </DropdownMenuItem>
                    </DropdownMenuContent>
                </DropdownMenu>
            </SidebarMenuItem>
        }
    };
    view! {
        <Show when=move || is_editing.get() fallback=row>
            {field()}
        </Show>
    }
}

#[component]
fn ChatGroup(
    group: Group,
    chats: RwSignal<Vec<Chat>>,
    active: RwSignal<Option<u32>>,
    editing: RwSignal<Option<u32>>,
) -> impl IntoView {
    let rows = Memo::new(move |_| chats.with(|chats| chats_in(chats, group)));
    let has_rows = move || rows.with(|rows| !rows.is_empty());
    view! {
        <Show when=has_rows>
            <SidebarGroup class="py-1">
                <SidebarGroupLabel>{group.label()}</SidebarGroupLabel>
                <SidebarMenu>
                    <For
                        each=move || rows.get()
                        key=|chat| (chat.id, chat.title.clone())
                        let:chat
                    >
                        <ChatRow chat=chat chats=chats active=active editing=editing />
                    </For>
                </SidebarMenu>
            </SidebarGroup>
        </Show>
    }
}

#[component]
pub fn Sidebar09() -> impl IntoView {
    let chats = RwSignal::new(first_chats());
    let active = RwSignal::new(Some(2_u32));
    let editing = RwSignal::new(None::<u32>);
    let is_empty = move || chats.with(Vec::is_empty);
    let open_title = Signal::derive(move || {
        let id = active.get();
        chats.with(|chats| title_of(chats, id))
    });
    let bar_title = Signal::derive(move || {
        let title = open_title.get();
        title.unwrap_or_else(|| "New chat".to_string())
    });
    let start_chat = move |_: ev::MouseEvent| {
        let id = chats.with_untracked(|chats| next_id_of(chats));
        chats.update(|chats| chats.insert(0, chat(id, "Untitled chat", Group::Today)));
        active.set(Some(id));
    };
    let groups = move || {
        let groups = Group::ALL.into_iter().map(move |group| {
            view! { <ChatGroup group=group chats=chats active=active editing=editing /> }
        });
        groups.collect_view()
    };
    let invitation = || {
        view! { <p class="text-[13px] font-medium">"Pick a chat or start a new one"</p> }
    };
    view! {
        <DemoFrame>
            <SidebarProvider contained=true breakpoint=SidebarBreakpoint::Compact class="h-full">
                <Sidebar label="Chats">
                    <SidebarHeader>
                        <SidebarMenu>
                            <SidebarMenuItem>
                                <SidebarMenuButton on_click=start_chat>
                                    <NoteEditIcon />
                                    "New chat"
                                </SidebarMenuButton>
                            </SidebarMenuItem>
                        </SidebarMenu>
                    </SidebarHeader>
                    <SidebarContent>
                        <Show when=is_empty>
                            <p class=NO_CHAT>"Your chats will be listed here"</p>
                        </Show>
                        {groups}
                    </SidebarContent>
                </Sidebar>
                <SidebarInset>
                    <PageBar title=bar_title />
                    <div class=WELCOME>
                        <MessageCircleIcon class="text-muted-foreground size-5" />
                        <Show when=move || open_title.get().is_some() fallback=invitation>
                            <p class="text-[13px] font-medium">"The conversation would open here"</p>
                        </Show>
                    </div>
                </SidebarInset>
            </SidebarProvider>
        </DemoFrame>
    }
}
