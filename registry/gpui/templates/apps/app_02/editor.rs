use gpui::{ClickEvent, KeyDownEvent, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::drawing::{RenderRoots, Roots, roots};
use ndekoui_gpui::html::WebKey;
use ndekoui_gpui::icons::{
    ArchiveRestoreIcon, CheckIcon, ChevronLeftIcon, FolderIcon, PinIcon, PinOffIcon,
    StickyNoteIcon, TrashIcon, XIcon,
};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::toast::{ToastAction, ToastOptions};
use ndekoui_gpui::{html, toast};

use crate::components::lib::words::count_of;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuTrigger,
};

use super::block_row::{BlockRow, kind_icon_of};
use super::dom::{Caret, block_field, focus_later, hold_typing};
use super::model::{BLOCK_KINDS, BlockKind, Doomed, Note, kind_name_of, words_in};
use super::store::{Store, act};

fn tag_field_look() -> Look {
    Look::new()
        .h_6()
        .w_24()
        .rounded_full()
        .bg(transparent_black())
        .px_2()
        .text_xs()
        .line_height(rems(1.0))
        .placeholder(|look| look.text_color(theme().muted_foreground))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

fn pin_label_of(is_pinned: bool) -> &'static str {
    if is_pinned {
        return "Unpin this note";
    }
    "Pin this note"
}

fn trash_note(store: Store, id: u32) {
    act(store, |notebook| notebook.trash(id));
    let restore = move |_: &ClickEvent| act(store, |notebook| notebook.restore(id));
    let options = ToastOptions::new().action(ToastAction::new("Undo", restore));
    toast::message("Note moved to the trash", options);
}

fn append_block(store: Store, kind: BlockKind) {
    let mut added = None;
    act(store, |notebook| added = notebook.append(kind));
    if let Some(id) = added {
        focus_later(block_field(id), Caret::Start);
    }
}

fn enter_text(store: Store) {
    let notebook = store.peek();
    let first = notebook.open_note().and_then(|note| note.blocks.first());
    if let Some(block) = first {
        focus_later(block_field(block.id), Caret::End);
    }
}

struct FolderMenu {
    key: Key,
    store: Store,
    id: u32,
    folder: Option<u32>,
}

component!(FolderMenu);

impl FolderMenu {
    #[track_caller]
    pub fn new(store: Store) -> Self {
        Self {
            key: Key::here(),
            store,
            id: 0,
            folder: None,
        }
    }

    pub fn id(mut self, id: u32) -> Self {
        self.id = id;
        self
    }

    pub fn folder(mut self, folder: u32) -> Self {
        self.folder = Some(folder);
        self
    }
}

impl RenderOnce for FolderMenu {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            store, id, folder, ..
        } = self;

        let folders = store.read().folders.clone();
        let name = store.read().folder_name(folder);
        let trigger = button_variants(ButtonVariant::Ghost, ButtonSize::Sm);
        DropdownMenu::new()
            .child(
                DropdownMenuTrigger::new()
                    .look(cn([
                        trigger,
                        Look::new().text_color(theme().muted_foreground).min_w_0(),
                    ]))
                    .aria_label(format!("Move to another folder, now in {name}"))
                    .child(FolderIcon::new())
                    .child(div().look(Look::new().truncate()).child(name)),
            )
            .child(
                DropdownMenuContent::new()
                    .look(Look::new().w(rems(13.0)))
                    .children(folders.into_iter().map(|choice| {
                        DropdownMenuItem::new()
                            .key(choice.id.to_string())
                            .on_click({
                                let choice = choice.clone();
                                let id = id.clone();
                                let store = store.clone();
                                move |_| {
                                    act(store, |notebook| notebook.move_to(id, Some(choice.id)))
                                }
                            })
                            .child(FolderIcon::new())
                            .child(
                                div()
                                    .look(Look::new().min_w_0().flex_1().truncate())
                                    .child(choice.name.clone()),
                            )
                            .when(folder == Some(choice.id), |parent| {
                                parent.child(CheckIcon::new())
                            })
                    }))
                    .child(
                        DropdownMenuItem::new()
                            .disabled(folder.is_none())
                            .on_click(move |_| act(store, |notebook| notebook.move_to(id, None)))
                            .child(XIcon::new())
                            .child("Take out of the folder"),
                    ),
            )
    }
}

struct LiveTools {
    key: Key,
    store: Store,
    id: u32,
    is_pinned: bool,
}

roots!(LiveTools);

impl LiveTools {
    #[track_caller]
    pub fn new(store: Store) -> Self {
        Self {
            key: Key::here(),
            store,
            id: 0,
            is_pinned: false,
        }
    }

    pub fn id(mut self, id: u32) -> Self {
        self.id = id;
        self
    }

    pub fn is_pinned(mut self, is_pinned: bool) -> Self {
        self.is_pinned = is_pinned;
        self
    }
}

impl RenderRoots for LiveTools {
    fn render_roots(self, _: &mut Window, _: &mut App) -> Roots {
        let Self {
            store,
            id,
            is_pinned,
            ..
        } = self;

        Roots::new()
            .child(
                Button::new()
                    .look(
                        Look::new()
                            .when_data("aria-pressed", |look| look.text_color(theme().primary_ink)),
                    )
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::IconSm)
                    .aria_label(pin_label_of(is_pinned))
                    .aria_pressed(is_pinned)
                    .on_click({
                        let id = id.clone();
                        let store = store.clone();
                        move |_| act(store, |notebook| notebook.toggle_pin(id))
                    })
                    .map(|parent| {
                        if is_pinned {
                            return parent.child(PinOffIcon::new());
                        }
                        parent.child(PinIcon::new())
                    }),
            )
            .child(
                Button::new()
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::IconSm)
                    .aria_label("Move this note to the trash")
                    .on_click(move |_| trash_note(store, id))
                    .child(TrashIcon::new()),
            )
    }
}

struct TrashTools {
    key: Key,
    store: Store,
    id: u32,
}

roots!(TrashTools);

impl TrashTools {
    #[track_caller]
    pub fn new(store: Store) -> Self {
        Self {
            key: Key::here(),
            store,
            id: 0,
        }
    }

    pub fn id(mut self, id: u32) -> Self {
        self.id = id;
        self
    }
}

impl RenderRoots for TrashTools {
    fn render_roots(self, _: &mut Window, _: &mut App) -> Roots {
        let Self { store, id, .. } = self;

        Roots::new()
            .child(
                Button::new()
                    .look(Look::new().text_color(theme().destructive_ink))
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::Sm)
                    .on_click({
                        let id = id.clone();
                        let store = store.clone();
                        move |_| act(store, |notebook| notebook.doomed = Some(Doomed::Note(id)))
                    })
                    .child("Delete for good"),
            )
            .child(
                Button::new()
                    .variant(ButtonVariant::Outline)
                    .size(ButtonSize::Sm)
                    .on_click(move |_| act(store, |notebook| notebook.restore(id)))
                    .child(ArchiveRestoreIcon::new())
                    .child("Restore note"),
            )
    }
}

struct Tags {
    key: Key,
    store: Store,
    tags: Vec<String>,
    is_locked: bool,
}

component!(Tags);

impl Tags {
    #[track_caller]
    pub fn new(store: Store, tags: Vec<String>) -> Self {
        Self {
            key: Key::here(),
            store,
            tags,
            is_locked: false,
        }
    }

    pub fn is_locked(mut self, is_locked: bool) -> Self {
        self.is_locked = is_locked;
        self
    }
}

impl RenderOnce for Tags {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            store,
            tags,
            is_locked,
            ..
        } = self;

        let typed = use_signal(window, cx, String::new);
        let keep = {
            let store = store.clone();
            move || {
                let tag = typed.peek().clone();
                typed.set(String::new());
                let is_blank = tag.trim().is_empty();
                if !is_blank {
                    act(store, |notebook| notebook.add_tag(&tag));
                }
            }
        };
        let press = {
            let keep = keep.clone();
            move |event: KeyDownEvent| {
                hold_typing(&event);
                let is_comma = html::key_of(&event).to_string() == ",";
                let ends_tag = is_comma || html::key_of(&event) == WebKey::Enter;
                if ends_tag {
                    prevent_default();
                    keep();
                }
            }
        };
        div()
            .look(Look::new().flex().flex_wrap().items_center().gap_1())
            .role(Role::List)
            .aria_label("Tags on this note")
            .children(tags.into_iter().map(|tag| {
                div()
                    .id(tag.clone())
                    .look(
                        Look::new()
                            .bg(theme().foreground.opacity(0.05))
                            .text_color(theme().muted_foreground)
                            .flex()
                            .h_6()
                            .items_center()
                            .gap_0p5()
                            .rounded_full()
                            .pl_2p5()
                            .pr_1()
                            .text_xs()
                            .line_height(rems(1.0))
                            .transition(Moves::OPACITY, 150, Curve::Default)
                            .starting(|look| look.opacity(0.0)),
                    )
                    .child(
                        div()
                            .look(Look::new().max_w_32().truncate())
                            .child(tag.clone()),
                    )
                    .when(!is_locked, |parent| {
                        parent.child(
                            html::button()
                                .look(
                                    Look::new()
                                        .size_5()
                                        .cursor_pointer()
                                        .flex()
                                        .flex_col()
                                        .items_center()
                                        .justify_center()
                                        .rounded_full()
                                        .hover(|look| look.text_color(theme().foreground))
                                        .focus_visible(|look| {
                                            look.ring(px(3.0), theme().ring.opacity(0.25))
                                        }),
                                )
                                .aria_label(format!("Remove the tag {tag}"))
                                .on_click({
                                    let tag = tag.clone();
                                    {
                                        let store = store.clone();
                                        move |_| act(store, |notebook| notebook.remove_tag(&tag))
                                    }
                                })
                                .child(XIcon::new().look(Look::new().size_3())),
                        )
                    })
            }))
            .when(!is_locked, |parent| {
                parent.child(
                    div().child(
                        html::input()
                            .look(tag_field_look())
                            .r#type("text")
                            .aria_label("Add a tag")
                            .placeholder("Add a tag")
                            .maxlength(24)
                            .value(typed.to_string())
                            .on_input(move |event| typed.set(event.value()))
                            .on_blur(move |_| keep())
                            .on_key_down(press),
                    ),
                )
            })
    }
}

struct AddBlocks {
    key: Key,
    store: Store,
}

component!(AddBlocks);

impl AddBlocks {
    #[track_caller]
    pub fn new(store: Store) -> Self {
        Self {
            key: Key::here(),
            store,
        }
    }
}

impl RenderOnce for AddBlocks {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { store, .. } = self;

        div()
            .look(Look::new().ml_neg_2().flex().flex_wrap().gap_0p5().pt_4())
            .role(Role::Group)
            .aria_label("Add a block")
            .children(BLOCK_KINDS.into_iter().map(|kind| {
                Button::new()
                    .key(kind_name_of(kind))
                    .look(Look::new().text_color(theme().muted_foreground))
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::Sm)
                    .on_click({
                        let kind = kind.clone();
                        let store = store.clone();
                        move |_| append_block(store, kind)
                    })
                    .child((kind_icon_of(kind)).draw().into_any_element())
                    .child(kind_name_of(kind))
            }))
    }
}

struct NoteEditor {
    key: Key,
    store: Store,
    note: Note,
}

roots!(NoteEditor);

impl NoteEditor {
    #[track_caller]
    pub fn new(store: Store, note: Note) -> Self {
        Self {
            key: Key::here(),
            store,
            note,
        }
    }
}

impl RenderRoots for NoteEditor {
    fn render_roots(self, window: &mut Window, cx: &mut App) -> Roots {
        let Self { store, note, .. } = self;

        let id = note.id;
        let is_locked = note.is_trashed;
        let words = count_of(words_in(&note), "word", None);
        let press_title = {
            let store = store.clone();
            move |event: KeyDownEvent| {
                hold_typing(&event);
                if html::key_of(&event) == WebKey::Enter {
                    prevent_default();
                    enter_text(store);
                }
            }
        };
        Roots::new()
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .h(rems(3.5))
                            .flex_shrink_0()
                            .items_center()
                            .gap_1()
                            .px_3(),
                    )
                    .child(
                        Button::new()
                            .look(Look::new().at_container(px(896.0), |look| look.hidden()))
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::IconSm)
                            .aria_label("Back to the list")
                            .on_click({
                                let store = store.clone();
                                move |_| leave_note(store)
                            })
                            .child(ChevronLeftIcon::new()),
                    )
                    .map(|parent| {
                        if is_locked {
                            return parent
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_color(theme().muted_foreground)
                                                .min_w_0()
                                                .flex_1()
                                                .truncate()
                                                .pl_2()
                                                .text_size(px(13.0)),
                                        )
                                        .child("In the trash"),
                                )
                                .children(TrashTools::new(store).id(id).roots(window, cx));
                        }
                        parent
                            .child(
                                div().look(Look::new().flex().min_w_0().flex_1()).child(
                                    FolderMenu::new(store)
                                        .id(id)
                                        .when_some(note.folder, |parent, folder| {
                                            parent.folder(folder)
                                        }),
                                ),
                            )
                            .children(
                                LiveTools::new(store)
                                    .id(id)
                                    .is_pinned(note.is_pinned)
                                    .roots(window, cx),
                            )
                    }),
            )
            .child(
                div()
                    .look(Look::new().min_h_0().flex_1().overflow_y_scroll())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .mx_auto()
                                    .flex()
                                    .w_full()
                                    .max_w(rems(42.0))
                                    .flex_col()
                                    .px_10()
                                    .pt_2()
                                    .pb_24(),
                            )
                            .child(
                                html::input()
                                    .look(
                                        Look::new()
                                            .w_full()
                                            .min_w_0()
                                            .bg(transparent_black())
                                            .text_2xl()
                                            .line_height(rems(2.0))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .placeholder(|look| {
                                                look.text_color(theme().muted_foreground)
                                            }),
                                    )
                                    .data("note-title", true)
                                    .r#type("text")
                                    .aria_label("Title")
                                    .placeholder("Untitled note")
                                    .readonly(is_locked)
                                    .value(note.title.clone())
                                    .on_input({
                                        let store = store.clone();
                                        move |event| {
                                            act(store, |notebook| {
                                                notebook.rename_note(event.value())
                                            })
                                        }
                                    })
                                    .on_key_down(press_title),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .pt_1()
                                            .pb_3()
                                            .text_xs()
                                            .line_height(rems(1.0))
                                            .tabular(),
                                    )
                                    .child(format!("Edited {}, {words}", note.edited)),
                            )
                            .child(Tags::new(store, note.tags.clone()).is_locked(is_locked))
                            .child(
                                div()
                                    .look(Look::new().flex().flex_col().pt_4())
                                    .role(Role::List)
                                    .children(note.blocks.into_iter().map(|block| {
                                        BlockRow::new(store, block.clone())
                                            .key(block.id.to_string())
                                            .is_locked(is_locked)
                                    })),
                            )
                            .when(!is_locked, |parent| parent.child(AddBlocks::new(store))),
                    ),
            )
    }
}

fn leave_note(store: Store) {
    act(store, |notebook| notebook.is_reading = false);
    focus_later(
        "[aria-label=\"Notes\"] [aria-current=\"true\"]".to_string(),
        Caret::Kept,
    );
}

pub struct Editor {
    key: Key,
    store: Store,
}

roots!(Editor);

#[allow(dead_code)]
impl Editor {
    #[track_caller]
    pub fn new(store: Store) -> Self {
        Self {
            key: Key::here(),
            store,
        }
    }
}

impl RenderRoots for Editor {
    fn render_roots(self, window: &mut Window, cx: &mut App) -> Roots {
        let Self { store, .. } = self;

        let note = store.read().open_note().cloned();
        let Some(note) = note else {
            return Roots::new().child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .flex()
                            .flex_1()
                            .flex_col()
                            .items_center()
                            .justify_center()
                            .gap_2()
                            .p_6()
                            .text_center(),
                    )
                    .child(StickyNoteIcon::new().look(Look::new().size_6()))
                    .child(
                        div()
                            .look(Look::new().text_size(px(13.0)))
                            .child("Pick a note in the list to read it here."),
                    ),
            );
        };
        Roots::new().children([note].into_iter().flat_map(|note| {
            NoteEditor::new(store, note.clone())
                .key(note.id.to_string())
                .roots(window, cx)
        }))
    }
}
