use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{BookmarkIcon, MicIcon};
use ndekoui_leptos::use_prefers_reduced_motion;

use crate::components::ui::avatar::Avatar;

use super::data::{Line, SPEAKERS};
use super::dom::reveal_later;
use super::model::{Phase, Share, Spoken, clock_of};
use super::store::{Store, act};

const CHIP: &str = "inline-flex h-7 max-w-full cursor-pointer items-center gap-1.5 rounded-full ps-1 pe-2.5 text-xs outline-none transition-[background-color,scale] duration-150 active:scale-[0.97] focus-visible:ring-[3px] focus-visible:ring-ring/25";

const LINE: &str = "scroll-my-24 flex gap-3 rounded-lg px-3 py-2 transition-[background-color,opacity] duration-200 starting:opacity-0";

fn chip_tone_of(is_chosen: bool) -> &'static str {
    if is_chosen {
        return "bg-primary/10 text-primary-ink";
    }
    "bg-foreground/[0.05] hover:bg-foreground/[0.08]"
}

fn line_tone_of(is_focused: bool) -> &'static str {
    if is_focused {
        return "bg-primary/10";
    }
    "bg-transparent"
}

fn share_style_of(share: Share) -> String {
    let color = SPEAKERS[share.speaker].color;
    format!("width:{:.1}%;background-color:{color}", share.percent)
}

fn percent_of(shares: &[Share], speaker: usize) -> f64 {
    let found = shares.iter().find(|share| share.speaker == speaker);
    found.map_or(0.0, |share| share.percent)
}

#[component]
fn Voices(store: Store) -> impl IntoView {
    let shares = Memo::new(move |_| {
        let shares = store.with(|recorder| recorder.meeting().map(|meeting| meeting.shares()));
        shares.unwrap_or_default()
    });
    let speakers = Memo::new(move |_| {
        let shares = shares.get().into_iter();
        shares.map(|share| share.speaker).collect::<Vec<usize>>()
    });
    let bars = move || {
        let shares = shares.get().into_iter();
        let bars = shares.map(|share| {
            view! { <span class="h-full rounded-full" style=share_style_of(share)></span> }
        });
        bars.collect_view()
    };
    let chip = move |speaker: usize| {
        let name = SPEAKERS[speaker].name;
        let is_chosen =
            Memo::new(move |_| store.with(|recorder| recorder.speaker == Some(speaker)));
        let percent = move || {
            let percent = shares.with(|shares| percent_of(shares, speaker));
            format!("{percent:.0}%")
        };
        view! {
            <button
                type="button"
                aria-pressed=move || is_chosen.get().to_string()
                class=move || cn(&[CHIP, chip_tone_of(is_chosen.get())])
                on:click=move |_| act(store, |recorder| recorder.toggle_speaker(speaker))
            >
                <Avatar seed=name class="size-5" />
                <span class="truncate">{name}</span>
                <span class="text-muted-foreground tabular-nums">{percent}</span>
            </button>
        }
    };
    view! {
        <section aria-label="Share of the talking" class="flex flex-col gap-2">
            <div aria-hidden="true" class="flex h-1.5 gap-0.5 overflow-hidden rounded-full">
                {bars}
            </div>
            <div class="flex flex-wrap gap-1">
                <For each=move || speakers.get() key=|speaker| *speaker children=chip />
            </div>
        </section>
    }
}

#[component]
fn SpokenLine(store: Store, spoken: Memo<Vec<Spoken>>, line: Line) -> impl IntoView {
    let speaker = SPEAKERS[line.speaker];
    let is_focused = Memo::new(move |_| store.with(|recorder| recorder.focused == Some(line.at)));
    let said = Memo::new(move |_| {
        spoken.with(|spoken| spoken.iter().find(|said| said.line == line).cloned())
    });
    let text = move || said.with(|said| said.as_ref().map(|said| said.text.clone()));
    let is_marked = move || said.with(|said| said.as_ref().is_some_and(|said| said.is_marked));
    view! {
        <li
            data-line=line.at.to_string()
            aria-current=move || is_focused.get().then_some("true")
            class=move || cn(&[LINE, line_tone_of(is_focused.get())])
        >
            <Avatar seed=speaker.name class="mt-0.5 size-7 shrink-0" />
            <div class="min-w-0 flex-1">
                <p class="flex items-center gap-2 text-xs">
                    <span class="truncate font-medium">{speaker.name}</span>
                    <span class="text-muted-foreground tabular-nums">
                        {clock_of(f64::from(line.at))}
                    </span>
                    <Show when=is_marked>
                        <span class="text-primary-ink inline-flex items-center gap-1">
                            <BookmarkIcon class="size-3" fill="currentColor" />
                            "Marked"
                        </span>
                    </Show>
                </p>
                <p class="pt-0.5 text-[15px] leading-6 text-pretty">{text}</p>
            </div>
        </li>
    }
}

#[component]
pub fn Transcript(store: Store) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let spoken = Memo::new(move |_| {
        store.with(|recorder| {
            let meeting = recorder.meeting();
            let spoken = meeting.map(|meeting| meeting.spoken(recorder.speaker));
            spoken.unwrap_or_default()
        })
    });
    let last_at = Memo::new(move |_| {
        let is_followed =
            store.with(|recorder| recorder.is_live_open() && recorder.phase == Phase::Recording);
        let last = spoken.with(|spoken| spoken.last().map(|said| said.line.at));
        last.filter(|_| is_followed)
    });
    let focused = Memo::new(move |_| store.with(|recorder| recorder.focused));
    Effect::new(move |_| {
        let target = focused.get().or(last_at.get());
        if let Some(at) = target {
            let is_calm = should_reduce_motion.get_untracked();
            reveal_later(format!("[data-line=\"{at}\"]"), is_calm);
        }
    });
    let open = Memo::new(move |_| store.with(|recorder| recorder.open));
    let lines = move || {
        let open = open.get();
        let lines = spoken.get().into_iter();
        let lines = lines.map(move |said| (open, said.line));
        lines.collect::<Vec<(u32, Line)>>()
    };
    view! {
        <div class="mx-auto flex w-full max-w-2xl flex-col gap-4 px-3 pt-2 pb-36">
            <div class="px-3">
                <Voices store=store />
            </div>
            <Show when=move || spoken.with(Vec::is_empty)>
                <div class="text-muted-foreground flex flex-col items-center gap-2 py-16 text-center">
                    <MicIcon class="size-5" />
                    <p class="text-[13px]">
                        "Nobody has spoken yet. Words appear here as they are said."
                    </p>
                </div>
            </Show>
            <ol class="flex flex-col gap-0.5">
                <For
                    each=lines
                    key=|(open, line)| (*open, line.at)
                    children=move |(_, line)| {
                        view! { <SpokenLine store=store spoken=spoken line=line /> }
                    }
                />
            </ol>
        </div>
    }
}
