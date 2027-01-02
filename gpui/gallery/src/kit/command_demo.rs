use ndekoui_gpui::icons::{
    CommandIcon, FolderIcon, InboxIcon, PlusIcon, SettingsIcon, UserRoundPlusIcon,
};
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::command::{
    Command, CommandDialog, CommandEmpty, CommandGroup, CommandInput, CommandItem, CommandList,
    CommandSeparator, CommandShortcut,
};

struct CommandEntries {
    key: Key,
    on_run: Option<EventHandler<String>>,
}

component!(CommandEntries);

impl CommandEntries {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            on_run: None,
        }
    }

    pub fn on_run(mut self, on_run: impl Fn(String) + 'static) -> Self {
        self.on_run = Some(Callback::new(on_run));
        self
    }
}

impl RenderOnce for CommandEntries {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { on_run, .. } = self;

        CommandList::new()
            .child(CommandEmpty::new().child("No command matches your search."))
            .child(
                CommandGroup::new()
                    .heading("Tasks")
                    .child(
                        CommandItem::new()
                            .when_some(on_run.clone(), |parent, on_select| {
                                parent.on_select(move |event| on_select.call(event))
                            })
                            .child(PlusIcon::new())
                            .child("Create task")
                            .child(CommandShortcut::new().child("C")),
                    )
                    .child(
                        CommandItem::new()
                            .when_some(on_run.clone(), |parent, on_select| {
                                parent.on_select(move |event| on_select.call(event))
                            })
                            .child(UserRoundPlusIcon::new())
                            .child("Assign to me")
                            .child(CommandShortcut::new().child("I")),
                    ),
            )
            .child(CommandSeparator::new())
            .child(
                CommandGroup::new()
                    .heading("Go to")
                    .child(
                        CommandItem::new()
                            .when_some(on_run.clone(), |parent, on_select| {
                                parent.on_select(move |event| on_select.call(event))
                            })
                            .child(InboxIcon::new())
                            .child("Inbox"),
                    )
                    .child(
                        CommandItem::new()
                            .when_some(on_run.clone(), |parent, on_select| {
                                parent.on_select(move |event| on_select.call(event))
                            })
                            .child(FolderIcon::new())
                            .child("Projects"),
                    )
                    .child(
                        CommandItem::new()
                            .when_some(on_run, |parent, on_select| {
                                parent.on_select(move |event| on_select.call(event))
                            })
                            .child(SettingsIcon::new())
                            .child("Settings"),
                    ),
            )
    }
}

pub struct CommandDemo {
    key: Key,
}

component!(CommandDemo);
ndekoui_gpui::default_new!(CommandDemo);

#[allow(dead_code)]
impl CommandDemo {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for CommandDemo {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let is_palette_open = use_signal(window, cx, || false);
        let close_palette = move |_: String| is_palette_open.set(false);
        div()
            .look(
                Look::new()
                    .flex()
                    .w_full()
                    .flex_col()
                    .items_center()
                    .gap_4(),
            )
            .child(
                Command::new()
                    .look(
                        Look::new()
                            .ring(theme().hairline, theme().border)
                            .w_full()
                            .max_w_96()
                            .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04))
                                .blur_radius(px(2.0))]),
                    )
                    .child(CommandInput::new().placeholder("Search commands"))
                    .child(CommandEntries::new()),
            )
            .child(
                Button::new()
                    .variant(ButtonVariant::Outline)
                    .on_click(move |_| is_palette_open.set(true))
                    .child(CommandIcon::new())
                    .child("Open the palette"),
            )
            .child(
                CommandDialog::new()
                    .open(is_palette_open())
                    .on_open_change(move |open: bool| is_palette_open.set(open))
                    .child(CommandInput::new().placeholder("Type a command or search"))
                    .child(CommandEntries::new().on_run(close_palette)),
            )
    }
}
