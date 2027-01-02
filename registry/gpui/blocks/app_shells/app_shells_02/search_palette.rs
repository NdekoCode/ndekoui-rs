use ndekoui_gpui::html;
use ndekoui_gpui::icons::{CircleCheckIcon, SearchIcon};
use ndekoui_gpui::position::Side;
use ndekoui_gpui::prelude::*;

use crate::components::lib::recipes::control_recipe;
use crate::components::ui::command::{
    CommandDialog, CommandEmpty, CommandGroup, CommandInput, CommandItem, CommandList,
    CommandShortcut,
};
use crate::components::ui::kbd::Kbd;
use crate::components::ui::tooltip::{Tooltip, TooltipContent, TooltipTrigger};

use super::data::{NavGroup, PageId};

fn search_field_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .flex()
        .h_8()
        .min_w_0()
        .flex_1()
        .cursor_pointer()
        .items_center()
        .gap_2()
        .px_2p5()
        .text_left()
}

fn search_icon_button_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .flex()
        .size_8()
        .flex_shrink_0()
        .cursor_pointer()
        .items_center()
        .justify_center()
        .px_0()
}

fn heading_of(group: &NavGroup) -> &'static str {
    if let Some(team) = group.team {
        return team.name;
    }
    if let Some(label) = group.label {
        return label;
    }
    "Personal"
}

pub struct SearchTrigger {
    key: Key,
    is_collapsed: bool,
    on_open: EventHandler<()>,
}

component!(SearchTrigger);
ndekoui_gpui::default_new!(SearchTrigger);

#[allow(dead_code)]
impl SearchTrigger {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            is_collapsed: false,
            on_open: Callback::new(|_| {}),
        }
    }

    pub fn is_collapsed(mut self, is_collapsed: bool) -> Self {
        self.is_collapsed = is_collapsed;
        self
    }

    pub fn on_open(mut self, on_open: impl Fn(()) + 'static) -> Self {
        self.on_open = Callback::new(on_open);
        self
    }
}

impl RenderOnce for SearchTrigger {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            is_collapsed,
            on_open,
            ..
        } = self;

        if is_collapsed {
            let looks = cn([control_recipe(), search_icon_button_look()]);
            return Tooltip::new()
                .child(
                    TooltipTrigger::new()
                        .look(looks)
                        .plain(true)
                        .aria_label("Search")
                        .on_click(move |_| on_open.call(()))
                        .child(SearchIcon::new().look(Look::new().size_4())),
                )
                .child(
                    TooltipContent::new()
                        .look(Look::new().flex().items_center().gap_2())
                        .side(Side::Right)
                        .child("Search")
                        .child(Kbd::new().child("⌘K")),
                )
                .into_any_element();
        }
        let looks = cn([control_recipe(), search_field_look()]);
        html::button()
            .look(looks)
            .on_click(move |_| on_open.call(()))
            .child(SearchIcon::new().look(Look::new().size_4().flex_shrink_0()))
            .child(
                div()
                    .look(Look::new().min_w_0().flex_1().truncate())
                    .child("Search"),
            )
            .child(Kbd::new().child("⌘K"))
            .into_any_element()
    }
}

pub struct CommandPalette {
    key: Key,
    open: bool,
    on_open_change: EventHandler<bool>,
    groups: &'static [NavGroup],
    on_navigate: EventHandler<PageId>,
    on_create_task: EventHandler<()>,
}

component!(CommandPalette);

#[allow(dead_code)]
impl CommandPalette {
    #[track_caller]
    pub fn new(groups: &'static [NavGroup]) -> Self {
        Self {
            key: Key::here(),
            open: false,
            on_open_change: Callback::new(|_| {}),
            groups,
            on_navigate: Callback::new(|_| {}),
            on_create_task: Callback::new(|_| {}),
        }
    }

    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    pub fn on_open_change(mut self, on_open_change: impl Fn(bool) + 'static) -> Self {
        self.on_open_change = Callback::new(on_open_change);
        self
    }

    pub fn on_navigate(mut self, on_navigate: impl Fn(PageId) + 'static) -> Self {
        self.on_navigate = Callback::new(on_navigate);
        self
    }

    pub fn on_create_task(mut self, on_create_task: impl Fn(()) + 'static) -> Self {
        self.on_create_task = Callback::new(on_create_task);
        self
    }
}

impl RenderOnce for CommandPalette {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            open,
            on_open_change,
            groups,
            on_navigate,
            on_create_task,
            ..
        } = self;

        let create_task = {
            let on_open_change = on_open_change.clone();
            move |_: String| {
                on_open_change.call(false);
                on_create_task.call(());
            }
        };
        CommandDialog::new()
            .open(open)
            .on_open_change({
                let on_open_change = on_open_change.clone();
                move |event| on_open_change.call(event)
            })
            .title("Search")
            .description("Go to a page or run an action")
            .child(CommandInput::new().placeholder("Go to a page or run an action"))
            .child(
                CommandList::new()
                    .child(CommandEmpty::new().child("Nothing matches. Try the name of a page."))
                    .child(
                        CommandGroup::new().heading("Actions").child(
                            CommandItem::new()
                                .on_select(create_task)
                                .child(CircleCheckIcon::new())
                                .child("New task")
                                .child(CommandShortcut::new().child("C")),
                        ),
                    )
                    .children(groups.iter().map(|group| {
                        CommandGroup::new()
                            .key(group.id)
                            .heading(heading_of(group))
                            .children(group.items.iter().map(|item| {
                                CommandItem::new()
                                    .key(item.label)
                                    .value(format!("{} {}", group.id, item.label))
                                    .on_select({
                                        let item = item;
                                        let on_navigate = on_navigate.clone();
                                        let on_open_change = on_open_change.clone();
                                        move |_: String| {
                                            on_open_change.call(false);
                                            on_navigate.call(item.id);
                                        }
                                    })
                                    .child((item.icon).draw().into_any_element())
                                    .child(item.label)
                            }))
                    })),
            )
    }
}
