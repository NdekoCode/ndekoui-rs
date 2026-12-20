use leptos::ev;
use leptos::html;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::HtmlElement;
use ndekoui_leptos::icons::{PencilIcon, PlusIcon};

use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::textarea::Textarea;

fn push_paragraph(paragraphs: &mut Vec<String>, lines: &[&str]) {
    let joined = lines.join("\n");
    let trimmed = joined.trim();
    if trimmed.is_empty() {
        return;
    }
    paragraphs.push(trimmed.to_string());
}

/// The text cut at its blank lines, as React splits it on `\n\s*\n`.
fn paragraphs_of(text: &str) -> Vec<String> {
    let mut paragraphs = Vec::new();
    let mut lines: Vec<&str> = Vec::new();
    for line in text.split('\n') {
        let is_blank = line.trim().is_empty();
        if is_blank {
            push_paragraph(&mut paragraphs, &lines);
            lines.clear();
            continue;
        }
        lines.push(line);
    }
    push_paragraph(&mut paragraphs, &lines);
    paragraphs
}

/// Focuses the field inside `editor`, once it is in the page.
fn focus_field(editor: &HtmlElement) {
    let Ok(Some(field)) = editor.query_selector("textarea") else {
        return;
    };
    let Ok(field) = field.dyn_into::<HtmlElement>() else {
        return;
    };
    let _ = field.focus();
}

fn is_save_key(event: &ev::KeyboardEvent) -> bool {
    let is_command = event.meta_key() || event.ctrl_key();
    let is_enter = event.key() == "Enter";
    is_command && is_enter
}

fn paragraph_of(paragraph: String) -> impl IntoView {
    view! { <p>{paragraph}</p> }
}

/// The task's description, read as paragraphs and edited in place; Cmd or
/// Ctrl and Enter saves, Escape puts the text back.
#[component]
pub fn DescriptionBlock(
    #[prop(into)] paragraphs: Signal<Vec<String>>,
    on_save: Callback<Vec<String>>,
) -> impl IntoView {
    let editor_ref = NodeRef::<html::Div>::new();
    let is_editing = RwSignal::new(false);
    let draft = RwSignal::new(String::new());
    let is_empty = Signal::derive(move || paragraphs.with(|all| all.is_empty()));
    let shows_text = Signal::derive(move || {
        let is_reading = !is_editing.get();
        is_reading && !is_empty.get()
    });
    let shows_add = Signal::derive(move || {
        let is_reading = !is_editing.get();
        is_reading && is_empty.get()
    });
    // Effects run after mount, once the editor is in the page.
    Effect::new(move |_| {
        let Some(editor) = editor_ref.get() else {
            return;
        };
        focus_field(&editor);
    });
    let start_editing = move || {
        let text = paragraphs.with_untracked(|all| all.join("\n\n"));
        draft.set(text);
        is_editing.set(true);
    };
    let cancel = move || is_editing.set(false);
    let save = move || {
        let saved = draft.with_untracked(|text| paragraphs_of(text));
        on_save.run(saved);
        is_editing.set(false);
    };
    let handle_key_down = move |event: ev::KeyboardEvent| {
        if event.key() == "Escape" {
            event.prevent_default();
            event.stop_propagation();
            cancel();
            return;
        }
        if !is_save_key(&event) {
            return;
        }
        event.prevent_default();
        save();
    };
    let paragraph_views = move || {
        let all = paragraphs.get();
        let views = all.into_iter().map(paragraph_of);
        views.collect_view()
    };
    view! {
        <section aria-label="Description">
            <div class="flex h-7 items-center justify-between gap-2">
                <h3 class="text-[13px] font-medium">"Description"</h3>
                <Show when=move || shows_text.get()>
                    <Button
                        variant=ButtonVariant::Ghost
                        size=ButtonSize::Sm
                        on_click=move |_| start_editing()
                        class="text-muted-foreground"
                    >
                        <PencilIcon />
                        "Edit"
                    </Button>
                </Show>
            </div>
            <AnimatedSize class="mt-2">
                <Show when=move || shows_text.get()>
                    <div
                        on:dblclick=move |_| start_editing()
                        class="flex flex-col gap-3 text-sm leading-relaxed text-pretty"
                    >
                        {paragraph_views}
                    </div>
                </Show>
                <Show when=move || shows_add.get()>
                    <button
                        type="button"
                        on:click=move |_| start_editing()
                        class="text-muted-foreground hover:text-foreground focus-visible:ring-ring/25 inline-flex h-7 cursor-pointer items-center gap-1 rounded-md text-[13px] outline-none focus-visible:ring-[3px]"
                    >
                        <PlusIcon class="size-3.5" />
                        "Add a description"
                    </button>
                </Show>
                <Show when=move || is_editing.get()>
                    <div class="flex flex-col gap-2" node_ref=editor_ref>
                        <Textarea
                            value=draft
                            on_value_change=move |text: String| draft.set(text)
                            on:keydown=handle_key_down
                            attr:aria-label="Description"
                            attr:placeholder="What needs to happen, and why"
                            class="min-h-28 text-base leading-relaxed md:text-sm"
                        />
                        <div class="flex items-center justify-end gap-2">
                            <Button
                                variant=ButtonVariant::Ghost
                                size=ButtonSize::Sm
                                on_click=move |_| cancel()
                            >
                                "Cancel"
                            </Button>
                            <Button size=ButtonSize::Sm on_click=move |_| save()>
                                "Save"
                            </Button>
                        </div>
                    </div>
                </Show>
            </AnimatedSize>
        </section>
    }
}
