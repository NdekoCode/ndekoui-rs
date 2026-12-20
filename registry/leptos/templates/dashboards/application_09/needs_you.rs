use leptos::prelude::*;
use ndekoui_leptos::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_presence_list, use_row_presence,
};
use ndekoui_leptos::{use_id, use_prefers_reduced_motion};

use crate::components::lib::motion_presets::row_presence_of;
use crate::components::ui::chat_motion::Fold;
use crate::components::ui::drawn_check::{DrawnCheck, DrawnCheckEntrance, DrawnCheckTone};
use crate::components::ui::wash::Wash;

use super::data::{RequestId, request_of};
use super::request_row::RequestRow;
use super::session::Decision;

const CARD: &str = "bg-card hairline-ring ring-border dark:bg-foreground/[0.03] relative isolate flex flex-col rounded-xl pt-4 pb-1 shadow-[0_1px_2px_rgb(0_0_0/0.04)] outline-none";

fn key_of_request(request_id: &RequestId) -> RequestId {
    *request_id
}

/// A waiting request's row, sliding open as it comes and closed as it is
/// answered.
#[component]
fn RequestItem(
    request_id: RequestId,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
    pressed: Signal<Option<&'static str>>,
    on_decide: Callback<(RequestId, Decision)>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    let request = request_of(request_id);
    view! {
        <li class="overflow-hidden" style=move || presence.style() node_ref=presence.node()>
            <RequestRow request=request pressed=pressed on_decide=on_decide />
        </li>
    }
}

/// The one live surface of the page: agents that wait on a person, in the
/// hue of waiting.
#[component]
pub fn NeedsYou(
    #[prop(into)] pending: Signal<Vec<RequestId>>,
    #[prop(into)] pressed: Signal<Option<&'static str>>,
    on_decide: Callback<(RequestId, Decision)>,
) -> impl IntoView {
    let title_id = use_id();
    let list_labelled_by = title_id.clone();
    let section_labelled_by = title_id.clone();
    let should_reduce_motion = use_prefers_reduced_motion();
    let row_motion = Signal::derive(move || row_presence_of(should_reduce_motion.get()));
    let has_pending = Signal::derive(move || pending.with(|ids| !ids.is_empty()));
    let is_calm = Signal::derive(move || !has_pending.get());
    let rows = use_presence_list(pending, key_of_request, PresenceMode::Sync);
    view! {
        <section
            data-needs-you="true"
            tabindex="-1"
            aria-labelledby=section_labelled_by
            class=CARD
        >
            <Wash color="var(--warning)" is_shown=has_pending />
            <div class="flex flex-col gap-0.5 px-4 pb-2">
                <h2 id=title_id class="text-sm font-medium">
                    "Needs you"
                </h2>
                <p class="text-muted-foreground text-xs text-pretty">
                    "Agents ask here before they send, pay or delete."
                </p>
            </div>
            <ul aria-labelledby=list_labelled_by class="flex flex-col">
                <For each=move || rows.rows() key=|row| row.key let:row>
                    <RequestItem
                        request_id=row.item
                        presence=row.presence
                        motion=row_motion
                        pressed=pressed
                        on_decide=on_decide
                    />
                </For>
            </ul>
            <Fold open=is_calm>
                <p class="flex items-center gap-2.5 px-4 py-3 text-[13px]">
                    <DrawnCheck
                        tone=DrawnCheckTone::Success
                        entrance=DrawnCheckEntrance::DrawInView
                    />
                    "Nothing waits on you."
                </p>
            </Fold>
        </section>
    }
}
