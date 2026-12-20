use dioxus::prelude::*;
use ndekoui_dioxus::icons::{ArrowRightIcon, CircleXIcon, GitBranchIcon};
use ndekoui_dioxus::motion::{PresenceRow, use_row_presence, use_swap};
use ndekoui_dioxus::use_id;

use crate::components::lib::brand_logos::BrandSlug;
use crate::components::lib::demonstration::pressed_solid_of;
use crate::components::lib::motion_presets::fade_presence;
use crate::components::lib::words::count_of;
use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::brand_tile::{BrandTile, BrandTileSize};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::drawn_check::{DrawnCheck, DrawnCheckEntrance, DrawnCheckTone};
use crate::components::ui::kbd::Kbd;
use crate::components::ui::spinner::Spinner;

use super::data::{
    DECLINED_LINE, FILES, HUNKS, Hunk, OPENED_LINE, PULL_REQUEST_TITLE, REPOSITORY, RepoFile,
};
use super::diff_view::{ChangeCounts, ModifiedTile};
use super::session::{Decision, Stage};

const SECTION: &str = "bg-card hairline-ring ring-border dark:bg-foreground/[0.04] overflow-hidden rounded-xl shadow-[0_1px_2px_rgb(0_0_0/0.04)] transition-opacity duration-300 outline-none starting:opacity-0";

const BODY: &str = "focus-visible:ring-ring/25 flex flex-col gap-3 rounded-xl p-3 outline-none focus-visible:ring-[3px] focus-visible:ring-inset";

const RESULT_LINE: &str = "min-w-0 transition-opacity duration-300 starting:opacity-0";

const REQUEST_FACE: &str = "request";

const RESULT_FACE: &str = "result";

fn hunks_of_file(file: &RepoFile) -> Vec<Hunk> {
    let all = HUNKS.iter().copied();
    let own = all.filter(|hunk| hunk.file_id == file.id);
    own.collect()
}

fn is_changed(file: &RepoFile) -> bool {
    HUNKS.iter().any(|hunk| hunk.file_id == file.id)
}

fn changed_files() -> Vec<&'static RepoFile> {
    let changed = FILES.iter().filter(|file| is_changed(file));
    changed.collect()
}

fn view_key_of(is_asking: bool) -> &'static str {
    if is_asking {
        return REQUEST_FACE;
    }
    RESULT_FACE
}

fn stage_key_of(stage: Stage) -> &'static str {
    match stage {
        Stage::Idle => "idle",
        Stage::Working => "working",
        Stage::Answering => "answering",
        Stage::Asking => "asking",
        Stage::Opening => "opening",
        Stage::Opened => "opened",
        Stage::Declined => "declined",
    }
}

/// The pull request the agent asks to open, with Allow and Deny. Enter on
/// the card allows, Escape anywhere in it denies.
#[component]
fn RequestBody(pressed: Option<&'static str>, on_decide: EventHandler<Decision>) -> Element {
    let title_id = use_id();
    let keys_id = use_id();
    // Focus events do not bubble: this is true only while the card itself
    // holds the focus, as `event.target === event.currentTarget` in React.
    let mut is_card_focused = use_signal(|| false);
    let is_allow_pressed = pressed == Some("allow");
    let allow_class = pressed_solid_of(is_allow_pressed);
    let decide_from_keys = move |event: KeyboardEvent| {
        let key = event.key();
        if key == Key::Escape {
            event.prevent_default();
            on_decide.call(Decision::Denied);
            return;
        }
        let is_on_card = is_card_focused();
        let is_enter = key == Key::Enter;
        if is_enter && is_on_card {
            event.prevent_default();
            on_decide.call(Decision::Approved);
        }
    };
    let changed = changed_files();
    let changed_count = count_of(changed.len(), "file", None);

    rsx! {
        div {
            role: "group",
            tabindex: "0",
            "aria-labelledby": title_id.clone(),
            "aria-describedby": keys_id.clone(),
            onkeydown: decide_from_keys,
            onfocus: move |_| is_card_focused.set(true),
            onblur: move |_| is_card_focused.set(false),
            class: BODY,
            div { class: "flex items-center gap-2.5",
                BrandTile {
                    brand: BrandSlug::GitHub,
                    size: BrandTileSize::Lg,
                    title: "GitHub",
                }
                div { class: "flex min-w-0 flex-1 flex-col leading-tight",
                    h2 { id: title_id, class: "text-sm font-medium", "Open a pull request" }
                    span { class: "text-muted-foreground truncate text-xs", "{PULL_REQUEST_TITLE}" }
                }
                Badge {
                    variant: BadgeVariant::Warning,
                    class: "hidden @md:inline-flex",
                    "Waiting on you"
                }
            }
            p { class: "flex min-w-0 flex-wrap items-center gap-x-1.5 gap-y-1 font-mono text-xs",
                GitBranchIcon { class: "text-muted-foreground size-3.5 shrink-0" }
                span { class: "min-w-0 truncate", "{REPOSITORY.branch}" }
                ArrowRightIcon { class: "text-muted-foreground size-3 shrink-0" }
                span { class: "sr-only", "into" }
                span { "{REPOSITORY.base}" }
            }
            div { class: "bg-foreground/[0.04] flex flex-col gap-2 rounded-lg p-2.5",
                span { class: "text-muted-foreground text-xs", "{changed_count} changed" }
                ul {
                    "aria-label": "Files changed",
                    class: "flex flex-col gap-1.5",
                    for file in changed {
                        li {
                            key: "{file.path}",
                            class: "flex items-center gap-2",
                            ModifiedTile {}
                            span { class: "min-w-0 flex-1 truncate font-mono text-xs",
                                "{file.path}"
                            }
                            ChangeCounts { hunks: hunks_of_file(file) }
                        }
                    }
                }
            }
            div { class: "flex flex-wrap items-center gap-2",
                Button {
                    r#type: "button",
                    size: ButtonSize::Sm,
                    onclick: move |_| on_decide.call(Decision::Approved),
                    class: allow_class,
                    "Allow"
                    Kbd { class: "ms-0.5", "Enter" }
                }
                Button {
                    r#type: "button",
                    size: ButtonSize::Sm,
                    variant: ButtonVariant::Outline,
                    onclick: move |_| on_decide.call(Decision::Denied),
                    "Deny"
                    Kbd { class: "ms-0.5", "Esc" }
                }
                span { id: keys_id, class: "sr-only", "Enter allows, Escape denies" }
            }
        }
    }
}

#[component]
fn ResultGlyph(stage: Stage) -> Element {
    if stage == Stage::Opening {
        return rsx! {
            Spinner { aria_hidden: "true" }
        };
    }
    if stage == Stage::Declined {
        return rsx! {
            CircleXIcon { class: "text-muted-foreground size-4 shrink-0" }
        };
    }
    rsx! {
        DrawnCheck { tone: DrawnCheckTone::Success, entrance: DrawnCheckEntrance::Draw }
    }
}

fn result_line_of(stage: Stage) -> &'static str {
    if stage == Stage::Opening {
        return "Opening the pull request";
    }
    if stage == Stage::Declined {
        return DECLINED_LINE;
    }
    OPENED_LINE
}

/// What became of the request. Keyed by stage in React: the line comes
/// back and fades in.
#[component]
fn ResultLine(stage: Stage) -> Element {
    let key = stage_key_of(stage);
    let line = result_line_of(stage);

    rsx! {
        div { class: "flex min-h-11 items-start gap-2.5 p-3 text-[13px] leading-5",
            Swap { swap_key: key, class: "mt-px",
                ResultGlyph { stage }
            }
            for shown_key in [key] {
                p { key: "{shown_key}", class: RESULT_LINE, "{line}" }
            }
        }
    }
}

/// One face of the request, fading in or out as the other takes its place.
#[component]
fn FaceRow(content: Element, presence: PresenceRow) -> Element {
    let presence = use_row_presence(presence, fade_presence());

    rsx! {
        div {
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            {content}
        }
    }
}

fn face_content_of(
    face: &'static str,
    stage: Stage,
    pressed: Option<&'static str>,
    on_decide: EventHandler<Decision>,
) -> Element {
    if face == REQUEST_FACE {
        return rsx! {
            RequestBody { pressed, on_decide }
        };
    }
    rsx! {
        ResultLine { stage }
    }
}

/// The request resizes into one line that keeps a trace of what the person
/// decided.
#[component]
pub fn PullRequest(
    stage: Stage,
    pressed: Option<&'static str>,
    on_decide: EventHandler<Decision>,
) -> Element {
    let is_asking = stage == Stage::Asking;
    let face = view_key_of(is_asking);
    let faces = use_swap(&face, |face: &&'static str| *face);
    let rows = faces.rows();

    rsx! {
        section {
            "data-request": "true",
            tabindex: "-1",
            "aria-label": "Request to open a pull request",
            class: SECTION,
            AnimatedSize {
                for row in rows {
                    FaceRow {
                        key: "{row.key}",
                        content: face_content_of(row.item, stage, pressed, on_decide),
                        presence: row.presence,
                    }
                }
            }
        }
    }
}
