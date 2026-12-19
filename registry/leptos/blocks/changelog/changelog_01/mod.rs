pub mod data;
pub mod release_entry;

use leptos::ev;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::HtmlElement;
use ndekoui_leptos::motion::{
    CubicBezier, PresenceMode, PresenceMotion, PresenceRow, Target, Transition, use_presence_list,
    use_row_presence,
};
use ndekoui_leptos::use_prefers_reduced_motion;

use crate::components::core::word_roll::WordRoll;
use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::button::{Button, ButtonVariant};

use self::data::{PAGE_SIZE, RELEASES, Release, SECTION};
use self::release_entry::{ReleaseEntry, release_anchor_of};

const EASE_OUT_STRONG: CubicBezier = CubicBezier::new(0.23, 1.0, 0.32, 1.0);

const PRESENCE_TRANSITION: Transition = Transition::tween(0.2, EASE_OUT_STRONG);

const HIDDEN: Target = Target {
    opacity: Some(0.0),
    y: Some(8.0),
    ..Target::NONE
};

const SHOWN: Target = Target {
    opacity: Some(1.0),
    y: Some(0.0),
    ..Target::NONE
};

const FADE_HIDDEN: Target = Target {
    opacity: Some(0.0),
    ..Target::NONE
};

const FADE_SHOWN: Target = Target {
    opacity: Some(1.0),
    ..Target::NONE
};

/// A release rises in; it has no exit, as releases are only added.
const PRESENCE_VARIANTS: PresenceMotion = PresenceMotion {
    initial: HIDDEN,
    animate: SHOWN,
    exit: SHOWN,
    transition: PRESENCE_TRANSITION,
    delay: 0.0,
    exit_transition: Transition::Instant,
    exit_delay: 0.0,
};

const FADE_VARIANTS: PresenceMotion = PresenceMotion {
    initial: FADE_HIDDEN,
    animate: FADE_SHOWN,
    exit: FADE_SHOWN,
    transition: PRESENCE_TRANSITION,
    delay: 0.0,
    exit_transition: Transition::Instant,
    exit_delay: 0.0,
};

fn presence_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    PRESENCE_VARIANTS
}

fn shown_count_label_of(shown: usize, total: usize) -> String {
    if total == 1 {
        return "Showing the only release".to_string();
    }
    format!("Showing {shown} of {total} releases")
}

fn next_count_of(count: usize) -> usize {
    let next = count + PAGE_SIZE;
    next.min(RELEASES.len())
}

fn visible_releases_of(count: usize) -> Vec<Release> {
    let shown = &RELEASES[..count];
    shown.to_vec()
}

/// Focuses the element with `id`, once the page has drawn it.
fn focus_by_id(id: &str) {
    let Some(target) = document().get_element_by_id(id) else {
        return;
    };
    let Ok(target) = target.dyn_into::<HtmlElement>() else {
        return;
    };
    let _ = target.focus();
}

/// One release of the list, rising in when "Load more" adds it.
#[component]
fn ReleaseRow(
    release: Release,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    view! {
        <li style=move || presence.style() node_ref=presence.node()>
            <ReleaseEntry release=release />
        </li>
    }
}

/// A changelog that lists releases newest first and loads more of them a
/// page at a time, focusing the first new one.
#[component]
pub fn Changelog01() -> impl IntoView {
    let visible_count = RwSignal::new(PAGE_SIZE);
    let focus_target_id: RwSignal<Option<String>> = RwSignal::new(None);
    let should_reduce_motion = use_prefers_reduced_motion();
    let presence_variants =
        Signal::derive(move || presence_variants_of(should_reduce_motion.get()));
    let visible_releases = Signal::derive(move || visible_releases_of(visible_count.get()));
    let has_more = move || visible_count.get() < RELEASES.len();
    let shown_count_label = Signal::derive(move || {
        let shown = visible_count.get();
        shown_count_label_of(shown, RELEASES.len())
    });
    let count_value = Signal::derive(move || visible_count.get() as f64);

    // Effects run once the page shows the new releases, as React's does.
    Effect::new(move |_| {
        let Some(id) = focus_target_id.get() else {
            return;
        };
        request_animation_frame(move || focus_by_id(&id));
    });

    let load_more = move |_: ev::MouseEvent| {
        let count = visible_count.get_untracked();
        let Some(first_new_release) = RELEASES.get(count) else {
            return;
        };
        let next_count = next_count_of(count);
        let anchor = release_anchor_of(first_new_release.version);
        visible_count.set(next_count);
        focus_target_id.set(Some(anchor));
    };
    let rows = use_presence_list(
        visible_releases,
        |release: &Release| release.version,
        PresenceMode::Sync,
    );
    let load_button = move || {
        has_more().then(|| {
            view! {
                <Button variant=ButtonVariant::Outline on_click=load_more>
                    "Load more releases"
                </Button>
            }
        })
    };

    view! {
        <section class="px-4 py-16 sm:px-6 sm:py-24 lg:px-8">
            <div class="mx-auto flex max-w-4xl flex-col gap-12">
                <div class="flex flex-col gap-2 md:ps-[12rem]">
                    <h2 class="text-2xl font-semibold text-balance sm:text-3xl">{SECTION.title}</h2>
                    <p class="text-muted-foreground text-base">{SECTION.description}</p>
                </div>
                <AnimatedSize>
                    <ol class="flex flex-col gap-14">
                        <For each=move || rows.rows() key=|row| row.key let:row>
                            <ReleaseRow
                                release=row.item
                                presence=row.presence
                                motion=presence_variants
                            />
                        </For>
                    </ol>
                </AnimatedSize>
                <div class="flex flex-col items-start gap-3 md:ps-[12rem]">
                    <p class="text-muted-foreground text-xs tabular-nums">
                        <WordRoll text=shown_count_label value=count_value />
                    </p>
                    {load_button}
                </div>
            </div>
        </section>
    }
}
