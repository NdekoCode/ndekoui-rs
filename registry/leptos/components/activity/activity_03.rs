use leptos::prelude::*;
use ndekoui_leptos::icons::ChevronRightIcon;
use ndekoui_leptos::motion::use_presence;
use ndekoui_leptos::{cn, use_id, use_prefers_reduced_motion};

use super::parts::activity_model::{
    ActivityEvent, EventBody, TASK_HISTORY, change_of, comment_of, newest_first,
};
use super::parts::event_parts::{ChangeDetail, sentence_of};
use super::parts::glyphs::PersonAvatar;
use super::parts::motion_parts::height_presence_of;
use super::parts::people::{is_current_user, person_of};
use super::parts::time::{exact_time_of, relative_time_of};

const SHOWN_COUNT: usize = 6;

const ROW_BUTTON: &str = "hover:bg-foreground/[0.03] focus-visible:ring-ring/25 flex h-8 w-full cursor-pointer items-center gap-2 rounded-lg px-1.5 text-left outline-none focus-visible:ring-[3px] disabled:cursor-default disabled:hover:bg-transparent";

const CHEVRON: &str = "text-muted-foreground size-3 shrink-0 transition-transform duration-200 ease-(--ease-out-strong)";

fn short_name_of(actor_id: &str) -> &'static str {
    if is_current_user(actor_id) {
        return "You";
    }
    person_of(actor_id).first_name
}

fn recent_events() -> Vec<ActivityEvent> {
    let mut newest = newest_first(&TASK_HISTORY);
    newest.truncate(SHOWN_COUNT);
    newest
}

fn toggled_open(current: Option<&'static str>, event_id: &'static str) -> Option<&'static str> {
    let is_open = current == Some(event_id);
    if is_open {
        return None;
    }
    Some(event_id)
}

fn row_class_of(is_open: bool) -> String {
    if is_open {
        return cn(&["rounded-lg", "bg-foreground/[0.03]"]);
    }
    cn(&["rounded-lg"])
}

fn chevron_class_of(is_open: bool) -> String {
    if is_open {
        return cn(&[CHEVRON, "rotate-90"]);
    }
    cn(&[CHEVRON])
}

#[component]
fn EventDetail(event: ActivityEvent) -> impl IntoView {
    let detail = change_of(&event).map(|change| view! { <ChangeDetail change=change /> });
    let comment =
        comment_of(&event).map(|body| view! { <p class="text-[13px] leading-5">{body}</p> });
    view! {
        <div class="flex flex-col gap-1.5 ps-7 pe-2 pb-2.5">
            {detail}
            {comment}
            <time datetime=event.at class="text-muted-foreground text-xs tabular-nums">
                {exact_time_of(event.at)}
            </time>
        </div>
    }
}

/// One line per event; a click opens its detail under it.
#[component]
fn CompactRow(event: ActivityEvent, open_id: RwSignal<Option<&'static str>>) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = Signal::derive(move || height_presence_of(should_reduce_motion.get()));
    let detail_id = use_id();
    let is_created = matches!(event.body, EventBody::Created);
    let is_expandable = !is_created;
    let is_open = Signal::derive(move || open_id.get() == Some(event.id));
    let detail = use_presence(is_open, motion);
    let row_class = move || row_class_of(is_open.get());
    let expanded = move || is_open.get().to_string();
    let chevron_class = Signal::derive(move || chevron_class_of(is_open.get()));
    let toggle = move |_| open_id.update(|current| *current = toggled_open(*current, event.id));
    let chevron = is_expandable.then(|| view! { <ChevronRightIcon class=chevron_class /> });
    view! {
        <li class=row_class>
            <button
                type="button"
                aria-expanded=expanded
                aria-controls=detail_id.clone()
                disabled=is_created
                on:click=toggle
                class=ROW_BUTTON
            >
                <PersonAvatar person=person_of(event.actor_id) class="size-4 text-[8px]" />
                <span class="text-muted-foreground min-w-0 flex-1 truncate text-xs">
                    <span class="text-foreground font-medium">{short_name_of(event.actor_id)}</span>
                    " "
                    {sentence_of(&event)}
                </span>
                <time
                    datetime=event.at
                    class="text-muted-foreground shrink-0 text-[11px] tabular-nums"
                >
                    {relative_time_of(event.at)}
                </time>
                {chevron}
            </button>
            <div id=detail_id>
                <Show when=move || detail.is_mounted()>
                    <div class="overflow-hidden" style=move || detail.style() node_ref=detail.node()>
                        <EventDetail event=event />
                    </div>
                </Show>
            </div>
        </li>
    }
}

/// The latest events of a task in one compact line each, for a side panel;
/// a line opens to show the change and its exact time.
#[component]
pub fn Activity03() -> impl IntoView {
    let open_id = RwSignal::new(None::<&'static str>);
    let rows = recent_events()
        .into_iter()
        .map(|event| view! { <CompactRow event=event open_id=open_id /> })
        .collect_view();
    view! {
        <section aria-label="Recent activity" class="w-full max-w-72">
            <h3 class="text-muted-foreground px-1.5 text-xs font-medium">"Recent activity"</h3>
            <ul class="mt-1.5 flex flex-col gap-0.5">{rows}</ul>
        </section>
    }
}
