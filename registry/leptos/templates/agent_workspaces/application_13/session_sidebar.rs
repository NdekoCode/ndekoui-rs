use leptos::prelude::*;
use ndekoui_leptos::icons::{HistoryIcon, PlusIcon};
use ndekoui_leptos::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_presence_list, use_row_presence,
};
use ndekoui_leptos::use_prefers_reduced_motion;

use crate::components::lib::motion_presets::row_presence_of;
use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::company_mark::CompanyMark;

use super::data::{BRAND_NAME, DAYS, Day, PastSession, day_label_of};

/// The ring is drawn inside the row: the row sits in a box that clips while
/// it arrives.
const ROW: &str = "hover:bg-foreground/5 focus-visible:ring-ring/25 flex h-7 w-full min-w-0 cursor-pointer items-center gap-2 rounded-md px-2 text-start text-[13px] font-medium outline-none transition-colors duration-150 focus-visible:ring-[3px] focus-visible:ring-inset";

fn sessions_of_day(sessions: &[PastSession], day: Day) -> Vec<PastSession> {
    let of_day = sessions.iter().filter(|session| session.day == day);
    of_day.cloned().collect()
}

fn session_id_of(session: &PastSession) -> String {
    session.id.clone()
}

/// One past session, arriving with its height.
#[component]
fn SessionRow(
    session: PastSession,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
    on_ask_again: Callback<String>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    let label = format!("Ask again: {}", session.title);
    let prompt = session.prompt;
    let ask_again = move |_| on_ask_again.run(prompt.clone());
    view! {
        <li
            class="-mx-1 overflow-hidden px-1"
            style=move || presence.style()
            node_ref=presence.node()
        >
            <button type="button" aria-label=label on:click=ask_again class=ROW>
                <HistoryIcon class="text-muted-foreground size-4 shrink-0" />
                <span class="min-w-0 flex-1 truncate">{session.title}</span>
            </button>
        </li>
    }
}

/// The sessions of one day, a new one arriving at the top.
#[component]
fn DaySection(
    day: Day,
    sessions: Signal<Vec<PastSession>>,
    motion: Signal<PresenceMotion>,
    on_ask_again: Callback<String>,
) -> impl IntoView {
    let of_day = Signal::derive(move || sessions.with(|all| sessions_of_day(all, day)));
    let rows = use_presence_list(of_day, session_id_of, PresenceMode::Sync);
    view! {
        <section class="flex flex-col gap-0.5">
            <h2 class="text-muted-foreground flex h-6 items-center px-2 text-xs font-medium">
                {day_label_of(day)}
            </h2>
            <ul class="flex flex-col">
                <For each=move || rows.rows() key=|row| row.key.clone() let:row>
                    <SessionRow
                        session=row.item
                        presence=row.presence
                        motion=motion
                        on_ask_again=on_ask_again
                    />
                </For>
            </ul>
        </section>
    }
}

/// A past session puts its prompt back in the field, ready to be sent again
/// or changed first.
#[component]
pub fn SessionSidebar(
    #[prop(into)] sessions: Signal<Vec<PastSession>>,
    on_new_session: Callback<()>,
    on_ask_again: Callback<String>,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = Signal::derive(move || row_presence_of(should_reduce_motion.get()));
    let days = move || {
        DAYS.map(|day| {
            view! {
                <DaySection day=day sessions=sessions motion=motion on_ask_again=on_ask_again />
            }
        })
        .into_iter()
        .collect_view()
    };
    view! {
        <div class="flex min-h-0 w-full flex-col gap-3">
            <div class="flex flex-col gap-2">
                <div class="flex h-9 items-center gap-2 px-1.5">
                    <CompanyMark seed=BRAND_NAME class="size-6 rounded-md" />
                    <span class="text-[13px] font-semibold">{BRAND_NAME}</span>
                </div>
                <Button
                    r#type="button"
                    variant=ButtonVariant::Outline
                    on_click=move |_| on_new_session.run(())
                    class="w-full justify-start"
                >
                    <PlusIcon />
                    "New session"
                </Button>
            </div>
            <nav
                aria-label="Recent sessions"
                class="-mx-1 flex min-h-0 flex-1 flex-col gap-4 overflow-y-auto px-1"
            >
                {days}
            </nav>
        </div>
    }
}
