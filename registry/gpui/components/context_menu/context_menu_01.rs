use gpui::{ClickEvent, FocusHandle, KeyDownEvent, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::effect::start_timeout;
use ndekoui_gpui::html::WebKey;
use ndekoui_gpui::icons::{
    CopyIcon, FileTextIcon, FolderIcon, FolderOpenIcon, PencilIcon, Trash2Icon,
};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;
use ndekoui_gpui::{control, html};

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::context_menu::{
    ContextMenu, ContextMenuContent, ContextMenuItem, ContextMenuItemVariant, ContextMenuSeparator,
    ContextMenuShortcut, ContextMenuSub, ContextMenuSubContent, ContextMenuSubTrigger,
    ContextMenuTrigger,
};
use crate::components::ui::empty_state::EmptyState;
use crate::components::ui::input::Input;

fn card_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .w_full()
        .min_w_0()
        .max_w_96()
        .rounded(theme().radius_xl)
        .p_1p5()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
}

fn row_look() -> Look {
    Look::new()
        .flex()
        .h_11()
        .w_full()
        .cursor_default()
        .items_center()
        .gap_3()
        .rounded(theme().radius_lg)
        .px_2p5()
        .text_left()
        .transition(Moves::COLORS, 150, Curve::Default)
        .select_none()
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

fn row_on_look() -> Look {
    Look::new().bg(theme().foreground.opacity(0.06))
}

fn row_off_look() -> Look {
    Look::new().hover(|look| look.bg(theme().foreground.opacity(0.03)))
}

const FOCUS_DELAY_MS: u64 = 200;

const FOLDERS: [&str; 3] = ["Contracts", "Invoices", "Archive"];

const NO_ACTION: &str = "Right press a file to act on it.";

#[derive(Clone, Debug, PartialEq)]
struct FileEntry {
    id: u32,
    name: String,
    folder: &'static str,
    size: &'static str,
}

fn first_files() -> Vec<FileEntry> {
    let entries = [
        (1, "Lease renewal.pdf", "Contracts", "412 KB"),
        (2, "Studio quote.pdf", "Invoices", "88 KB"),
        (3, "Site photos notes.txt", "Archive", "6 KB"),
        (4, "Insurance 2026.pdf", "Contracts", "1.2 MB"),
    ];
    let files = entries.map(|(id, name, folder, size)| FileEntry {
        id,
        name: name.to_string(),
        folder,
        size,
    });
    files.to_vec()
}

fn copy_name_of(name: &str) -> String {
    let Some((stem, ending)) = name.rsplit_once('.') else {
        return format!("{name} copy");
    };
    format!("{stem} copy.{ending}")
}

fn duplicated(files: &[FileEntry], id: u32) -> Vec<FileEntry> {
    let mut next = files.to_vec();
    let Some(index) = files.iter().position(|file| file.id == id) else {
        return next;
    };
    let highest = files.iter().map(|file| file.id).max().unwrap_or_default();
    let mut copy = files[index].clone();
    copy.id = highest + 1;
    copy.name = copy_name_of(&copy.name);
    next.insert(index + 1, copy);
    next
}

fn row_tone_of(is_selected: bool) -> Look {
    if is_selected {
        return row_on_look();
    }
    row_off_look()
}

struct RenameRow {
    key: Key,
    name: String,
    on_save: EventHandler<String>,
    on_cancel: EventHandler<()>,
}

component!(RenameRow);

impl RenameRow {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            name: String::new(),
            on_save: Callback::new(|_| {}),
            on_cancel: Callback::new(|_| {}),
        }
    }

    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = name.into();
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

impl RenderOnce for RenameRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            name,
            on_save,
            on_cancel,
            ..
        } = self;

        let text = use_signal(window, cx, || name.clone());
        let is_blank = text.read().trim().is_empty();
        let save = {
            let text = text.clone();
            move |_: FormEvent| {
                prevent_default();
                let wanted = text.read().trim().to_string();
                if !wanted.is_empty() {
                    on_save.call(wanted);
                }
            }
        };
        control::form(
            save,
            div()
                .look(Look::new().flex().h_11().items_center().gap_1().px_1())
                .child(
                    Input::new()
                        .look(Look::new().flex_1())
                        .aria_label(format!("New name for {name}"))
                        .value(text())
                        .on_value_change(move |next: String| text.set(next))
                        .on_key_down({
                            let on_cancel = on_cancel.clone();
                            move |event: KeyDownEvent| {
                                if html::key_of(&event) == WebKey::Escape {
                                    on_cancel.call(());
                                }
                            }
                        })
                        .on_mounted(move |event: FocusHandle| {
                            start_timeout(
                                move || {
                                    spawn({
                                        let event = event.clone();
                                        async move {
                                            control::focus(&event);
                                        }
                                    });
                                },
                                FOCUS_DELAY_MS,
                            );
                        }),
                )
                .child(
                    Button::new()
                        .r#type("button")
                        .variant(ButtonVariant::Ghost)
                        .on_click(move |_| on_cancel.call(()))
                        .child("Cancel"),
                )
                .child(
                    Button::new()
                        .r#type("submit")
                        .disabled(is_blank)
                        .child("Save"),
                ),
        )
    }
}

pub struct ContextMenu01 {
    key: Key,
}

component!(ContextMenu01);
ndekoui_gpui::default_new!(ContextMenu01);

#[allow(dead_code)]
impl ContextMenu01 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for ContextMenu01 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let files = use_signal(window, cx, first_files);
        let target = use_signal(window, cx, || 1_u32);
        let renaming = use_signal(window, cx, || None::<u32>);
        let before = use_signal(window, cx, || None::<Vec<FileEntry>>);
        let status = use_signal(window, cx, || NO_ACTION.to_string());
        let name_of = {
            let files = files.clone();
            let target = target.clone();
            move || {
                let id = target();
                let listed = files.read();
                let found = listed.iter().find(|file| file.id == id);
                found.map(|file| file.name.clone()).unwrap_or_default()
            }
        };
        let change = {
            let before = before.clone();
            let files = files.clone();
            let status = status.clone();
            move |next: Vec<FileEntry>, text: String| {
                before.set(Some(files.cloned()));
                files.set(next);
                status.set(text);
            }
        };
        let duplicate = {
            let change = change.clone();
            let files = files.clone();
            let name_of = name_of.clone();
            let target = target.clone();
            move |_: ClickEvent| {
                let name = name_of();
                let next = duplicated(&files.cloned(), target());
                change(next, format!("{name} duplicated"));
            }
        };
        let remove = {
            let change = change.clone();
            let files = files.clone();
            let name_of = name_of.clone();
            let target = target.clone();
            move |_: ClickEvent| {
                let name = name_of();
                let id = target();
                let mut next = files.cloned();
                next.retain(|file| file.id != id);
                change(next, format!("{name} deleted"));
            }
        };
        let move_to = {
            let change = change.clone();
            let files = files.clone();
            let target = target.clone();
            move |folder: &'static str| {
                let name = name_of();
                let id = target();
                let mut next = files.cloned();
                for file in &mut next {
                    if file.id == id {
                        file.folder = folder;
                    }
                }
                change(next, format!("{name} moved to {folder}"));
            }
        };
        let rename = {
            let files = files.clone();
            let renaming = renaming.clone();
            move |id: u32, name: String| {
                let mut next = files.cloned();
                for file in &mut next {
                    if file.id == id {
                        file.name = name.clone();
                    }
                }
                renaming.set(None);
                change(next, format!("Renamed to {name}"));
            }
        };
        let restore = {
            let before = before.clone();
            let files = files.clone();
            let status = status.clone();
            move |_: ClickEvent| {
                if let Some(saved) = before.cloned() {
                    files.set(saved);
                }
                before.set(None);
                status.set("Last change undone".to_string());
            }
        };
        let listed = files.cloned();
        let is_empty = listed.is_empty();
        let current_folder = listed
            .iter()
            .find(|file| file.id == target())
            .map(|file| file.folder)
            .unwrap_or_default();
        div()
            .look(card_look())
            .child(
                ContextMenu::new()
                    .child(
                        ContextMenuTrigger::new()
                            .disabled(is_empty)
                            .when(is_empty, |parent| {
                                parent.child(
                                    EmptyState::new()
                                        .title("This folder is empty")
                                        .description("Undo the last change to bring the file back.")
                                        .icon(FolderOpenIcon::new().into_any_element()),
                                )
                            })
                            .child(
                                div()
                                    .look(Look::new().flex().flex_col())
                                    .role(Role::List)
                                    .children(listed.into_iter().map(|file| {
                                        div().id(file.id.to_string()).map(|parent| {
                                            if renaming() == Some(file.id) {
                                                return parent.child(
                                                    RenameRow::new()
                                                        .name(file.name.clone())
                                                        .on_save({
                                                            let rename = rename.clone();
                                                            move |name: String| {
                                                                rename(file.id, name)
                                                            }
                                                        })
                                                        .on_cancel({
                                                            let renaming = renaming.clone();
                                                            move |_| renaming.set(None)
                                                        }),
                                                );
                                            }
                                            parent.child(
                                                html::button()
                                                    .look(cn([
                                                        row_look(),
                                                        row_tone_of(target() == file.id),
                                                    ]))
                                                    .aria_pressed(target() == file.id)
                                                    .on_click({
                                                        let file = file.clone();
                                                        let target = target.clone();
                                                        move |_| target.set(file.id)
                                                    })
                                                    .on_context_menu({
                                                        let file = file.clone();
                                                        let target = target.clone();
                                                        move |_| target.set(file.id)
                                                    })
                                                    .on_pointer_down({
                                                        let file = file.clone();
                                                        let target = target.clone();
                                                        move |_| target.set(file.id)
                                                    })
                                                    .on_focus({
                                                        let file = file.clone();
                                                        let target = target.clone();
                                                        move |_| target.set(file.id)
                                                    })
                                                    .child(
                                                        FileTextIcon::new().look(
                                                            Look::new()
                                                                .text_color(
                                                                    theme().muted_foreground,
                                                                )
                                                                .size_4()
                                                                .flex_shrink_0(),
                                                        ),
                                                    )
                                                    .child(
                                                        div()
                                                            .look(
                                                                Look::new()
                                                                    .min_w_0()
                                                                    .flex_1()
                                                                    .truncate()
                                                                    .text_size(px(13.0)),
                                                            )
                                                            .child(file.name.clone()),
                                                    )
                                                    .child(
                                                        div()
                                                            .look(
                                                                Look::new()
                                                                    .text_color(
                                                                        theme().muted_foreground,
                                                                    )
                                                                    .flex_shrink_0()
                                                                    .text_xs()
                                                                    .line_height(rems(1.0)),
                                                            )
                                                            .child(file.folder),
                                                    )
                                                    .child(
                                                        div()
                                                            .look(
                                                                Look::new()
                                                                    .text_color(
                                                                        theme().muted_foreground,
                                                                    )
                                                                    .w(rems(3.5))
                                                                    .flex_shrink_0()
                                                                    .text_right()
                                                                    .text_xs()
                                                                    .line_height(rems(1.0))
                                                                    .tabular(),
                                                            )
                                                            .child(file.size),
                                                    ),
                                            )
                                        })
                                    })),
                            ),
                    )
                    .child(
                        ContextMenuContent::new()
                            .label("File actions")
                            .child(
                                ContextMenuItem::new()
                                    .on_click(move |_| renaming.set(Some(target())))
                                    .child(PencilIcon::new())
                                    .child("Rename")
                                    .child(ContextMenuShortcut::new().child("R")),
                            )
                            .child(
                                ContextMenuItem::new()
                                    .on_click(duplicate)
                                    .child(CopyIcon::new())
                                    .child("Duplicate")
                                    .child(ContextMenuShortcut::new().child("D")),
                            )
                            .child(
                                ContextMenuSub::new()
                                    .child(
                                        ContextMenuSubTrigger::new()
                                            .child(FolderIcon::new())
                                            .child("Move to"),
                                    )
                                    .child(ContextMenuSubContent::new().children(
                                        FOLDERS.into_iter().map(|folder| {
                                            ContextMenuItem::new()
                                                .key(folder)
                                                .disabled(folder == current_folder)
                                                .on_click({
                                                    let folder = folder;
                                                    let move_to = move_to.clone();
                                                    move |_| move_to(folder)
                                                })
                                                .child(folder)
                                        }),
                                    )),
                            )
                            .child(ContextMenuSeparator::new())
                            .child(
                                ContextMenuItem::new()
                                    .variant(ContextMenuItemVariant::Destructive)
                                    .on_click(remove)
                                    .child(Trash2Icon::new())
                                    .child("Delete"),
                            ),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .h_9()
                            .items_center()
                            .justify_between()
                            .gap_2()
                            .pl_2p5(),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .min_w_0()
                                    .truncate()
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(status.to_string()),
                    )
                    .when(before().is_some(), |parent| {
                        parent.child(
                            Button::new()
                                .variant(ButtonVariant::Ghost)
                                .size(ButtonSize::Sm)
                                .on_click(restore)
                                .child("Undo"),
                        )
                    }),
            )
    }
}
