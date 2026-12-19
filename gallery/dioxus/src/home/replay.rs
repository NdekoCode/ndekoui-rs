//! A session in Claude Code played like a video, as
//! `app/_home/replay/project-replay.tsx` draws it: the prompt, the ndekoui
//! tools, the install command, and the project changing beside it until the
//! component is on the page.

mod chapter_bar;
mod clock;
mod project_pane;
mod script;
mod session_pane;

use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{PauseIcon, PlayIcon};

use self::chapter_bar::ChapterBar;
use self::clock::{ReplayClock, STAGE_ID, use_replay_clock};
use self::project_pane::ProjectPane;
use self::script::{CHAPTERS, PROJECT_NAME, chapter_index_at};
use self::session_pane::SessionPane;
use crate::components::lib::brand_logos::{BrandLogo, BrandSlug};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

/// From this chapter on, a phone shows the project instead of the
/// conversation.
const PROJECT_CHAPTER_INDEX: usize = 3;

fn toggle_label_of(is_playing: bool) -> &'static str {
    if is_playing {
        return "Pause the replay";
    }
    "Play the replay"
}

fn play_toggle_of(clock: ReplayClock) -> Element {
    let is_playing = (clock.is_playing)();
    rsx! {
        Button {
            variant: ButtonVariant::Ghost,
            size: ButtonSize::IconSm,
            "aria-label": toggle_label_of(is_playing),
            onclick: move |_| clock.toggle_playing(),
            class: "text-muted-foreground",
            if is_playing {
                PauseIcon {}
            } else {
                PlayIcon {}
            }
        }
    }
}

/// A phone has room for one pane at a time.
fn pane_class_of(is_shown_on_phone: bool) -> String {
    let mut visibility = "";
    if !is_shown_on_phone {
        visibility = "max-md:hidden";
    }
    cn(&["min-h-0", visibility])
}

#[component]
pub fn ProjectReplay() -> Element {
    let clock = use_replay_clock();
    let elapsed = clock.elapsed;
    let active_index = use_memo(move || chapter_index_at(elapsed()));
    let is_project_chapter = active_index() >= PROJECT_CHAPTER_INDEX;
    let is_still = (clock.is_still)();
    // A still replay shows where a chapter ends; a playing one starts it from
    // its beginning.
    let seek_to_chapter = move |index: usize| {
        let chapter = &CHAPTERS[index];
        if *clock.is_still.peek() {
            clock.seek(chapter.end_ms - 1.0);
            return;
        }
        clock.seek(chapter.start_ms);
    };
    rsx! {
        div { class: "flex flex-col gap-8",
            div {
                id: STAGE_ID,
                class: "dark bg-card text-foreground hairline-ring ring-border overflow-hidden rounded-2xl shadow-[0_24px_48px_-24px_rgb(0_0_0/0.35)]",
                div { class: "flex h-11 items-center gap-2.5 ps-4 pe-2",
                    BrandLogo { brand: BrandSlug::ClaudeCode, class: "size-4" }
                    p { class: "text-[13px] font-medium", "Claude Code" }
                    p { class: "text-muted-foreground min-w-0 flex-1 truncate font-mono text-xs",
                        "~/{PROJECT_NAME}"
                    }
                    if !is_still {
                        {play_toggle_of(clock)}
                    }
                }
                div { class: "grid h-[26rem] md:h-[30rem] md:grid-cols-[minmax(0,0.85fr)_minmax(0,1.15fr)]",
                    div { class: pane_class_of(!is_project_chapter), SessionPane { elapsed } }
                    div { class: pane_class_of(is_project_chapter), ProjectPane { elapsed } }
                }
            }
            ChapterBar { elapsed, active_index: active_index(), on_seek: seek_to_chapter }
        }
    }
}
