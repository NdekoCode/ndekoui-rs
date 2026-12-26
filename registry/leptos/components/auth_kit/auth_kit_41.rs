use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{ChevronDownIcon, SearchIcon};
use ndekoui_leptos::position::Align;

use crate::components::auth_kit::parts::account_kit::AccountPanel;
use crate::components::lib::words::count_of;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::chat_motion::Fold;
use crate::components::ui::input::Input;
use crate::components::ui::segments::{Segment, Segments};
use crate::components::ui::select::{
    ItemLabel, Select, SelectContent, SelectItem, SelectTrigger, SelectValue,
};

const ALL: &str = "all";

const ACTORS: [&str; 3] = ["Ines Valcourt", "Oskar Lindqvist-Moreau", "Priya Sandhill"];

const DAYS: [&str; 2] = ["Today", "Yesterday"];

const EVENT: &str = "hover:bg-foreground/[0.03] focus-visible:ring-ring/25 flex w-full cursor-pointer items-center gap-3 px-4 py-2.5 text-start transition-colors duration-150 outline-none focus-visible:ring-[3px] focus-visible:ring-inset sm:px-5";

const CHEVRON: &str = "text-muted-foreground size-4 shrink-0 transition-transform duration-200 ease-(--ease-out-strong) motion-reduce:transition-none";

#[derive(PartialEq)]
struct LogEvent {
    id: &'static str,
    day: &'static str,
    time: &'static str,
    kind: &'static str,
    actor: &'static str,
    text: &'static str,
    before: &'static str,
    after: &'static str,
    place: &'static str,
}

const EVENTS: [LogEvent; 7] = [
    LogEvent {
        id: "ev-7",
        day: "Today",
        time: "14:32",
        kind: "people",
        actor: "Ines Valcourt",
        text: "changed the role of Tomas Reyle",
        before: "Member",
        after: "Viewer",
        place: "Porto, 203.0.113.24",
    },
    LogEvent {
        id: "ev-6",
        day: "Today",
        time: "11:08",
        kind: "security",
        actor: "Oskar Lindqvist-Moreau",
        text: "created the API key Website build",
        before: "No key",
        after: "Read access",
        place: "Ghent, 198.51.100.7",
    },
    LogEvent {
        id: "ev-5",
        day: "Today",
        time: "09:15",
        kind: "people",
        actor: "Priya Sandhill",
        text: "accepted the invitation",
        before: "Pending",
        after: "Member",
        place: "Lisbon, 192.0.2.61",
    },
    LogEvent {
        id: "ev-4",
        day: "Yesterday",
        time: "18:47",
        kind: "security",
        actor: "Ines Valcourt",
        text: "made two-factor required",
        before: "Optional",
        after: "Required in 14 days",
        place: "Porto, 203.0.113.24",
    },
    LogEvent {
        id: "ev-3",
        day: "Yesterday",
        time: "16:20",
        kind: "billing",
        actor: "Ines Valcourt",
        text: "changed the billing email",
        before: "ines@fernhollow.example",
        after: "accounts@fernhollow.example",
        place: "Porto, 203.0.113.24",
    },
    LogEvent {
        id: "ev-2",
        day: "Yesterday",
        time: "10:02",
        kind: "people",
        actor: "Oskar Lindqvist-Moreau",
        text: "removed Lena Marsh",
        before: "Viewer",
        after: "No access",
        place: "Ghent, 198.51.100.7",
    },
    LogEvent {
        id: "ev-1",
        day: "Yesterday",
        time: "09:41",
        kind: "security",
        actor: "Priya Sandhill",
        text: "added a passkey",
        before: "Password only",
        after: "Password or passkey",
        place: "Lisbon, 192.0.2.61",
    },
];

fn kind_segments() -> Vec<Segment> {
    vec![
        Segment::new(ALL, "All"),
        Segment::new("people", "People"),
        Segment::new("security", "Security"),
        Segment::new("billing", "Billing"),
    ]
}

fn actor_items() -> Vec<ItemLabel> {
    let mut items = vec![ItemLabel::new(ALL, "Everyone")];
    for actor in ACTORS {
        items.push(ItemLabel::new(actor, actor));
    }
    items
}

fn is_picked(filter: &str, value: &str) -> bool {
    let is_open = filter == ALL;
    let is_same = filter == value;
    is_open || is_same
}

fn is_found(event: &LogEvent, search: &str) -> bool {
    let query = search.trim().to_lowercase();
    let sentence = format!("{} {}", event.actor, event.text);
    sentence.to_lowercase().contains(&query)
}

fn is_shown(event: &LogEvent, search: &str, kind: &str, actor: &str) -> bool {
    let has_kind = is_picked(kind, event.kind);
    let has_actor = is_picked(actor, event.actor);
    let has_text = is_found(event, search);
    has_kind && has_actor && has_text
}

fn shown_of(search: &str, kind: &str, actor: &str) -> Vec<&'static LogEvent> {
    let mut shown: Vec<&'static LogEvent> = EVENTS.iter().collect();
    shown.retain(|event| is_shown(event, search, kind, actor));
    shown
}

fn events_on(shown: &[&'static LogEvent], day: &str) -> Vec<&'static LogEvent> {
    let mut events = shown.to_vec();
    events.retain(|event| event.day == day);
    events
}

fn chevron_of(is_open: bool) -> &'static str {
    if is_open {
        return "rotate-180";
    }
    "rotate-0"
}

fn toggled(open: Option<&'static str>, id: &'static str) -> Option<&'static str> {
    if open == Some(id) {
        return None;
    }
    Some(id)
}

fn details_id_of(event: &LogEvent) -> String {
    format!("auth-kit-41-{}", event.id)
}

#[component]
fn EventRow(event: &'static LogEvent, open: RwSignal<Option<&'static str>>) -> impl IntoView {
    let details_id = details_id_of(event);
    let is_open = Signal::derive(move || open.get() == Some(event.id));
    let chevron = Signal::derive(move || cn(&[CHEVRON, chevron_of(is_open.get())]));
    let toggle = move |_: ev::MouseEvent| {
        let next = toggled(open.get_untracked(), event.id);
        open.set(next);
    };
    view! {
        <li>
            <button
                type="button"
                aria-expanded=move || is_open.get().to_string()
                aria-controls=details_id.clone()
                on:click=toggle
                class=EVENT
            >
                <Avatar seed=event.actor class="size-7 shrink-0" />
                <span class="min-w-0 flex-1 text-pretty">
                    <span class="font-medium">{event.actor}</span>
                    " "
                    {event.text}
                </span>
                <time class="text-muted-foreground shrink-0 text-xs tabular-nums">
                    {event.time}
                </time>
                <ChevronDownIcon class=chevron />
            </button>
            <Fold open=is_open id=details_id>
                <dl class="bg-foreground/[0.03] mx-4 mb-3 grid grid-cols-[4rem_minmax(0,1fr)] gap-x-3 gap-y-2 rounded-lg p-3 text-xs sm:mx-5">
                    <dt class="text-muted-foreground">"Before"</dt>
                    <dd class="break-words">{event.before}</dd>
                    <dt class="text-muted-foreground">"After"</dt>
                    <dd class="break-words font-medium">{event.after}</dd>
                    <dt class="text-muted-foreground">"From"</dt>
                    <dd class="tabular-nums">{event.place}</dd>
                </dl>
            </Fold>
        </li>
    }
}

#[component]
pub fn AuthKit41() -> impl IntoView {
    let search = RwSignal::new(String::new());
    let kind = RwSignal::new(ALL.to_string());
    let actor = RwSignal::new(ALL.to_string());
    let open = RwSignal::new(Some("ev-7"));
    let shown = Memo::new(move |_| {
        let query = search.get();
        let picked_kind = kind.get();
        let picked_actor = actor.get();
        shown_of(&query, &picked_kind, &picked_actor)
    });
    let shown_count = move || shown.with(Vec::len);
    let picked_actor = Signal::derive(move || Some(Some(actor.get())));
    let clear = move |_: ev::MouseEvent| {
        search.set(String::new());
        kind.set(ALL.to_string());
        actor.set(ALL.to_string());
    };
    let change_search = move |value: String| search.set(value);
    let change_kind = move |value: String| kind.set(value);
    let change_actor = move |value: Option<String>| {
        let next = value.unwrap_or_else(|| ALL.to_string());
        actor.set(next);
    };
    let actors = move || {
        let actors = ACTORS
            .iter()
            .map(|name| view! { <SelectItem value=*name>{*name}</SelectItem> });
        actors.collect_view()
    };
    let days = DAYS.into_iter().map(move |day| {
        let events = move || shown.with(|shown| events_on(shown, day));
        let has_events = move || !events().is_empty();
        view! {
            <Show when=has_events>
                <div>
                    <h3 class="text-muted-foreground px-4 pt-3 pb-1 text-xs font-medium sm:px-5">
                        {day}
                    </h3>
                    <ul class="flex flex-col">
                        <For each=events key=|event| event.id let:event>
                            <EventRow event=event open=open />
                        </For>
                    </ul>
                </div>
            </Show>
        }
    });

    view! {
        <AccountPanel
            class="max-w-2xl"
            title="Audit log"
            line="Everything that changed in Fernhollow, kept for 90 days"
            action=move || {
                view! {
                    <span
                        aria-live="polite"
                        class="text-muted-foreground text-xs tabular-nums"
                    >
                        {move || count_of(shown_count(), "event", None)}
                    </span>
                }
            }
        >
            <div class="flex flex-wrap items-center gap-2 px-4 pb-2 sm:px-5">
                <div class="relative min-w-0 flex-1 basis-44">
                    <SearchIcon class="text-muted-foreground pointer-events-none absolute inset-y-0 start-2.5 my-auto size-4" />
                    <Input
                        attr:r#type="search"
                        attr:aria-label="Search events"
                        attr:placeholder="Search events"
                        value=search
                        on_value_change=change_search
                        class="ps-8"
                    />
                </div>
                <Select items=actor_items() value=picked_actor on_value_change=change_actor>
                    <SelectTrigger attr:aria-label="Person" class="w-40">
                        <SelectValue />
                    </SelectTrigger>
                    <SelectContent align=Align::End>
                        <SelectItem value=ALL>"Everyone"</SelectItem>
                        {actors}
                    </SelectContent>
                </Select>
                <Segments
                    value=kind
                    segments=kind_segments()
                    label="Kind of event"
                    class="w-full sm:w-auto"
                    on_value_change=change_kind
                />
            </div>
            <Show when=move || shown_count() == 0>
                <div
                    role="status"
                    class="bg-foreground/[0.03] mx-4 mt-1 mb-4 flex flex-col items-center gap-3 rounded-lg px-4 py-10 text-center sm:mx-5"
                >
                    <p class="text-muted-foreground text-pretty">
                        "No event matches these filters."
                    </p>
                    <Button variant=ButtonVariant::Outline on_click=clear>
                        "Clear the filters"
                    </Button>
                </div>
            </Show>
            <div class="flex flex-col pb-2">{days.collect_view()}</div>
        </AccountPanel>
    }
}
