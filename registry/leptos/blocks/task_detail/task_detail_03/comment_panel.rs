use leptos::prelude::*;
use ndekoui_leptos::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_presence_list, use_row_presence,
};
use ndekoui_leptos::use_prefers_reduced_motion;

use super::data::TaskComment;
use super::motion_parts::height_presence_of;
use super::work_glyphs::{CommentText, PersonAvatar};
use super::work_model::{actor_name_of, person_of, relative_time_of};

fn comment_key_of(comment: &TaskComment) -> String {
    comment.id.clone()
}

/// A comment: its author's face, name, time and words.
#[component]
fn CommentRow(
    comment: TaskComment,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    let author = person_of(comment.author_id);
    let name = actor_name_of(comment.author_id);
    let time = relative_time_of(comment.at);
    view! {
        <li class="overflow-hidden" style=move || presence.style() node_ref=presence.node()>
            <div class="flex gap-3 py-2">
                <PersonAvatar person=author class="size-7 text-[10px]" />
                <div class="min-w-0 flex-1">
                    <p class="flex min-h-7 items-center gap-1.5 text-[13px]">
                        <span class="truncate font-medium">{name}</span>
                        <span aria-hidden="true" class="text-muted-foreground">
                            "·"
                        </span>
                        <time
                            datetime=comment.at
                            class="text-muted-foreground shrink-0 text-xs tabular-nums"
                        >
                            {time}
                        </time>
                    </p>
                    <CommentText body=comment.body />
                </div>
            </div>
        </li>
    }
}

/// The task's comments, each new one opening in place.
#[component]
pub fn CommentPanel(#[prop(into)] comments: Signal<Vec<TaskComment>>) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = Signal::derive(move || height_presence_of(should_reduce_motion.get()));
    let is_empty = move || comments.with(|all| all.is_empty());
    let rows = use_presence_list(comments, comment_key_of, PresenceMode::Sync);
    view! {
        <div>
            <Show when=is_empty>
                <p class="text-muted-foreground py-4 text-center text-[13px]">
                    "No comments yet. Write the first one below"
                </p>
            </Show>
            <ul>
                <For each=move || rows.rows() key=|row| row.key.clone() let:row>
                    <CommentRow comment=row.item presence=row.presence motion=motion />
                </For>
            </ul>
        </div>
    }
}
