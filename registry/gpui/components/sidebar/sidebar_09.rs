use gpui::{ClickEvent, FocusHandle, KeyDownEvent};
use ndekoui_gpui::control::stop_propagation;
use ndekoui_gpui::html::WebKey;
use ndekoui_gpui::icons::{
    CheckIcon, EllipsisIcon, MessageCircleIcon, NoteEditIcon, PencilIcon, PinIcon, PinOffIcon,
    Trash2Icon,
};
use ndekoui_gpui::position::Align;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::toast::{ToastAction, ToastOptions};
use ndekoui_gpui::{control, html, toast};

use crate::components::sidebar::parts::demo::{DemoFrame, PageBar};
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuItemVariant,
    DropdownMenuSeparator, DropdownMenuTrigger,
};
use crate::components::ui::input::Input;
use crate::components::ui::sidebar::{
    Sidebar, SidebarBreakpoint, SidebarContent, SidebarGroup, SidebarGroupLabel, SidebarHeader,
    SidebarInset, SidebarMenu, SidebarMenuButton, SidebarMenuItem, SidebarProvider, sidebar_action,
    sidebar_action_on_hover,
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

fn entering_look() -> Look {
    Look::new()
        .transition(Moves::OPACITY, 200, Curve::Default)
        .motion_reduce(|look| look.no_transition())
        .starting(|look| look.opacity(0.0))
}

fn no_chat_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .px_4()
        .py_8()
        .text_center()
        .text_size(px(13.0))
}

fn welcome_look() -> Look {
    Look::new()
        .flex()
        .flex_1()
        .flex_col()
        .items_center()
        .justify_center()
        .gap_2()
        .px_6()
        .pb_12()
        .text_center()
}

async fn focus_field(event: FocusHandle) {
    control::focus(&event);
}

struct RenameField {
    key: Key,
    title: String,
    on_save: EventHandler<String>,
    on_cancel: EventHandler<()>,
}

component!(RenameField);

impl RenameField {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            title: String::new(),
            on_save: Callback::new(|_| {}),
            on_cancel: Callback::new(|_| {}),
        }
    }

    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = title.into();
        self
    }

    pub fn on_save(mut self, on_save: impl Fn(String) + 'static) -> Self {
        self.on_save = Callback::new(on_save);
        self
    }

    pub fn on_cancel(mut self, on_cancel: impl Fn(()) + 'static) -> Self {
        self.on_cancel = Callback::new(on_cancel);
        self
    }
}

impl RenderOnce for RenameField {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            title,
            on_save,
            on_cancel,
            ..
        } = self;

        let draft = use_signal(window, cx, || title);
        let follow_keys = {
            let draft = draft.clone();
            let on_save = on_save.clone();
            move |event: KeyDownEvent| match html::key_of(&event) {
                WebKey::Enter => on_save.call(draft()),
                WebKey::Escape => {
                    stop_propagation();
                    on_cancel.call(());
                }
                _ => {}
            }
        };
        div()
            .look(Look::new().relative().flex().items_center())
            .child(
                Input::new()
                    .look(Look::new().h_8().pr_8().pl_2())
                    .aria_label("Chat title")
                    .value(draft())
                    .on_value_change({
                        let draft = draft.clone();
                        move |text: String| draft.set(text)
                    })
                    .on_key_down(follow_keys)
                    .on_mounted(move |event: FocusHandle| {
                        spawn(focus_field(event));
                    }),
            )
            .child(
                html::button()
                    .look(sidebar_action())
                    .aria_label("Save the title")
                    .on_click(move |_| on_save.call(draft()))
                    .child(CheckIcon::new()),
            )
    }
}

struct ChatRow {
    key: Key,
    chat: Chat,
    chats: Signal<Vec<Chat>>,
    active: Signal<Option<u32>>,
    editing: Signal<Option<u32>>,
}

component!(ChatRow);

impl ChatRow {
    #[track_caller]
    pub fn new(
        chat: Chat,
        chats: Signal<Vec<Chat>>,
        active: Signal<Option<u32>>,
        editing: Signal<Option<u32>>,
    ) -> Self {
        Self {
            key: Key::here(),
            chat,
            chats,
            active,
            editing,
        }
    }
}

impl RenderOnce for ChatRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            chat,
            chats,
            active,
            editing,
            ..
        } = self;

        let chats = chats;
        let active = active;
        let editing = editing;
        let id = chat.id;
        let is_editing = editing() == Some(id);
        let action_look = cn([sidebar_action(), sidebar_action_on_hover()]);
        let start_rename = {
            let editing = editing.clone();
            let id = id.clone();
            move |_: ClickEvent| {
                editing.set(Some(id));
            }
        };
        let pin = {
            let chats = chats.clone();
            let id = id.clone();
            move |_: ClickEvent| {
                flip_pin(&mut chats.write(), id);
            }
        };
        let delete = {
            let active = active.clone();
            let chats = chats.clone();
            let id = id.clone();
            move |_: ClickEvent| {
                let Some((index, removed)) = take_out(&mut chats.write(), id) else {
                    return;
                };
                if active() == Some(id) {
                    active.set(None);
                }
                let restore = {
                    let chats = chats.clone();
                    move |_: &ClickEvent| {
                        let chats = chats;
                        put_back(&mut chats.write(), index, removed.clone());
                    }
                };
                let undo = ToastAction::new("Undo", restore);
                toast::message("Chat deleted", ToastOptions::new().action(undo));
            }
        };
        if is_editing {
            return SidebarMenuItem::new()
                .child(
                    RenameField::new()
                        .title(chat.title.clone())
                        .on_save({
                            let editing = editing.clone();
                            move |title: String| {
                                rename(&mut chats.write(), id, &title);
                                editing.set(None);
                            }
                        })
                        .on_cancel(move |()| editing.set(None)),
                )
                .into_any_element();
        }
        SidebarMenuItem::new()
            .look(entering_look())
            .child(
                SidebarMenuButton::new()
                    .look(Look::new().pr_9().font_weight(FontWeight::NORMAL))
                    .is_active(active() == Some(id))
                    .on_click(move |_| active.set(Some(id)))
                    .child(
                        div()
                            .look(Look::new().min_w_0().flex_1().truncate())
                            .child(chat.title.clone()),
                    ),
            )
            .child(
                DropdownMenu::new()
                    .child(
                        DropdownMenuTrigger::new()
                            .look(action_look)
                            .aria_label(format!("Actions for {}", chat.title))
                            .child(EllipsisIcon::new()),
                    )
                    .child(
                        DropdownMenuContent::new()
                            .look(Look::new().w(rems(9.0)))
                            .align(Align::End)
                            .child(
                                DropdownMenuItem::new()
                                    .on_click(start_rename)
                                    .child(PencilIcon::new())
                                    .child("Rename"),
                            )
                            .child(
                                DropdownMenuItem::new()
                                    .on_click(pin)
                                    .map(|parent| {
                                        if chat.is_pinned {
                                            return parent.child(PinOffIcon::new());
                                        }
                                        parent.child(PinIcon::new())
                                    })
                                    .child(pin_label_of(chat.is_pinned)),
                            )
                            .child(DropdownMenuSeparator::new())
                            .child(
                                DropdownMenuItem::new()
                                    .variant(DropdownMenuItemVariant::Destructive)
                                    .on_click(delete)
                                    .child(Trash2Icon::new())
                                    .child("Delete"),
                            ),
                    ),
            )
            .into_any_element()
    }
}

pub struct Sidebar09 {
    key: Key,
}

component!(Sidebar09);
ndekoui_gpui::default_new!(Sidebar09);

#[allow(dead_code)]
impl Sidebar09 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Sidebar09 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let chats = use_signal(window, cx, first_chats);
        let last_id = use_signal(window, cx, || chats.peek().len() as u32);
        let active = use_signal(window, cx, || Some(2_u32));
        let editing = use_signal(window, cx, || None::<u32>);
        let is_empty = chats.read().is_empty();
        let open_title = title_of(&chats.read(), active());
        let bar_title = open_title.clone().unwrap_or_else(|| "New chat".to_string());
        let start_chat = {
            let active = active.clone();
            let chats = chats.clone();
            move |_: ClickEvent| {
                let id = last_id() + 1;
                last_id.set(id);
                chats
                    .write()
                    .insert(0, chat(id, "Untitled chat", Group::Today));
                active.set(Some(id));
            }
        };
        DemoFrame::new().child(
            SidebarProvider::new()
                .look(Look::new().h_full())
                .contained(true)
                .breakpoint(SidebarBreakpoint::Compact)
                .child(
                    Sidebar::new()
                        .label("Chats")
                        .child(
                            SidebarHeader::new().child(
                                SidebarMenu::new().child(
                                    SidebarMenuItem::new().child(
                                        SidebarMenuButton::new()
                                            .on_click(start_chat)
                                            .child(NoteEditIcon::new())
                                            .child("New chat"),
                                    ),
                                ),
                            ),
                        )
                        .child(
                            SidebarContent::new()
                                .when(is_empty, |parent| {
                                    parent.child(
                                        div()
                                            .look(no_chat_look())
                                            .child("Your chats will be listed here"),
                                    )
                                })
                                .children(Group::ALL.into_iter().filter_map(|group| {
                                    (!chats_in(&chats.read(), group).is_empty()).then(|| {
                                        SidebarGroup::new()
                                            .key(group.label())
                                            .look(Look::new().py_1())
                                            .child(SidebarGroupLabel::new().child(group.label()))
                                            .child(SidebarMenu::new().children(
                                                chats_in(&chats.read(), group).into_iter().map(
                                                    |row| {
                                                        ChatRow::new(
                                                            row.clone(),
                                                            chats,
                                                            active,
                                                            editing,
                                                        )
                                                        .key(row.id.to_string())
                                                    },
                                                ),
                                            ))
                                    })
                                })),
                        ),
                )
                .child(
                    SidebarInset::new()
                        .child(PageBar::new().title(bar_title))
                        .child(
                            div()
                                .look(welcome_look())
                                .child(MessageCircleIcon::new().look(
                                    Look::new().text_color(theme().muted_foreground).size_5(),
                                ))
                                .map(|parent| {
                                    if open_title.is_some() {
                                        return parent.child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .text_size(px(13.0))
                                                        .font_weight(FontWeight::MEDIUM),
                                                )
                                                .child("The conversation would open here"),
                                        );
                                    }
                                    parent.child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_size(px(13.0))
                                                    .font_weight(FontWeight::MEDIUM),
                                            )
                                            .child("Pick a chat or start a new one"),
                                    )
                                }),
                        ),
                ),
        )
    }
}
