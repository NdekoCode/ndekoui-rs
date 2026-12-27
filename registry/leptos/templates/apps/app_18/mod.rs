pub mod data;
pub mod dom;
pub mod drawing;
pub mod lessons;
pub mod model;
pub mod notes;
pub mod quiz;
pub mod scene;
pub mod theatre;

use leptos::ev;
use leptos::prelude::*;

use crate::components::ui::audio_player::{MediaOptions, MediaPlayer, use_media_player};
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::segments::{Segment, Segments};

use self::data::LESSONS;
use self::lessons::{Lessons, open_lesson};
use self::model::{COUNT, Course, share_of};
use self::notes::Notes;
use self::quiz::Quiz;
use self::theatre::Theatre;

fn first_media() -> MediaOptions {
    let course = Course::new();
    let options = MediaOptions::simulated(course.lesson().duration);
    options.starting_at(course.position())
}

fn act_on_key(event: &ev::KeyboardEvent, course: RwSignal<Course>, player: MediaPlayer) {
    let current = course.with_untracked(|course| course.current);
    let key = event.key();
    let lesson = match key.as_str() {
        "[" => current.checked_sub(1),
        "]" => course.with_untracked(Course::next),
        _ => None,
    };
    if let Some(lesson) = lesson {
        open_lesson(course, player, lesson);
    }
}

fn side_segments() -> Vec<Segment> {
    vec![
        Segment::new("lessons", "Lessons"),
        Segment::new("notes", "Notes"),
    ]
}

#[component]
fn Headline(course: RwSignal<Course>) -> impl IntoView {
    let done = Memo::new(move |_| course.with(Course::done_count));
    view! {
        <header class="flex shrink-0 items-center gap-4 px-4 py-3 @3xl:px-5">
            <div class="min-w-0 flex-1">
                <h1 class="truncate text-sm font-semibold">"Paper and thread"</h1>
                <p class="text-muted-foreground truncate text-xs">
                    "A first book by hand, with Wilma Aster"
                </p>
            </div>
            <div class="flex shrink-0 items-center gap-3">
                <span class="text-muted-foreground text-xs tabular-nums">
                    {move || done.get()} " of " {COUNT} " done"
                </span>
                <div
                    aria-hidden="true"
                    class="bg-foreground/10 hidden h-1.5 w-32 overflow-hidden rounded-full @lg:block"
                >
                    <span
                        class="bg-primary block h-full origin-left rounded-full transition-transform duration-300 ease-(--ease-out-strong) motion-reduce:transition-none"
                        style=move || share_of(done.get())
                    ></span>
                </div>
            </div>
        </header>
    }
}

#[component]
pub fn App18() -> impl IntoView {
    let course = RwSignal::new(Course::new());
    let player = use_media_player(first_media());
    Effect::new(move |_| {
        if player.has_ended() {
            course.update(Course::mark_watched);
        }
    });
    let lesson = Memo::new(move |_| course.with(Course::lesson));
    let number = move || course.with(|course| course.current + 1);
    let side = Signal::derive(move || course.with(|course| course.side.clone()));
    let is_notes = Memo::new(move |_| side.with(|side| side == "notes"));
    let message = Memo::new(move |_| course.with(|course| course.spoken.clone()));
    let lessons = move || view! { <Lessons course=course player=player /> };
    view! {
        <div
            tabindex="-1"
            on:keydown=move |event: ev::KeyboardEvent| act_on_key(&event, course, player)
            class="bg-sidebar text-foreground @container flex h-dvh min-h-[40rem] w-full flex-col overflow-hidden outline-none"
        >
            <Headline course=course />
            <div class="flex min-h-0 flex-1 flex-col gap-4 overflow-y-auto px-3 pb-4 @4xl:flex-row @4xl:overflow-hidden @4xl:px-5">
                <main class="flex min-w-0 flex-col gap-4 @4xl:min-h-0 @4xl:flex-1 @4xl:overflow-y-auto">
                    <div data-course-video="true" class="w-full shrink-0 @4xl:mx-auto @4xl:max-w-[calc(56dvh*16/9)]">
                        <Theatre course=course player=player />
                    </div>
                    <div class="px-1">
                        <p class="text-muted-foreground text-xs tabular-nums">
                            "Lesson " {number} " of " {LESSONS.len()}
                        </p>
                        <h2 class="text-lg font-semibold">{move || lesson.get().title}</h2>
                        <p class="text-muted-foreground max-w-prose text-[13px]">
                            {move || lesson.get().about}
                        </p>
                    </div>
                    <Quiz course=course player=player />
                </main>
                <aside
                    aria-label="Course"
                    class="bg-card hairline-ring ring-border flex shrink-0 flex-col gap-3 rounded-xl p-2 shadow-[0_1px_2px_rgb(0_0_0/0.04)] @4xl:w-80"
                >
                    <Segments
                        label="Side panel"
                        value=side
                        segments=side_segments()
                        on_value_change=move |side: String| {
                            course.update(|course| course.side = side);
                        }
                        class="w-full"
                    />
                    <div class="min-h-0 flex-1 @4xl:overflow-y-auto">
                        <Show when=move || is_notes.get() fallback=lessons>
                            <Notes course=course player=player />
                        </Show>
                    </div>
                </aside>
            </div>
            <LiveRegion message=message />
        </div>
    }
}
