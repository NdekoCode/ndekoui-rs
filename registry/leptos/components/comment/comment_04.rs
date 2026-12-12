use leptos::ev;
use leptos::html::{Button as ButtonElement, Form, Li};
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::{HtmlElement, HtmlTextAreaElement};
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{EllipsisIcon, PencilIcon, TrashIcon};
use ndekoui_leptos::position::Align;

use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuItemVariant,
    DropdownMenuSeparator, DropdownMenuTrigger,
};
use crate::components::ui::textarea::Textarea;

use super::parts::comment_model::{CommentItem, comment_of};
use super::parts::comment_parts::{CommentBlock, CommentText, TEXT_ACTION};
use super::parts::motion_parts::Swap;
use super::parts::people::CURRENT_USER_ID;
use super::parts::time::NOW;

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

fn is_save_key(event: &ev::KeyboardEvent) -> bool {
    let is_command = event.meta_key() || event.ctrl_key();
    let is_enter = event.key() == "Enter";
    is_command && is_enter
}

fn edited_mark_of(comment: &CommentItem) -> String {
    if comment.edited_at.is_none() {
        return "original".to_string();
    }
    "edited".to_string()
}

/// Focuses the first element of `root` that `selector` finds.
fn focus_in(root: &HtmlElement, selector: &str) {
    let Ok(Some(found)) = root.query_selector(selector) else {
        return;
    };
    let Ok(found) = found.dyn_into::<HtmlElement>() else {
        return;
    };
    let _ = found.focus();
}

fn place_caret_at_end(event: ev::FocusEvent) {
    let Some(target) = event.current_target() else {
        return;
    };
    let Ok(field) = target.dyn_into::<HtmlTextAreaElement>() else {
        return;
    };
    let value = field.value();
    let length = value.encode_utf16().count() as u32;
    let _ = field.set_selection_range(length, length);
}

#[component]
fn EditForm(
    initial_body: String,
    on_save: Callback<String>,
    on_cancel: Callback<()>,
) -> impl IntoView {
    let draft = RwSignal::new(initial_body.clone());
    let initial = StoredValue::new(initial_body);
    let form_ref = NodeRef::<Form>::new();
    let trimmed = Signal::derive(move || draft.with(|text| text.trim().to_string()));
    let can_save = Signal::derive(move || {
        let text = trimmed.get();
        let has_text = !text.is_empty();
        let is_changed = initial.with_value(|initial| *initial != text);
        has_text && is_changed
    });
    let cannot_save = Signal::derive(move || !can_save.get());
    Effect::new(move |_| {
        if let Some(form) = form_ref.get() {
            focus_in(&form, "textarea");
        }
    });
    let save = move || {
        if !can_save.get_untracked() {
            return;
        }
        on_save.run(trimmed.get_untracked());
    };
    let handle_submit = move |event: ev::SubmitEvent| {
        event.prevent_default();
        save();
    };
    let handle_key_down = move |event: ev::KeyboardEvent| {
        if is_save_key(&event) {
            event.prevent_default();
            save();
            return;
        }
        if event.key() == "Escape" {
            event.prevent_default();
            on_cancel.run(());
        }
    };
    view! {
        <form on:submit=handle_submit class="mt-1 flex flex-col gap-2" node_ref=form_ref>
            <Textarea
                value=draft
                on_value_change=move |text: String| draft.set(text)
                on:keydown=handle_key_down
                on:focus=place_caret_at_end
                attr:aria-label="Edit your comment"
                class="min-h-16"
            />
            <div class="flex items-center justify-end gap-2">
                <span class="text-muted-foreground me-auto text-xs">"Escape to cancel"</span>
                <Button
                    r#type="button"
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::Sm
                    on_click=move |_| on_cancel.run(())
                >
                    "Cancel"
                </Button>
                <Button r#type="submit" size=ButtonSize::Sm disabled=cannot_save>
                    "Save"
                </Button>
            </div>
        </form>
    }
}

#[component]
fn CommentActions(on_edit: Callback<()>, on_delete: Callback<()>) -> impl IntoView {
    let trigger_variants = button_variants(ButtonVariant::Ghost, ButtonSize::IconSm);
    let trigger_class = cn(&[&trigger_variants, "text-muted-foreground"]);
    view! {
        <DropdownMenu>
            <DropdownMenuTrigger class=trigger_class attr:aria-label="Comment actions">
                <EllipsisIcon />
            </DropdownMenuTrigger>
            <DropdownMenuContent align=Align::End class="w-40">
                <DropdownMenuItem on_click=move |_| on_edit.run(())>
                    <PencilIcon />
                    "Edit"
                </DropdownMenuItem>
                <DropdownMenuSeparator />
                <DropdownMenuItem
                    variant=DropdownMenuItemVariant::Destructive
                    on_click=move |_| on_delete.run(())
                >
                    <TrashIcon />
                    "Delete"
                </DropdownMenuItem>
            </DropdownMenuContent>
        </DropdownMenu>
    }
}

#[component]
fn DeletedNote(on_undo: Callback<()>) -> impl IntoView {
    let undo_ref = NodeRef::<ButtonElement>::new();
    Effect::new(move |_| {
        if let Some(button) = undo_ref.get() {
            let _ = button.focus();
        }
    });
    view! {
        <div class="bg-foreground/[0.03] flex min-h-10 items-center justify-between gap-3 rounded-lg ps-3 pe-1.5">
            <p class="text-muted-foreground text-[13px]">"You deleted your comment"</p>
            <button type="button" on:click=move |_| on_undo.run(()) class=TEXT_ACTION node_ref=undo_ref>
                "Undo"
            </button>
        </div>
    }
}

/// A comment of one's own with a menu to edit it in place or delete it,
/// with an undo.
#[component]
pub fn Comment04() -> impl IntoView {
    let comment = RwSignal::new(mine());
    let mode = RwSignal::new(Mode::Reading);
    let item_ref = NodeRef::<Li>::new();
    let is_edited = Signal::derive(move || comment.with(|comment| comment.edited_at.is_some()));
    let edited_key = Signal::derive(move || comment.with(edited_mark_of));
    let back_to_reading = Callback::new(move |_: ()| {
        mode.set(Mode::Reading);
        request_animation_frame(move || {
            if let Some(item) = item_ref.get_untracked() {
                focus_in(&item, "[data-slot=dropdown-menu-trigger]");
            }
        });
    });
    let save = Callback::new(move |body: String| {
        comment.update(|current| {
            current.body = body;
            current.edited_at = Some(NOW);
        });
        back_to_reading.run(());
    });
    let is_deleted = move || mode.get() == Mode::Deleted;
    let deleted = move || view! { <DeletedNote on_undo=back_to_reading /> };
    let meta = move || {
        view! {
            <Swap swap_key=edited_key class="text-muted-foreground text-xs">
                <Show when=move || is_edited.get()>
                    <span>"(edited)"</span>
                </Show>
            </Swap>
        }
    };
    let actions = move || {
        view! {
            <CommentActions
                on_edit=Callback::new(move |_| mode.set(Mode::Editing))
                on_delete=Callback::new(move |_| mode.set(Mode::Deleted))
            />
        }
    };
    let body_view = move || {
        if mode.get() == Mode::Editing {
            let initial_body = comment.with_untracked(|comment| comment.body.clone());
            return view! {
                <EditForm initial_body=initial_body on_save=save on_cancel=back_to_reading />
            }
            .into_any();
        }
        let body = comment.with(|comment| comment.body.clone());
        view! { <CommentText body=body /> }.into_any()
    };
    view! {
        <section aria-label="Comments" class="w-full max-w-md">
            <ul class="flex flex-col gap-4">
                <li>
                    <CommentBlock comment=context() />
                </li>
                <li node_ref=item_ref>
                    <AnimatedSize>
                        <Show when=move || !is_deleted() fallback=deleted>
                            <CommentBlock comment=comment.get_untracked() meta=meta actions=actions>
                                {body_view}
                            </CommentBlock>
                        </Show>
                    </AnimatedSize>
                </li>
            </ul>
        </section>
    }
}
