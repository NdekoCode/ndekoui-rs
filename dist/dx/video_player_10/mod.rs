use self::parts::control_row::{CARD, ControlRow, mark_style_of};
use self::parts::scene::{Scene, SceneKind};
use crate::components::media_clock::{format_clock, spoken_clock_of};
use crate::components::audio_player::{
    MediaOptions, MediaSeekBar, SpeedButton, use_media_player,
};
use crate::components::avatar::Avatar;
use crate::components::button::Button;
use crate::components::textarea::Textarea;
use crate::components::video_player::{VideoControls, VideoPlayer, VideoStage};
use dioxus::prelude::*;
use ndekoui_dioxus::cn;

const DURATION: f64 = 72_000.0;

const SHOWN_FOR: f64 = 5_000.0;

const ME: &str = "Sam Ferreira";

const ROOT: &str = "@container w-full max-w-4xl p-3";

const GRID: &str = "grid gap-4 @2xl:grid-cols-[minmax(0,1fr)_18rem]";

const RAIL: &str = "relative h-6";

const PIN: &str = "focus-visible:ring-ring/40 absolute top-0 -translate-x-1/2 rounded-full outline-none transition-[scale] duration-150 ease-(--ease-out-strong) hover:scale-110 focus-visible:ring-[3px] motion-reduce:transition-none";

const ROW: &str = "focus-visible:ring-ring/25 hover:bg-foreground/[0.04] flex w-full items-start gap-2.5 rounded-lg p-2 text-start transition-colors duration-150 outline-none focus-visible:ring-[3px]";

const ACTIVE_ROW: &str = "bg-primary/10 hover:bg-primary/10";

#[derive(Clone, Debug, PartialEq)]
struct Comment {
    id: u32,
    author: &'static str,
    at: f64,
    text: String,
}

fn comment_of(id: u32, author: &'static str, at: f64, text: &str) -> Comment {
    Comment {
        id,
        author,
        at,
        text: text.to_string(),
    }
}

fn first_comments() -> Vec<Comment> {
    vec![
        comment_of(
            1,
            "Noor Haddad",
            6_000.0,
            "The boat should enter a second later",
        ),
        comment_of(
            2,
            "Tomas Verrill",
            27_000.0,
            "Lovely light here, keep this one",
        ),
        comment_of(
            3,
            "Noor Haddad",
            51_000.0,
            "Can we hold on the waves until the music ends?",
        ),
    ]
}

fn is_active_at(comment: &Comment, position: f64) -> bool {
    let since = position - comment.at;
    (0.0..SHOWN_FOR).contains(&since)
}

fn row_class_of(is_active: bool) -> &'static str {
    if is_active {
        return ACTIVE_ROW;
    }
    ""
}

fn next_id_of(comments: &[Comment]) -> u32 {
    let highest = comments.iter().map(|comment| comment.id).max();
    highest.unwrap_or_default() + 1
}

fn with_comment(comments: &[Comment], at: f64, text: &str) -> Vec<Comment> {
    let id = next_id_of(comments);
    let mut next = comments.to_vec();
    next.push(comment_of(id, ME, at, text));
    next.sort_by(|first, second| first.at.total_cmp(&second.at));
    next
}

fn pin_label_of(comment: &Comment) -> String {
    let author = comment.author;
    let clock = spoken_clock_of(comment.at);
    format!("Comment from {author} at {clock}")
}

fn submit_words_of(position: f64) -> String {
    let clock = format_clock(position);
    format!("Comment at {clock}")
}

#[component]
pub fn VideoPlayer10() -> Element {
    let player = use_media_player(MediaOptions::simulated(DURATION));
    let mut comments = use_signal(first_comments);
    let mut draft = use_signal(String::new);
    let is_blank = draft.read().trim().is_empty();
    let write = move |text: String| {
        player.pause();
        draft.set(text);
    };
    let submit = move |event: FormEvent| {
        event.prevent_default();
        let text = draft.peek().trim().to_string();
        if text.is_empty() {
            return;
        }
        let at = *player.position.peek();
        let next = with_comment(&comments.peek(), at, &text);
        comments.set(next);
        draft.set(String::new());
    };
    rsx! {
        div { class: cn(&[CARD, ROOT]),
            div { class: GRID,
                div { class: "min-w-0",
                    VideoPlayer { player, label: "Harbour film, draft 3", class: "rounded-lg",
                        VideoStage { player,
                            Scene { kind: SceneKind::Coast, time: player.position() }
                        }
                        VideoControls { player,
                            div { class: RAIL,
                                for comment in comments() {
                                    button {
                                        key: "{comment.id}",
                                        r#type: "button",
                                        class: PIN,
                                        style: mark_style_of(comment.at, DURATION),
                                        "aria-label": pin_label_of(&comment),
                                        onclick: move |_| player.seek(comment.at),
                                        Avatar { seed: comment.author, class: "size-6" }
                                    }
                                }
                            }
                            MediaSeekBar { player, label: "Seek in the draft" }
                            ControlRow { player,
                                SpeedButton { player }
                            }
                        }
                    }
                }
                div { class: "flex min-w-0 flex-col gap-3",
                    div { class: "flex items-baseline justify-between px-2",
                        h3 { class: "text-sm font-medium", "Harbour film, draft 3" }
                        span { class: "text-muted-foreground text-xs tabular-nums",
                            "{comments.read().len()} comments"
                        }
                    }
                    ol { class: "flex max-h-72 flex-col gap-0.5 overflow-y-auto",
                        for comment in comments() {
                            li { key: "{comment.id}",
                                button {
                                    r#type: "button",
                                    class: cn(
                                        &[ROW, row_class_of(is_active_at(&comment, player.position()))],
                                    ),
                                    onclick: move |_| player.seek(comment.at),
                                    Avatar { seed: comment.author, class: "size-6" }
                                    span { class: "min-w-0 flex-1",
                                        span { class: "flex items-baseline justify-between gap-2",
                                            span { class: "truncate text-xs font-medium", "{comment.author}" }
                                            span { class: "text-primary-ink text-xs tabular-nums",
                                                {format_clock(comment.at)}
                                            }
                                        }
                                        span { class: "block text-[13px] wrap-anywhere", "{comment.text}" }
                                    }
                                }
                            }
                        }
                    }
                    form { class: "mt-auto flex flex-col items-end gap-2", onsubmit: submit,
                        Textarea {
                            value: draft(),
                            on_value_change: write,
                            class: "w-full",
                            "aria-label": "Your comment",
                            placeholder: "Say what you see at this moment",
                        }
                        Button { r#type: "submit", disabled: is_blank,
                            {submit_words_of(player.position())}
                        }
                    }
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
