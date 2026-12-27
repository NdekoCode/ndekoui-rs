use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{CheckIcon, ListChecksIcon, PlayIcon};

use crate::components::ui::audio_player::{MediaOptions, MediaPlayer};

use super::data::LESSONS;
use super::dom::show_video;
use super::model::{Course, Standing, clock_of, standing_text_of};

const ROW: &str = "focus-visible:ring-ring/25 flex w-full cursor-pointer items-center gap-3 rounded-lg px-2.5 py-2.5 text-left outline-none transition-colors duration-150 focus-visible:ring-[3px] focus-visible:ring-inset";

const MARK: &str = "flex size-7 shrink-0 items-center justify-center rounded-full transition-colors duration-200 [&_svg]:size-3.5";

fn row_look_of(is_current: bool) -> &'static str {
    if is_current {
        return "bg-foreground/[0.07]";
    }
    "hover:bg-foreground/[0.03]"
}

fn mark_look_of(standing: Standing) -> &'static str {
    match standing {
        Standing::Fresh => "bg-foreground/5 text-muted-foreground",
        Standing::Watched => "bg-warning/10 text-warning-foreground",
        Standing::Done => "bg-success/10 text-success-foreground",
    }
}

fn current_of(is_current: bool) -> Option<&'static str> {
    if is_current {
        return Some("step");
    }
    None
}

pub fn open_lesson(course: RwSignal<Course>, player: MediaPlayer, lesson: usize) {
    let left_at = player.position.get_untracked();
    course.update(|course| course.open(lesson, left_at));
    let position = course.with_untracked(Course::position);
    let options = MediaOptions::simulated(LESSONS[lesson].duration);
    player.load(options.starting_at(position));
    show_video();
}

#[component]
fn LessonRow(index: usize, course: RwSignal<Course>, player: MediaPlayer) -> impl IntoView {
    let lesson = LESSONS[index];
    let standing = Memo::new(move |_| course.with(|course| course.standing(index)));
    let is_current = Memo::new(move |_| course.with(|course| course.current == index));
    let mark = move || match standing.get() {
        Standing::Fresh => view! { <PlayIcon /> }.into_any(),
        Standing::Watched => view! { <ListChecksIcon /> }.into_any(),
        Standing::Done => view! { <CheckIcon /> }.into_any(),
    };
    view! {
        <li>
            <button
                type="button"
                aria-current=move || current_of(is_current.get())
                on:click=move |_| open_lesson(course, player, index)
                class=move || cn(&[ROW, row_look_of(is_current.get())])
            >
                <span
                    aria-hidden="true"
                    class=move || cn(&[MARK, mark_look_of(standing.get())])
                >
                    {mark}
                </span>
                <span class="min-w-0 flex-1">
                    <span class="block truncate text-[13px] font-medium">{lesson.title}</span>
                    <span class="text-muted-foreground block text-xs">
                        {move || standing_text_of(standing.get())}
                    </span>
                </span>
                <span class="text-muted-foreground text-xs tabular-nums">
                    {clock_of(lesson.duration)}
                </span>
            </button>
        </li>
    }
}

#[component]
pub fn Lessons(course: RwSignal<Course>, player: MediaPlayer) -> impl IntoView {
    let rows = (0..LESSONS.len())
        .map(|index| view! { <LessonRow index=index course=course player=player /> })
        .collect_view();
    view! {
        <ol aria-label="Lessons" class="flex flex-col gap-px">
            {rows}
        </ol>
    }
}
