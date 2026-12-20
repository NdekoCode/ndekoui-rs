use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{EllipsisIcon, PencilIcon, TrashIcon};
use ndekoui_dioxus::position::Align;

use crate::components::animated_size::AnimatedSize;
use crate::components::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuItemVariant,
    DropdownMenuSeparator, DropdownMenuTrigger,
};
use crate::components::textarea::Textarea;

use self::parts::comment_model::{CommentItem, comment_of};
use self::parts::comment_parts::{CommentBlock, CommentText, TEXT_ACTION};
use self::parts::motion_parts::Swap;
use self::parts::people::CURRENT_USER_ID;
use self::parts::time::NOW;

/// Gives the focus back to the actions button of the comment that holds the
/// focus, once the comment is drawn again.
const FOCUS_ACTIONS: &str = "const item = document.activeElement?.closest('li'); requestAnimationFrame(() => item?.querySelector('[data-slot=dropdown-menu-trigger]')?.focus());";

/// Puts the caret at the end of the field that holds the focus.
const CARET_AT_END: &str = "const field = document.activeElement; const length = field.value.length; field.setSelectionRange(length, length);";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Mode {
    Reading,
    Editing,
    Deleted,
}

fn context() -> CommentItem {
    comment_of(
        "e1",
        "mei",
        "2026-11-05T09:48:00",
        "Which date does the file name use, the start of the range or the day of the export?",
    )
}

fn mine() -> CommentItem {
    comment_of(
        "e2",
        CURRENT_USER_ID,
        "2026-11-05T10:20:00",
        "The day of the export, so two exports of the same range never overwrite each other.",
    )
}

fn is_save_key(event: &KeyboardEvent) -> bool {
    let modifiers = event.modifiers();
    let is_command = modifiers.meta() || modifiers.ctrl();
    let is_enter = event.key() == Key::Enter;
    is_command && is_enter
}

fn edited_mark_of(comment: &CommentItem) -> String {
    if comment.edited_at.is_none() {
        return "original".to_string();
    }
    "edited".to_string()
}

/// Moves the focus to the element that just mounted, as React's
/// `autoFocus` does.
fn focus_mounted(event: MountedEvent) {
    spawn(async move {
        let _ = event.set_focus(true).await;
    });
}

#[component]
fn EditForm(
    initial_body: String,
    on_save: EventHandler<String>,
    on_cancel: EventHandler<()>,
) -> Element {
    let first_body = initial_body.clone();
    let mut draft = use_signal(move || first_body);
    let trimmed = draft.read().trim().to_string();
    let has_text = !trimmed.is_empty();
    let is_changed = trimmed != initial_body;
    let can_save = has_text && is_changed;
    let save = move || {
        if !can_save {
            return;
        }
        on_save.call(trimmed.clone());
    };
    let submit = save.clone();
    let handle_submit = move |event: FormEvent| {
        event.prevent_default();
        submit();
    };
    let handle_key_down = move |event: KeyboardEvent| {
        if is_save_key(&event) {
            event.prevent_default();
            save();
            return;
        }
        if event.key() == Key::Escape {
            event.prevent_default();
            on_cancel.call(());
        }
    };
    rsx! {
        form { onsubmit: handle_submit, class: "mt-1 flex flex-col gap-2",
            Textarea {
                value: draft(),
                on_value_change: move |text: String| draft.set(text),
                onkeydown: handle_key_down,
                onfocus: move |_| {
                    document::eval(CARET_AT_END);
                },
                onmounted: focus_mounted,
                aria_label: "Edit your comment",
                class: "min-h-16",
            }
            div { class: "flex items-center justify-end gap-2",
                span { class: "text-muted-foreground me-auto text-xs", "Escape to cancel" }
                Button {
                    r#type: "button",
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::Sm,
                    onclick: move |_| on_cancel.call(()),
                    "Cancel"
                }
                Button {
                    r#type: "submit",
                    size: ButtonSize::Sm,
                    disabled: !can_save,
                    "Save"
                }
            }
        }
    }
}

#[component]
fn CommentActions(on_edit: EventHandler<()>, on_delete: EventHandler<()>) -> Element {
    let trigger_variants = button_variants(ButtonVariant::Ghost, ButtonSize::IconSm);
    let trigger_class = cn(&[&trigger_variants, "text-muted-foreground"]);
    rsx! {
        DropdownMenu {
            DropdownMenuTrigger { class: trigger_class, aria_label: "Comment actions", EllipsisIcon {} }
            DropdownMenuContent { align: Align::End, class: "w-40",
                DropdownMenuItem { onclick: move |_| on_edit.call(()),
                    PencilIcon {}
                    "Edit"
                }
                DropdownMenuSeparator {}
                DropdownMenuItem {
                    variant: DropdownMenuItemVariant::Destructive,
                    onclick: move |_| on_delete.call(()),
                    TrashIcon {}
                    "Delete"
                }
            }
        }
    }
}

/// A comment of one's own with a menu to edit it in place or delete it,
/// with an undo.
#[component]
pub fn Comment04() -> Element {
    let mut comment = use_signal(mine);
    let mut mode = use_signal(|| Mode::Reading);
    let current = comment();
    let is_edited = current.edited_at.is_some();
    let edited_key = edited_mark_of(&current);
    let current_mode = mode();
    let is_deleted = current_mode == Mode::Deleted;
    let is_editing = current_mode == Mode::Editing;
    let body = current.body.clone();
    let mut back_to_reading = move || {
        mode.set(Mode::Reading);
        document::eval(FOCUS_ACTIONS);
    };
    let save = move |body: String| {
        let mut edited = comment.write();
        edited.body = body;
        edited.edited_at = Some(NOW);
        drop(edited);
        back_to_reading();
    };
    rsx! {
        section { aria_label: "Comments", class: "w-full max-w-md",
            ul { class: "flex flex-col gap-4",
                li {
                    CommentBlock { comment: context() }
                }
                li {
                    AnimatedSize {
                        if is_deleted {
                            div { class: "bg-foreground/[0.03] flex min-h-10 items-center justify-between gap-3 rounded-lg ps-3 pe-1.5",
                                p { class: "text-muted-foreground text-[13px]",
                                    "You deleted your comment"
                                }
                                button {
                                    r#type: "button",
                                    onclick: move |_| back_to_reading(),
                                    onmounted: focus_mounted,
                                    class: TEXT_ACTION,
                                    "Undo"
                                }
                            }
                        } else {
                            CommentBlock {
                                comment: current.clone(),
                                meta: rsx! {
                                    Swap { swap_key: edited_key, class: "text-muted-foreground text-xs",
                                        if is_edited {
                                            span { "(edited)" }
                                        }
                                    }
                                },
                                actions: rsx! {
                                    CommentActions {
                                        on_edit: move |_| mode.set(Mode::Editing),
                                        on_delete: move |_| mode.set(Mode::Deleted),
                                    }
                                },
                                if is_editing {
                                    EditForm {
                                        initial_body: body,
                                        on_save: save,
                                        on_cancel: move |_| back_to_reading(),
                                    }
                                } else {
                                    CommentText { body }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
