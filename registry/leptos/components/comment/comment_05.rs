use leptos::html::Section;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::HtmlElement;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{CheckIcon, ChevronDownIcon};

use crate::components::ui::animated_size::{AnimatedSize, AnimatedSizeAs, SizeAxis};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use super::parts::comment_model::{CommentItem, comment_of, comment_word_of};
use super::parts::comment_parts::CommentBlock;
use super::parts::motion_parts::Swap;
use super::parts::people::{CURRENT_USER_ID, actor_name_of};

const SECTION: &str =
    "bg-foreground/[0.025] w-full max-w-md rounded-xl p-3 transition-colors duration-200";

const RESOLVED_GLYPH: &str = "bg-success/15 text-success-foreground flex size-5 shrink-0 items-center justify-center rounded-full";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ThreadState {
    Open,
    Resolved,
    Peeking,
}

fn thread() -> Vec<CommentItem> {
    vec![
        comment_of(
            "t1",
            "tomas",
            "2026-11-05T09:10:00",
            "Do we round amounts before or after the totals row? Rounding each line first can leave the total one cent off.",
        ),
        comment_of(
            "t2",
            "leo",
            "2026-11-05T09:26:00",
            "After. The totals use the raw values, and each line is rounded only when it is written.",
        ),
        comment_of(
            "t3",
            "sana",
            "2026-11-05T09:40:00",
            "That matches what finance does in the ledger. Good to resolve.",
        ),
    ]
}

fn section_class_of(is_folded: bool) -> String {
    if is_folded {
        return cn(&[SECTION, "bg-success/[0.06]"]);
    }
    SECTION.to_string()
}

fn footer_key_of(state: ThreadState) -> String {
    if state == ThreadState::Open {
        return "resolve".to_string();
    }
    "reopen".to_string()
}

fn resolved_by() -> String {
    let name = actor_name_of(CURRENT_USER_ID);
    format!("Resolved by {name}")
}

/// Focuses the last button of the thread: the one that shows it when it is
/// folded, else the footer's.
fn focus_last_button(section: &HtmlElement) {
    let Ok(buttons) = section.query_selector_all("button") else {
        return;
    };
    let count = buttons.length();
    let Some(last_index) = count.checked_sub(1) else {
        return;
    };
    let Some(button) = buttons.get(last_index) else {
        return;
    };
    let Ok(button) = button.dyn_into::<HtmlElement>() else {
        return;
    };
    let _ = button.focus();
}

#[component]
fn ResolvedGlyph(#[prop(optional)] class: &'static str) -> impl IntoView {
    let classes = cn(&[RESOLVED_GLYPH, class]);
    view! {
        <span class=classes>
            <CheckIcon stroke_width=2.75 class="size-3" />
        </span>
    }
}

#[component]
fn ResolvedSummary(on_show: Callback<()>) -> impl IntoView {
    let comments = thread();
    let count = comments.len();
    let word = comment_word_of(count);
    let first_body = comments[0].body.clone();
    let summary = format!("{count} {word} · {first_body}");
    view! {
        <div class="flex items-center gap-3">
            <ResolvedGlyph />
            <div class="min-w-0 flex-1">
                <p class="text-[13px] font-medium">{resolved_by()}</p>
                <p class="text-muted-foreground truncate text-xs">{summary}</p>
            </div>
            <Button variant=ButtonVariant::Ghost size=ButtonSize::Sm on_click=move |_| on_show.run(())>
                "Show thread"
            </Button>
        </div>
    }
}

#[component]
fn ThreadBody() -> impl IntoView {
    let rows = thread()
        .into_iter()
        .map(|comment| view! { <li><CommentBlock comment=comment /></li> })
        .collect_view();
    view! { <ul class="flex flex-col gap-3">{rows}</ul> }
}

/// A discussion thread that folds into one line once resolved, and can be
/// peeked at or reopened.
#[component]
pub fn Comment05() -> impl IntoView {
    let state = RwSignal::new(ThreadState::Open);
    let has_acted = StoredValue::new(false);
    let section_ref = NodeRef::<Section>::new();
    let is_folded = move || state.get() == ThreadState::Resolved;
    let is_peeking = move || state.get() == ThreadState::Peeking;
    let is_open = Signal::derive(move || state.get() == ThreadState::Open);
    let footer_key = Signal::derive(move || footer_key_of(state.get()));
    Effect::new(move |_| {
        state.track();
        if !has_acted.get_value() {
            return;
        }
        if let Some(section) = section_ref.get_untracked() {
            focus_last_button(&section);
        }
    });
    let move_to = move |next: ThreadState| {
        has_acted.set_value(true);
        state.set(next);
    };
    let toggle_resolved = move |_| {
        if is_open.get_untracked() {
            move_to(ThreadState::Resolved);
            return;
        }
        move_to(ThreadState::Open);
    };
    let footer_view = move || {
        if is_open.get() {
            return view! {
                <span class="inline-flex items-center gap-2">
                    <CheckIcon />
                    "Resolve thread"
                </span>
            }
            .into_any();
        }
        view! { "Reopen" }.into_any()
    };
    let summary = move || {
        view! { <ResolvedSummary on_show=Callback::new(move |_| move_to(ThreadState::Peeking)) /> }
    };
    view! {
        <section
            aria-label="Discussion thread"
            class=move || section_class_of(is_folded())
            node_ref=section_ref
        >
            <AnimatedSize>
                <Show when=move || !is_folded() fallback=summary>
                    <div class="flex flex-col gap-3">
                        <Show when=is_peeking>
                            <p class="text-muted-foreground flex items-center gap-2 text-xs">
                                <ResolvedGlyph class="size-4" />
                                {resolved_by()}
                            </p>
                        </Show>
                        <ThreadBody />
                        <div class="flex items-center justify-end gap-1">
                            <Show when=is_peeking>
                                <Button
                                    variant=ButtonVariant::Ghost
                                    size=ButtonSize::Sm
                                    on_click=move |_| move_to(ThreadState::Resolved)
                                >
                                    <ChevronDownIcon class="rotate-180" />
                                    "Fold"
                                </Button>
                            </Show>
                            <Button variant=ButtonVariant::Outline size=ButtonSize::Sm on_click=toggle_resolved>
                                <AnimatedSize r#as=AnimatedSizeAs::Span axis=SizeAxis::Width>
                                    <Swap swap_key=footer_key>{footer_view}</Swap>
                                </AnimatedSize>
                            </Button>
                        </div>
                    </div>
                </Show>
            </AnimatedSize>
        </section>
    }
}
