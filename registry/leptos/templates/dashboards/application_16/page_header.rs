use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::MenuIcon;

use crate::components::core::word_roll::WordRoll;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::replay_button::ReplayButton;
use crate::components::ui::segments::{Segment, Segments};

use super::data::{PERIODS, PeriodId, period_from_value};
use super::period_data::data_of;

fn range_labels() -> Vec<String> {
    let periods = PERIODS.iter();
    let labels = periods.map(|period| {
        let data = data_of(period.value);
        data.range_label.clone()
    });
    labels.collect()
}

fn period_segments() -> Vec<Segment> {
    let periods = PERIODS.iter();
    let segments = periods.map(|period| Segment::new(period.value.value(), period.label));
    segments.collect()
}

/// The title of the page, the months it covers, the replay and the period.
#[component]
pub fn PageHeader(
    #[prop(into)] period: Signal<PeriodId>,
    #[prop(into)] can_replay: Signal<bool>,
    on_period_change: Callback<PeriodId>,
    on_replay: Callback<()>,
    on_open_menu: Callback<()>,
) -> impl IntoView {
    let range_label = Signal::derive(move || {
        let data = data_of(period.get());
        data.range_label.clone()
    });
    let value = Signal::derive(move || period.get().value().to_string());
    let segments = Signal::derive(period_segments);
    let change_period = Callback::new(move |next: String| {
        let picked = period_from_value(&next);
        on_period_change.run(picked);
    });
    let open_menu = move |_: ev::MouseEvent| on_open_menu.run(());
    view! {
        <header class="flex shrink-0 flex-wrap items-center gap-x-3 gap-y-2 px-3 py-2">
            <div class="flex min-w-0 flex-1 items-center gap-2">
                <Button
                    r#type="button"
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::IconSm
                    attr:data-menu-open="true"
                    attr:aria-label="Open the sections"
                    attr:aria-haspopup="dialog"
                    on_click=open_menu
                    class="text-muted-foreground @3xl:hidden"
                >
                    <MenuIcon />
                </Button>
                <div class="flex min-w-0 flex-col ps-1 leading-tight">
                    <h1 class="text-sm font-medium">"Marketing"</h1>
                    <p class="text-muted-foreground text-xs">
                        <WordRoll text=range_label labels=range_labels() />
                    </p>
                </div>
                <Badge variant=BadgeVariant::Secondary>"Illustrative data"</Badge>
            </div>
            <div class="flex items-center gap-2">
                <ReplayButton is_shown=can_replay on_replay=on_replay label="Replay" />
                <Segments
                    value=value
                    segments=segments
                    on_value_change=change_period
                    label="Period"
                />
            </div>
        </header>
    }
}
