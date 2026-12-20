use leptos::prelude::*;
use ndekoui_leptos::icons::{ChevronDownIcon, FileTextIcon};
use ndekoui_leptos::{cn, use_id};

use crate::components::hooks::use_follow_bottom::{FollowBottomOptions, use_follow_bottom};
use crate::components::lib::demonstration::pressed_quiet_of;
use crate::components::lib::words::count_of;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::chat_motion::{Fold, Swap};
use crate::components::ui::spinner::Spinner;
use crate::components::ui::streamed_text::StreamedText;

use super::data::{MEMO, MEMO_TITLE, MemoSection, RECEIVERS, memo_words};
use super::session::{Stage, WORD_MS};
use super::share_request::people_of;

const KEYCAP: &str = "keycap-3d text-muted-foreground inline-flex size-7 shrink-0 items-center justify-center rounded-md";

const SECTION_TOGGLE: &str = "hover:bg-foreground/[0.04] focus-visible:ring-ring/25 -mx-1.5 flex h-8 flex-1 cursor-pointer items-center gap-1.5 rounded-md px-1.5 text-start text-[13px] font-medium transition-[background-color,scale] duration-150 outline-none focus-visible:ring-[3px] focus-visible:ring-inset";

const CHEVRON: &str = "text-muted-foreground size-3.5 shrink-0 transition-transform duration-200 ease-(--ease-out-strong)";

fn status_of(stage: Stage, sections_started: usize, sections_done: usize) -> String {
    if sections_started == 0 {
        return "Written while the agent reads".to_string();
    }
    let is_writing = sections_started > sections_done;
    if is_writing {
        let writing_index = sections_started - 1;
        let section = &MEMO[writing_index];
        return format!("Writing {}", section.heading);
    }
    let is_complete = sections_done == MEMO.len();
    if !is_complete {
        return "Reading the next source".to_string();
    }
    if stage == Stage::Shared {
        let people = people_of(RECEIVERS.len());
        return format!("Shared with {people}");
    }
    let words = count_of(memo_words(), "word", None);
    format!("Draft ready, {words}")
}

fn chevron_turn_of(is_folded: bool) -> &'static str {
    if is_folded {
        return "-rotate-90";
    }
    "rotate-0"
}

fn press_key_of(section: &MemoSection) -> String {
    format!("section-{}", section.id)
}

/// One section of the memo: its heading folds it, its text streams in
/// while it is written.
#[component]
fn SectionBlock(
    section: &'static MemoSection,
    index: usize,
    sections_done: Signal<usize>,
    folded_sections: Signal<Vec<&'static str>>,
    pressed: Signal<Option<&'static str>>,
    is_active: Signal<bool>,
    on_toggle: Callback<&'static str>,
) -> impl IntoView {
    let body_id = use_id();
    let id = section.id;
    let press_key = press_key_of(section);
    let is_streaming = Signal::derive(move || index >= sections_done.get());
    let is_folded = Signal::derive(move || folded_sections.with(|folded| folded.contains(&id)));
    let is_open = Signal::derive(move || !is_folded.get());
    let expanded = move || is_open.get().to_string();
    let toggle_class = move || {
        let is_pressed = pressed.get() == Some(press_key.as_str());
        cn(&[SECTION_TOGGLE, pressed_quiet_of(is_pressed)])
    };
    let chevron_class = Signal::derive(move || cn(&[CHEVRON, chevron_turn_of(is_folded.get())]));
    let controls = body_id.clone();

    view! {
        <section class="flex flex-col transition-opacity duration-300 starting:opacity-0">
            <h3 class="flex">
                <button
                    type="button"
                    aria-expanded=expanded
                    aria-controls=controls
                    on:click=move |_| on_toggle.run(id)
                    class=toggle_class
                >
                    <ChevronDownIcon class=chevron_class />
                    {section.heading}
                </button>
            </h3>
            <Fold open=is_open id=body_id>
                <p class="text-foreground/85 ps-5 pb-2 text-[13px] leading-relaxed">
                    <StreamedText
                        text=section.text.to_string()
                        is_streaming=is_streaming
                        is_active=is_active
                        word_ms=WORD_MS
                    />
                </p>
            </Fold>
        </section>
    }
}

fn started_sections_of(sections_started: usize) -> Vec<(usize, &'static MemoSection)> {
    let started = MEMO.iter().take(sections_started);
    started.enumerate().collect()
}

/// The memo the agent writes as it reads: a status line, the step that
/// runs when the thread is out of sight, and the sections as they arrive.
#[component]
pub fn MemoPanel(
    #[prop(into)] stage: Signal<Stage>,
    #[prop(into)] sections_started: Signal<usize>,
    #[prop(into)] sections_done: Signal<usize>,
    #[prop(into)] folded_sections: Signal<Vec<&'static str>>,
    #[prop(into)] step_in_progress: Signal<Option<&'static str>>,
    #[prop(into)] pressed: Signal<Option<&'static str>>,
    #[prop(into)] is_active: Signal<bool>,
    on_toggle_section: Callback<&'static str>,
    class: &'static str,
) -> impl IntoView {
    let follow = use_follow_bottom(FollowBottomOptions::default());
    let status =
        Signal::derive(move || status_of(stage.get(), sections_started.get(), sections_done.get()));
    let step_key = Signal::derive(move || {
        let step = step_in_progress.get();
        step.unwrap_or_default().to_string()
    });
    let has_step = move || step_in_progress.with(Option::is_some);
    let is_empty = move || sections_started.get() == 0;
    let sections = move || started_sections_of(sections_started.get());
    let classes = cn(&["flex min-h-0 flex-col gap-3", class]);

    view! {
        <div class=classes>
            <header class="flex items-center gap-2.5">
                <span aria-hidden="true" class=KEYCAP>
                    <FileTextIcon class="size-3.5" />
                </span>
                <div class="flex min-w-0 flex-1 flex-col leading-tight">
                    <h2 class="truncate text-sm font-medium">{MEMO_TITLE}</h2>
                    <Swap swap_key=status class="text-muted-foreground text-xs">
                        {move || status.get()}
                    </Swap>
                </div>
            </header>

            <Show when=has_step>
                <p class="bg-foreground/[0.04] text-muted-foreground flex h-8 shrink-0 items-center gap-2 overflow-hidden rounded-lg px-2.5 text-xs">
                    <Spinner attr:aria-hidden="true" class="[&_svg]:size-3.5" />
                    <Swap swap_key=step_key>{move || step_key.get()}</Swap>
                </p>
            </Show>

            <div
                node_ref=follow.scroller
                on:scroll=move |_| follow.update_pinned()
                class="-mx-1.5 min-h-0 flex-1 overflow-y-auto px-1.5"
            >
                <div node_ref=follow.content.node() class="flex flex-col gap-1">
                    <Show when=is_empty>
                        <p class="text-muted-foreground text-[13px] leading-relaxed">
                            "Nothing written yet. Each section appears here as the agent reads the source it comes from."
                        </p>
                    </Show>
                    <For each=sections key=|(_, section)| section.id let:entry>
                        <SectionBlock
                            section=entry.1
                            index=entry.0
                            sections_done=sections_done
                            folded_sections=folded_sections
                            pressed=pressed
                            is_active=is_active
                            on_toggle=on_toggle_section
                        />
                    </For>
                </div>
            </div>

            <footer class="flex shrink-0 items-center gap-2">
                <Badge variant=BadgeVariant::Secondary>"Illustrative figures"</Badge>
            </footer>
        </div>
    }
}
