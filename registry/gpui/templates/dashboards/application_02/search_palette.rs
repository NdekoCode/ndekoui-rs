use ndekoui_gpui::html;
use ndekoui_gpui::icons::SearchIcon;
use ndekoui_gpui::prelude::*;

use crate::components::lib::recipes::control_recipe;
use crate::components::ui::command::{
    CommandDialog, CommandEmpty, CommandGroup, CommandInput, CommandItem, CommandList,
};
use crate::components::ui::kbd::Kbd;

use super::data::{NavGroup, PageId};

fn search_trigger_look() -> Look {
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
            on_open: Callback::new(|_| {}),
        }
    }

    pub fn on_open(mut self, on_open: impl Fn(()) + 'static) -> Self {
        self.on_open = Callback::new(on_open);
        self
    }
}

impl RenderOnce for SearchTrigger {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { on_open, .. } = self;

        let looks = cn([control_recipe(), search_trigger_look()]);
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
    }
}

pub struct CommandPalette {
    key: Key,
    open: bool,
    on_open_change: EventHandler<bool>,
    groups: &'static [NavGroup],
    on_navigate: EventHandler<PageId>,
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
}

impl RenderOnce for CommandPalette {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            open,
            on_open_change,
            groups,
            on_navigate,
            ..
        } = self;

        CommandDialog::new()
            .open(open)
            .on_open_change({
                let on_open_change = on_open_change.clone();
                move |event| on_open_change.call(event)
            })
            .title("Search")
            .description("Go to a report")
            .child(CommandInput::new().placeholder("Go to a report"))
            .child(
                CommandList::new()
                    .child(CommandEmpty::new().child("Nothing matches. Try the name of a report."))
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
