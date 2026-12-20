use leptos::html::Div;
use leptos::prelude::*;
use ndekoui_leptos::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_presence_list, use_row_presence,
};
use ndekoui_leptos::{cn, use_prefers_reduced_motion};

use crate::components::core::motion_number::MotionNumber;
use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};
use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::lib::demonstration::hold;
use crate::components::lib::motion_presets::row_presence_of;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::drawn_check::{DrawnCheck, DrawnCheckTone};

use super::data::{COMMITMENTS, Commitment, NEW_COMMITMENT};
use super::use_resting_state::use_resting_state;

#[derive(Clone, Debug, PartialEq)]
struct NotesState {
    has_new: bool,
    done_ids: Vec<&'static str>,
}

const PROMISE_TEXT: &str = "min-w-0 flex-1 truncate text-[13px] transition-colors duration-200";

const DONE_TEXT: &str = "text-muted-foreground line-through";

const CARD: &str = "bg-card hairline-ring ring-border flex w-full max-w-sm flex-col gap-3 rounded-xl p-3 shadow-[0_1px_2px_rgb(0_0_0/0.04),0_12px_32px_-16px_rgb(0_0_0/0.12)]";

const NEW_AFTER_MS: f64 = 1500.0;

const QUOTE_AFTER_MS: f64 = 1700.0;

const CONTRACT_AFTER_MS: f64 = 1500.0;

const HOLD_MS: f64 = 3400.0;

const LOOP_AFTER_MS: f64 = 1200.0;

fn first() -> NotesState {
    NotesState {
        has_new: false,
        done_ids: Vec::new(),
    }
}

fn with_new() -> NotesState {
    NotesState {
        has_new: true,
        ..first()
    }
}

fn resting() -> NotesState {
    NotesState {
        has_new: true,
        done_ids: vec!["quote", "contract"],
    }
}

fn list_of(state: &NotesState) -> Vec<Commitment> {
    let mut list = Vec::new();
    if state.has_new {
        list.push(NEW_COMMITMENT);
    }
    list.extend(COMMITMENTS);
    list
}

fn is_done_in(state: &NotesState, id: &str) -> bool {
    state.done_ids.contains(&id)
}

fn toggled(state: &NotesState, id: &'static str) -> NotesState {
    let mut done_ids = state.done_ids.clone();
    if is_done_in(state, id) {
        done_ids.retain(|done_id| *done_id != id);
        return NotesState {
            done_ids,
            ..state.clone()
        };
    }
    done_ids.push(id);
    NotesState {
        done_ids,
        ..state.clone()
    }
}

fn open_count_of(state: &NotesState) -> usize {
    let list = list_of(state);
    let open = list.iter().filter(|item| !is_done_in(state, item.id));
    open.count()
}

fn text_class_of(is_done: bool) -> String {
    if is_done {
        return cn(&[PROMISE_TEXT, DONE_TEXT]);
    }
    PROMISE_TEXT.to_string()
}

#[component]
fn PromiseRow(item: Commitment, is_done: Signal<bool>, on_toggle: Callback<()>) -> impl IntoView {
    let label = format!("Mark \"{}\" as done", item.text);
    let is_checked = move || is_done.get().to_string();
    let text_class = move || text_class_of(is_done.get());

    view! {
        <div class="flex items-center gap-3 px-2.5 py-2.5">
            <button
                type="button"
                role="checkbox"
                aria-checked=is_checked
                aria-label=label
                on:click=move |_| on_toggle.run(())
                class="focus-visible:ring-ring relative flex size-5 shrink-0 items-center justify-center rounded-full outline-none focus-visible:ring-2 focus-visible:ring-offset-2"
            >
                <span
                    aria-hidden="true"
                    class="hairline-ring ring-foreground/25 absolute size-[18px] rounded-full"
                ></span>
                <Show when=move || is_done.get()>
                    <DrawnCheck tone=DrawnCheckTone::Success class="absolute" />
                </Show>
            </button>
            <span class=text_class>{item.text}</span>
            <Badge variant=BadgeVariant::Secondary class="text-muted-foreground">
                {item.due}
            </Badge>
        </div>
    }
}

/// One promise of the list, entering, at rest or leaving.
#[component]
fn PromiseItem(
    item: Commitment,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
    state: RwSignal<NotesState>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    let id = item.id;
    let is_done = Signal::derive(move || state.with(|state| is_done_in(state, id)));
    let on_toggle =
        Callback::new(move |()| state.update(|current| *current = toggled(current, id)));

    view! {
        <li class="overflow-hidden" style=move || presence.style() node_ref=presence.node()>
            <PromiseRow item=item is_done=is_done on_toggle=on_toggle />
        </li>
    }
}

/// The promises of the week: a new one lands on the list, and the done ones
/// tick off.
#[component]
pub fn NotesDemo() -> impl IntoView {
    let state = RwSignal::new(first());
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = Signal::derive(move || row_presence_of(should_reduce_motion.get()));
    let steps = vec![
        AutoplayStep::new(NEW_AFTER_MS, move || state.set(with_new())),
        AutoplayStep::new(QUOTE_AFTER_MS, move || {
            state.update(|current| *current = toggled(current, "quote"));
        }),
        AutoplayStep::new(CONTRACT_AFTER_MS, move || {
            state.update(|current| *current = toggled(current, "contract"));
        }),
        AutoplayStep::new(HOLD_MS, hold),
    ];
    let options = AutoplayOptions::new()
        .loop_after(LOOP_AFTER_MS)
        .on_reset(move || state.set(first()));
    let autoplay = use_autoplay::<Div>(steps, options);
    let list = Signal::derive(move || state.with(list_of));
    let open_count = Signal::derive(move || {
        let count = state.with(open_count_of);
        count as f64
    });
    let rows = use_presence_list(list, |item: &Commitment| item.id, PresenceMode::Sync);
    use_kept_height(autoplay.node_ref);
    use_resting_state(should_reduce_motion, resting(), state);

    view! {
        <div node_ref=autoplay.node_ref class=CARD>
            <div class="flex items-center justify-between gap-3 px-1 pt-1">
                <p class="text-muted-foreground text-xs font-medium">"Promises this week"</p>
                <p aria-live="polite" class="text-muted-foreground flex items-center gap-1 text-xs">
                    <MotionNumber value=open_count class="text-foreground font-medium" />
                    "open"
                </p>
            </div>
            <ul class="bg-foreground/[0.04] flex flex-col rounded-lg">
                <For each=move || rows.rows() key=|row| row.key let:row>
                    <PromiseItem item=row.item presence=row.presence motion=motion state=state />
                </For>
            </ul>
        </div>
    }
}
