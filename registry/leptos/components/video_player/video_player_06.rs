use super::parts::control_row::{CARD, ControlRow};
use super::parts::scene::{Scene, SceneKind};
use crate::components::lib::media_clock::format_clock;
use crate::components::ui::audio_player::{
    MediaOptions, MediaSeekBar, SpeedButton, use_media_player,
};
use crate::components::ui::button::Button;
use crate::components::ui::progress::Progress;
use crate::components::ui::video_player::{VideoControls, VideoPlayer, VideoStage};
use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{CircleCheckIcon, LockIcon, PlayIcon};

const LESSON_COUNT: usize = 5;

const LAST: usize = LESSON_COUNT - 1;

#[derive(Clone, Copy, Debug, PartialEq)]
struct Lesson {
    title: &'static str,
    duration: f64,
    scene: SceneKind,
}

type Progression = [bool; LESSON_COUNT];

const LESSONS: [Lesson; LESSON_COUNT] = [
    Lesson {
        title: "What a tide table tells you",
        duration: 42_000.0,
        scene: SceneKind::Coast,
    },
    Lesson {
        title: "Reading heights and hours",
        duration: 36_000.0,
        scene: SceneKind::Lesson,
    },
    Lesson {
        title: "Wind against tide",
        duration: 51_000.0,
        scene: SceneKind::Balloon,
    },
    Lesson {
        title: "Entering a harbour at night",
        duration: 47_000.0,
        scene: SceneKind::Harbour,
    },
    Lesson {
        title: "Plan your own crossing",
        duration: 64_000.0,
        scene: SceneKind::Lesson,
    },
];

const STARTING_PROGRESS: Progression = [true, false, false, false, false];

const ROOT: &str = "@container w-full max-w-4xl p-3";

const GRID: &str = "grid gap-4 @2xl:grid-cols-[minmax(0,1fr)_17rem]";

const ROW: &str = "focus-visible:ring-ring/25 enabled:hover:bg-foreground/[0.04] flex w-full items-center gap-2.5 rounded-lg px-2 py-2 text-start text-[13px] transition-colors duration-150 outline-none focus-visible:ring-[3px] disabled:opacity-50";

const CURRENT_ROW: &str = "bg-primary/10 enabled:hover:bg-primary/10 font-medium";

fn row_class_of(is_current: bool) -> &'static str {
    if is_current {
        return CURRENT_ROW;
    }
    ""
}

fn is_locked(index: usize, done: Progression) -> bool {
    let is_last = index == LAST;
    let earlier = done.iter().take(LAST);
    let has_done_rest = earlier.copied().all(|is_done| is_done);
    is_last && !has_done_rest
}

fn done_count_of(done: Progression) -> usize {
    done.into_iter().filter(|is_done| *is_done).count()
}

fn with_done(mut done: Progression, index: usize) -> Progression {
    if let Some(slot) = done.get_mut(index) {
        *slot = true;
    }
    done
}

fn next_lesson_of(done: Progression) -> Option<usize> {
    done.iter().position(|is_done| !is_done)
}

fn options_of(index: usize) -> MediaOptions {
    MediaOptions::simulated(LESSONS[index].duration)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum RowState {
    Done,
    Open,
    Locked,
}

fn row_state_of(index: usize, done: Progression) -> RowState {
    if done[index] {
        return RowState::Done;
    }
    if is_locked(index, done) {
        return RowState::Locked;
    }
    RowState::Open
}

fn state_words_of(state: RowState) -> &'static str {
    match state {
        RowState::Done => "Finished",
        RowState::Open => "Not finished",
        RowState::Locked => "Opens after the other lessons",
    }
}

fn row_glyph_of(state: RowState) -> AnyView {
    match state {
        RowState::Done => {
            view! { <CircleCheckIcon class="text-success-foreground size-4 shrink-0" /> }.into_any()
        }
        RowState::Open => {
            view! { <PlayIcon class="text-muted-foreground size-4 shrink-0" /> }.into_any()
        }
        RowState::Locked => {
            view! { <LockIcon class="text-muted-foreground size-4 shrink-0" /> }.into_any()
        }
    }
}

#[component]
pub fn VideoPlayer06() -> impl IntoView {
    let player = use_media_player(options_of(1));
    let current = RwSignal::new(1_usize);
    let done = RwSignal::new(STARTING_PROGRESS);
    let lesson = Signal::derive(move || LESSONS[current.get()]);
    let scene = Signal::derive(move || lesson.get().scene);
    let label = Signal::derive(move || lesson.get().title.to_string());
    let count = move || done_count_of(done.get());
    let progress = Signal::derive(move || count() as f64);
    let open_lesson = move |index: usize| {
        current.set(index);
        player.load(options_of(index));
        player.play();
    };
    Effect::new(move |_| {
        if player.has_ended() {
            let index = current.get_untracked();
            done.update(|done| *done = with_done(*done, index));
        }
    });
    let next_step = move || {
        if !player.has_ended() {
            return ().into_any();
        }
        let Some(next) = next_lesson_of(done.get()) else {
            return view! {
                <p class="text-success-foreground text-[13px] font-medium">"Course finished"</p>
            }
            .into_any();
        };
        view! {
            <Button r#type="button" on_click=move |_: ev::MouseEvent| open_lesson(next)>
                "Start the next lesson"
            </Button>
        }
        .into_any()
    };
    let row = move |(index, item): (usize, Lesson)| {
        let is_current = move || index == current.get();
        let state = Memo::new(move |_| row_state_of(index, done.get()));
        view! {
            <li>
                <button
                    type="button"
                    class=move || cn(&[ROW, row_class_of(is_current())])
                    disabled=move || is_locked(index, done.get())
                    aria-current=move || is_current().then_some("true")
                    on:click=move |_| open_lesson(index)
                >
                    {move || row_glyph_of(state.get())}
                    <span class="min-w-0 flex-1 truncate">{item.title}</span>
                    <span class="sr-only">{move || state_words_of(state.get())}</span>
                    <span class="text-muted-foreground text-xs font-normal tabular-nums">
                        {format_clock(item.duration)}
                    </span>
                </button>
            </li>
        }
    };
    let rows = LESSONS.into_iter().enumerate().map(row).collect_view();
    view! {
        <div class=cn(&[CARD, ROOT])>
            <div class=GRID>
                <div class="min-w-0">
                    <VideoPlayer player=player label=label class="rounded-lg">
                        <VideoStage player=player>
                            <Scene kind=scene time=player.position />
                        </VideoStage>
                        <VideoControls player=player>
                            <MediaSeekBar player=player label="Seek in the lesson" />
                            <ControlRow player=player>
                                <SpeedButton player=player />
                            </ControlRow>
                        </VideoControls>
                    </VideoPlayer>
                    <div class="flex min-h-12 flex-wrap items-center justify-between gap-2 pt-3">
                        <div class="min-w-0">
                            <h3 class="truncate text-sm font-medium">
                                {move || lesson.get().title}
                            </h3>
                            <p class="text-muted-foreground text-xs">
                                {move || format!("Lesson {} of {LESSON_COUNT}", current.get() + 1)}
                            </p>
                        </div>
                        {next_step}
                    </div>
                </div>
                <div class="flex min-w-0 flex-col gap-3">
                    <div class="flex flex-col gap-2 px-2">
                        <div class="flex items-baseline justify-between">
                            <h4 class="text-sm font-medium">"Tides for beginners"</h4>
                            <span class="text-muted-foreground text-xs tabular-nums">
                                {move || format!("{} of {LESSON_COUNT} finished", count())}
                            </span>
                        </div>
                        <Progress
                            value=progress
                            max=LESSON_COUNT as f64
                            attr:aria-label="Lessons finished"
                        />
                    </div>
                    <ol class="flex flex-col gap-0.5">{rows}</ol>
                    <Show when=move || is_locked(LAST, done.get())>
                        <p class="text-muted-foreground px-2 text-xs">
                            "The last lesson opens once the others are finished"
                        </p>
                    </Show>
                </div>
            </div>
        </div>
    }
}
