use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::UsersRoundIcon;
use ndekoui_leptos::progress::number_text;
use ndekoui_leptos::use_prefers_reduced_motion;

use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::replay_button::ReplayButton;

use super::data::{
    BLOCK_SHARE, BLOCKS, BUSYWORK_AFTER, BUSYWORK_BEFORE, CAPTION_WORDS, FLIP_COUNT, FLIPS_START,
    SECTION, WORDS_END, flip_rank_of,
};

const TICK_COUNT: i32 = 40;

const TICK_MS: i32 = 110;

const FIRST_TICK_MS: i32 = 1000;

const LOOP_AFTER_MS: i32 = 3800;

const ROUNDING_GUARD: f64 = 0.0001;

fn clamped(value: f64) -> f64 {
    let at_least_none = f64::from(0).max(value);
    f64::from(1).min(at_least_none)
}

fn tick_after_of(index: i32) -> i32 {
    if index == 0 {
        return FIRST_TICK_MS;
    }
    TICK_MS
}

const TICK_VALUES: [usize; 40] = [
    1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26,
    27, 28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40,
];

fn lit_words_of(progress: f64) -> f64 {
    let share = clamped(progress / WORDS_END);
    let words = share * (CAPTION_WORDS.len() as f64);
    (words + 0.5).floor()
}

fn flipped_of(progress: f64) -> f64 {
    let span = f64::from(1) - FLIPS_START;
    let since_start = progress - FLIPS_START;
    let share = clamped(since_start / span);
    let blocks = share * f64::from(FLIP_COUNT);
    (blocks + ROUNDING_GUARD).floor()
}

fn is_judgment(block_index: i32, flipped: f64) -> bool {
    if block_index >= BUSYWORK_BEFORE {
        return true;
    }
    let rank = flip_rank_of(block_index);
    let Some(rank) = rank else {
        return false;
    };
    f64::from(rank) < flipped
}

fn block_tone_of(is_judgment_block: bool) -> &'static str {
    if is_judgment_block {
        return "bg-primary scale-y-100";
    }
    "bg-foreground/[0.16] scale-y-[0.7]"
}

fn word_tone_of(is_lit: bool) -> &'static str {
    if is_lit {
        return "text-foreground";
    }
    "text-foreground/25"
}

fn phase_of(flipped: f64) -> &'static str {
    if flipped == f64::from(0) {
        return "Before the agent";
    }
    if flipped >= f64::from(FLIP_COUNT) {
        return "With the agent";
    }
    "The agent takes over"
}

fn percent_label(blocks: f64) -> String {
    let share = blocks * f64::from(BLOCK_SHARE);
    let percent = (share + 0.5).floor();
    format!("{}%", number_text(percent))
}

fn shown_of(progress: Option<f64>, is_autoplaying: bool, tick: i32) -> f64 {
    if let Some(progress) = progress {
        return clamped(progress);
    }
    if is_autoplaying {
        return f64::from(tick) / f64::from(TICK_COUNT);
    }
    f64::from(1)
}

fn word_of(
    (index, word): (i32, &'static str),
    progress: Option<f64>,
    tick: RwSignal<i32>,
    is_autoplaying: Signal<bool>,
) -> impl IntoView + use<> {
    let shown = move || shown_of(progress, is_autoplaying.get(), tick.get());
    let lit_words = move || lit_words_of(shown());
    view! {
        <span
            class=move || cn(&["transition-colors duration-300 ease-(--ease-out-strong)", word_tone_of(f64::from(index) < lit_words())])
        >
            {word}
            {" "}
        </span>
    }
}

fn block_index_of(
    block_index: usize,
    progress: Option<f64>,
    tick: RwSignal<i32>,
    is_autoplaying: Signal<bool>,
) -> impl IntoView + use<> {
    let shown = move || shown_of(progress, is_autoplaying.get(), tick.get());
    let flipped = move || flipped_of(shown());
    view! {
        <span
            aria-hidden="true"
            class=move || cn(&["flex-1 origin-bottom rounded-[3px] transition-[background-color,scale] duration-300 ease-(--ease-out-strong)", block_tone_of(is_judgment(block_index as i32, flipped()))])
        />
    }
}

#[component]
pub fn WorkSplit(
    #[prop(optional)] progress: Option<f64>,
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    let caller_classes = move || {
        let caller_class = class.get();
        caller_class.unwrap_or_default()
    };
    let tick = RwSignal::new(0);
    let should_reduce_motion = use_prefers_reduced_motion();
    let is_controlled = progress.is_some();
    let autoplay = use_autoplay::<leptos::html::Section>(
        (0..)
            .zip(TICK_VALUES.iter())
            .map(|(index, &value)| {
                AutoplayStep::new(f64::from(tick_after_of(index)), move || {
                    tick.set(value as i32)
                })
            })
            .collect::<Vec<_>>(),
        AutoplayOptions::new()
            .loop_after(f64::from(LOOP_AFTER_MS))
            .on_reset(move || tick.set(0))
            .enabled(!is_controlled),
    );
    let is_autoplaying = autoplay.is_autoplaying;
    let restart = move || autoplay.restart.run(());
    let shown = move || shown_of(progress, is_autoplaying.get(), tick.get());
    let flipped = move || flipped_of(shown());
    let busy_blocks = move || f64::from(BUSYWORK_BEFORE) - flipped();
    let judgment_blocks = move || (BLOCKS.len() as f64) - busy_blocks();
    let phase = move || phase_of(flipped());
    let plays_itself = !is_controlled;
    let has_ended = move || !is_autoplaying.get();
    let can_play = move || !should_reduce_motion.get();
    let can_replay = move || plays_itself && has_ended() && can_play();
    let before_share = percent_label(f64::from(BUSYWORK_BEFORE));
    let after_share = percent_label(f64::from(BUSYWORK_AFTER));
    let summary = format!(
        "Before the agent, {before_share} of the week is busywork. With the agent, {after_share}."
    );
    let caption_words = (0..)
        .zip(CAPTION_WORDS.iter().copied())
        .map(|entry| word_of(entry, progress, tick, is_autoplaying));
    let caption_words = caption_words.collect_view();
    let blocks = BLOCKS
        .iter()
        .copied()
        .map(|entry| block_index_of(entry, progress, tick, is_autoplaying));
    let blocks = blocks.collect_view();
    let is_shown = Signal::derive(can_replay);
    let swap_key = Signal::derive(move || phase().to_string());
    view! {
        <section node_ref=autoplay.node_ref class=move || cn(&["@container", &caller_classes()])>
            <div class="mx-auto flex max-w-4xl flex-col gap-8 px-4 py-16 @2xl:px-6 @2xl:py-24">
                <div class="flex flex-wrap items-center justify-between gap-x-4 gap-y-2">
                    <p class="text-primary-ink flex items-center gap-1.5 text-[13px] font-medium">
                        <UsersRoundIcon class="size-4" />
                        {SECTION.label}
                    </p>
                    <div class="flex items-center gap-2">
                        <ReplayButton
                            is_shown=is_shown
                            on_replay=move |_| restart()
                            label="Replay"
                        />
                        <Badge variant=BadgeVariant::Secondary>"Illustrative"</Badge>
                    </div>
                </div>
                <p class="text-xl font-semibold text-balance @2xl:text-3xl">{caption_words}</p>
                <div class="flex flex-col gap-3">
                    <p class="text-muted-foreground text-[13px]">
                        <Swap swap_key=swap_key>{phase}</Swap>
                    </p>
                    <div role="img" aria-label=summary.clone() class="flex h-12 gap-[3px]">
                        {blocks}
                    </div>
                    <dl class="grid grid-cols-2 gap-4 text-[13px]">
                        <div class="flex flex-col gap-0.5">
                            <dt class="text-muted-foreground flex items-center gap-2">
                                <span class="bg-foreground/[0.16] size-2 rounded-[2px]" />
                                "Busywork"
                            </dt>
                            <dd class="w-12 text-2xl font-semibold tabular-nums">
                                {move || percent_label(busy_blocks())}
                            </dd>
                        </div>
                        <div class="flex flex-col items-end gap-0.5 text-end">
                            <dt class="text-muted-foreground flex items-center gap-2">
                                "Judgment"
                                <span class="bg-primary size-2 rounded-[2px]" />
                            </dt>
                            <dd class="w-12 text-2xl font-semibold tabular-nums">
                                {move || percent_label(judgment_blocks())}
                            </dd>
                        </div>
                    </dl>
                    <p class="text-muted-foreground text-xs">{SECTION.note}</p>
                </div>
            </div>
        </section>
    }
}
