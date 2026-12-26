use super::parts::control_row::{CARD, ControlRow, mark_style_of};
use super::parts::scene::{Scene, SceneKind};
use crate::components::lib::media_clock::{format_clock, spoken_clock_of};
use crate::components::ui::audio_player::{
    MediaOptions, MediaSeekBar, SpeedButton, use_media_player,
};
use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::Button;
use crate::components::ui::textarea::Textarea;
use crate::components::ui::video_player::{VideoControls, VideoPlayer, VideoStage};
use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;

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
pub fn VideoPlayer10() -> impl IntoView {
    let player = use_media_player(MediaOptions::simulated(DURATION));
    let comments = RwSignal::new(first_comments());
    let draft = RwSignal::new(String::new());
    let is_blank = Signal::derive(move || draft.with(|draft| draft.trim().is_empty()));
    let write = move |text: String| {
        player.pause();
        draft.set(text);
    };
    let submit = move |event: ev::SubmitEvent| {
        event.prevent_default();
        let text = draft.with_untracked(|draft| draft.trim().to_string());
        if text.is_empty() {
            return;
        }
        let at = player.position.get_untracked();
        comments.update(|comments| *comments = with_comment(comments, at, &text));
        draft.set(String::new());
    };
    let pin = move |comment: Comment| {
        let label = pin_label_of(&comment);
        view! {
            <button
                type="button"
                class=PIN
                style=mark_style_of(comment.at, DURATION)
                aria-label=label
                on:click=move |_| player.seek(comment.at)
            >
                <Avatar seed=comment.author class="size-6" />
            </button>
        }
    };
    let row = move |comment: Comment| {
        let at = comment.at;
        let author = comment.author;
        let text = comment.text.clone();
        let is_active = Memo::new(move |_| is_active_at(&comment, player.position()));
        view! {
            <li>
                <button
                    type="button"
                    class=move || cn(&[ROW, row_class_of(is_active.get())])
                    on:click=move |_| player.seek(at)
                >
                    <Avatar seed=author class="size-6" />
                    <span class="min-w-0 flex-1">
                        <span class="flex items-baseline justify-between gap-2">
                            <span class="truncate text-xs font-medium">{author}</span>
                            <span class="text-primary-ink text-xs tabular-nums">
                                {format_clock(at)}
                            </span>
                        </span>
                        <span class="block text-[13px] wrap-anywhere">{text}</span>
                    </span>
                </button>
            </li>
        }
    };
    let count = move || comments.with(Vec::len);
    view! {
        <div class=cn(&[CARD, ROOT])>
            <div class=GRID>
                <div class="min-w-0">
                    <VideoPlayer player=player label="Harbour film, draft 3" class="rounded-lg">
                        <VideoStage player=player>
                            <Scene kind=SceneKind::Coast time=player.position />
                        </VideoStage>
                        <VideoControls player=player>
                            <div class=RAIL>
                                <For
                                    each=move || comments.get()
                                    key=|comment| comment.id
                                    children=pin
                                />
                            </div>
                            <MediaSeekBar player=player label="Seek in the draft" />
                            <ControlRow player=player>
                                <SpeedButton player=player />
                            </ControlRow>
                        </VideoControls>
                    </VideoPlayer>
                </div>
                <div class="flex min-w-0 flex-col gap-3">
                    <div class="flex items-baseline justify-between px-2">
                        <h3 class="text-sm font-medium">"Harbour film, draft 3"</h3>
                        <span class="text-muted-foreground text-xs tabular-nums">
                            {count} " comments"
                        </span>
                    </div>
                    <ol class="flex max-h-72 flex-col gap-0.5 overflow-y-auto">
                        <For
                            each=move || comments.get()
                            key=|comment| comment.id
                            children=row
                        />
                    </ol>
                    <form class="mt-auto flex flex-col items-end gap-2" on:submit=submit>
                        <Textarea
                            value=draft
                            on_value_change=write
                            class="w-full"
                            attr:aria-label="Your comment"
                            attr:placeholder="Say what you see at this moment"
                        />
                        <Button r#type="submit" disabled=is_blank>
                            {move || submit_words_of(player.position())}
                        </Button>
                    </form>
                </div>
            </div>
        </div>
    }
}
