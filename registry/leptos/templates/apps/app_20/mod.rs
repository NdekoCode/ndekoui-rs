pub mod check_ins;
pub mod data;
pub mod entry_card;
pub mod glyphs;
pub mod goals;
pub mod model;
pub mod trends;
pub mod view_bar;
pub mod week_strip;

use leptos::ev;
use leptos::prelude::*;

use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::segments::{Segment, Segments};

use self::check_ins::CheckIns;
use self::entry_card::EntryCard;
use self::goals::Goals;
use self::model::{Journal, VIEWS, View};
use self::trends::Trends;
use self::view_bar::ViewBar;
use self::week_strip::WeekStrip;

fn view_segments() -> Vec<Segment> {
    let labels = VIEWS.into_iter().map(View::label);
    labels.map(|label| Segment::new(label, label)).collect()
}

fn view_named(label: &str) -> View {
    let mut views = VIEWS.into_iter();
    let found = views.find(|view| view.label() == label);
    found.unwrap_or(View::Today)
}

fn act_on_key(event: &ev::KeyboardEvent, journal: RwSignal<Journal>) {
    let is_command = event.ctrl_key() || event.meta_key();
    if is_command {
        return;
    }
    journal.update(|journal| journal.press_key(&event.key()));
}

#[component]
pub fn App20() -> impl IntoView {
    let journal = RwSignal::new(Journal::new());
    let shown = Memo::new(move |_| journal.with(|journal| journal.view));
    let shown_label = Signal::derive(move || shown.get().label().to_string());
    let title = move || journal.with(Journal::day_title);
    let message = Memo::new(move |_| journal.with(|journal| journal.spoken.clone()));
    let page = move || match shown.get() {
        View::Today => view! {
            <WeekStrip journal=journal />
            <div class="grid items-start gap-3 @4xl:grid-cols-[minmax(0,3fr)_minmax(0,2fr)]">
                <CheckIns journal=journal />
                <EntryCard journal=journal />
            </div>
        }
        .into_any(),
        View::Trends => view! { <Trends journal=journal /> }.into_any(),
        View::Goals => view! { <Goals journal=journal /> }.into_any(),
    };
    view! {
        <div
            tabindex="-1"
            on:keydown=move |event: ev::KeyboardEvent| act_on_key(&event, journal)
            class="bg-sidebar text-foreground @container flex h-dvh min-h-[40rem] w-full flex-col overflow-hidden outline-none"
        >
            <div class="min-h-0 flex-1 overflow-y-auto">
                <div class="mx-auto flex max-w-5xl flex-col gap-4 px-3 py-4 @3xl:gap-6 @3xl:px-6 @3xl:py-6">
                    <header class="flex items-center justify-between gap-4 px-1">
                        <div class="min-w-0">
                            <h1 class="truncate text-xl font-semibold">{title}</h1>
                            <p class="text-muted-foreground text-xs">
                                "Daily journal, illustrative entries"
                            </p>
                        </div>
                        <Segments
                            label="View"
                            value=shown_label
                            segments=view_segments()
                            on_value_change=move |label: String| {
                                journal.update(|journal| journal.view = view_named(&label));
                            }
                            class="hidden @3xl:inline-flex"
                        />
                    </header>
                    {page}
                </div>
            </div>
            <ViewBar journal=journal />
            <LiveRegion message=message />
        </div>
    }
}
