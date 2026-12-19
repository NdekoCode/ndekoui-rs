pub mod data;
pub mod release_entry;

use dioxus::prelude::*;
use ndekoui_dioxus::motion::{
    CubicBezier, PresenceMode, PresenceMotion, PresenceRow, Target, Transition, use_presence_list,
    use_row_presence,
};
use ndekoui_dioxus::use_prefers_reduced_motion;

use crate::components::core::word_roll::WordRoll;
use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::button::{Button, ButtonVariant};

use self::data::{PAGE_SIZE, RELEASES, Release, SECTION};
use self::release_entry::{ReleaseEntry, release_anchor_of};

/// Focuses the element whose id is sent, once the page has drawn it.
const FOCUS_BY_ID: &str = r#"
const id = await dioxus.recv();
requestAnimationFrame(() => {
  document.getElementById(id)?.focus();
});
"#;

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

fn focus_by_id(id: String) {
    let script = document::eval(FOCUS_BY_ID);
    let _ = script.send(id);
}

/// One release of the list, rising in when "Load more" adds it.
#[component]
fn ReleaseRow(release: Release, presence: PresenceRow, motion: PresenceMotion) -> Element {
    let presence = use_row_presence(presence, motion);
    rsx! {
        li {
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            ReleaseEntry { release }
        }
    }
}

/// A changelog that lists releases newest first and loads more of them a
/// page at a time, focusing the first new one.
#[component]
pub fn Changelog01() -> Element {
    let mut visible_count = use_signal(|| PAGE_SIZE);
    let mut focus_target_id: Signal<Option<String>> = use_signal(|| None);
    let should_reduce_motion = use_prefers_reduced_motion();
    let presence_variants = presence_variants_of(should_reduce_motion());
    let count = visible_count();
    let visible_releases = visible_releases_of(count);
    let has_more = count < RELEASES.len();
    let shown_count_label = shown_count_label_of(count, RELEASES.len());
    let count_value = count as f64;

    // Effects run once the page shows the new releases, as React's does.
    use_effect(move || {
        let target = focus_target_id();
        let Some(id) = target else {
            return;
        };
        focus_by_id(id);
    });

    let load_more = move |_: MouseEvent| {
        let Some(first_new_release) = RELEASES.get(count) else {
            return;
        };
        let next_count = next_count_of(count);
        let anchor = release_anchor_of(first_new_release.version);
        visible_count.set(next_count);
        focus_target_id.set(Some(anchor));
    };
    let list = use_presence_list(
        &visible_releases,
        |release: &Release| release.version,
        PresenceMode::Sync,
    );
    let rows = list.rows();

    rsx! {
        section { class: "px-4 py-16 sm:px-6 sm:py-24 lg:px-8",
            div { class: "mx-auto flex max-w-4xl flex-col gap-12",
                div { class: "flex flex-col gap-2 md:ps-[12rem]",
                    h2 { class: "text-2xl font-semibold text-balance sm:text-3xl",
                        "{SECTION.title}"
                    }
                    p { class: "text-muted-foreground text-base", "{SECTION.description}" }
                }
                AnimatedSize {
                    ol { class: "flex flex-col gap-14",
                        for row in rows {
                            ReleaseRow {
                                key: "{row.key}",
                                release: row.item,
                                presence: row.presence,
                                motion: presence_variants,
                            }
                        }
                    }
                }
                div { class: "flex flex-col items-start gap-3 md:ps-[12rem]",
                    p { class: "text-muted-foreground text-xs tabular-nums",
                        WordRoll { text: shown_count_label, value: count_value }
                    }
                    if has_more {
                        Button {
                            variant: ButtonVariant::Outline,
                            onclick: load_more,
                            "Load more releases"
                        }
                    }
                }
            }
        }
    }
}
