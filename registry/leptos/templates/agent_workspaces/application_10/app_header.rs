use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::number_format::{Currency, NumberFormatOptions, NumberStyle};

use crate::components::core::motion_number::MotionNumber;
use crate::components::core::word_roll::WordRoll;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::brand_tile::BrandTile;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::company_mark::{CompanyMark, CompanyMarkSize};
use crate::components::ui::replay_button::ReplayButton;

use super::data::{MODEL, WORKSPACE};
use super::session::Stage;

/// Every status word, in the order of the stages.
const STATUS_WORDS: [&str; 8] = [
    "Ready",
    "Researching",
    "Answering",
    "Answered",
    "Waiting on you",
    "Sharing",
    "Done",
    "Done",
];

/// Under a dollar a cost keeps three decimals, as in the rest of the kit.
const COST_FORMAT: NumberFormatOptions = NumberFormatOptions {
    style: NumberStyle::Currency(Currency::Usd),
    minimum_fraction_digits: Some(3),
    maximum_fraction_digits: Some(3),
    ..NumberFormatOptions::new()
};

const DOT: &str = "size-1.5 shrink-0 rounded-full transition-colors duration-200";

fn status_words() -> Vec<String> {
    let words = STATUS_WORDS.map(String::from);
    Vec::from(words)
}

fn status_word_of(stage: Stage) -> &'static str {
    match stage {
        Stage::Idle => "Ready",
        Stage::Researching => "Researching",
        Stage::Answering => "Answering",
        Stage::Answered => "Answered",
        Stage::Asking => "Waiting on you",
        Stage::Sharing => "Sharing",
        Stage::Shared | Stage::Kept => "Done",
    }
}

fn status_dot_of(stage: Stage) -> &'static str {
    match stage {
        Stage::Idle => "bg-muted-foreground/45",
        Stage::Asking => "bg-warning",
        Stage::Shared | Stage::Kept => "bg-success",
        Stage::Researching | Stage::Answering | Stage::Answered | Stage::Sharing => "bg-info",
    }
}

fn pulse_of(stage: Stage) -> &'static str {
    match stage {
        Stage::Researching | Stage::Answering | Stage::Sharing => "animate-pulse",
        _ => "",
    }
}

/// The workspace, the run's status, the model and its cost, and the button
/// that opens the memo when it lives in a sheet.
#[component]
pub fn AppHeader(
    #[prop(into)] stage: Signal<Stage>,
    #[prop(into)] cost_usd: Signal<f64>,
    #[prop(into)] is_memo_being_written: Signal<bool>,
    #[prop(into)] can_replay: Signal<bool>,
    on_replay: Callback<()>,
    on_open_memo: Callback<()>,
) -> impl IntoView {
    let status_word = Signal::derive(move || status_word_of(stage.get()).to_string());
    let dot_class = move || {
        let current = stage.get();
        cn(&[DOT, status_dot_of(current), pulse_of(current)])
    };

    view! {
        <header class="flex shrink-0 flex-wrap items-center gap-x-3 gap-y-2 px-4 py-2.5">
            <div class="flex min-w-40 flex-1 items-center gap-2.5">
                <CompanyMark seed=WORKSPACE.name size=CompanyMarkSize::Lg />
                <div class="flex min-w-0 flex-col leading-tight">
                    <h1 class="truncate text-sm font-medium">
                        {WORKSPACE.name}
                        <span class="text-muted-foreground font-normal">
                            " / " {WORKSPACE.space}
                        </span>
                    </h1>
                    <p class="text-muted-foreground flex items-center gap-1.5 text-xs">
                        <span aria-hidden="true" class=dot_class></span>
                        <WordRoll text=status_word labels=status_words() />
                    </p>
                </div>
            </div>
            <div class="flex flex-wrap items-center gap-2">
                <ReplayButton is_shown=can_replay on_replay=on_replay label="Replay" />
                <span class="flex items-center gap-1.5 text-xs">
                    <BrandTile brand=MODEL.brand />
                    <span class="sr-only @sm:not-sr-only">{MODEL.name}</span>
                </span>
                <span class="flex items-center gap-1.5 text-xs">
                    <span class="sr-only">"Cost of this run"</span>
                    <MotionNumber value=cost_usd format=COST_FORMAT class="font-medium" />
                    <Badge variant=BadgeVariant::Secondary>"Illustrative"</Badge>
                </span>
                <Button
                    r#type="button"
                    variant=ButtonVariant::Outline
                    size=ButtonSize::Sm
                    attr:data-memo-open="true"
                    attr:aria-haspopup="dialog"
                    on_click=move |_: ev::MouseEvent| on_open_memo.run(())
                    class="@3xl:hidden"
                >
                    <Show when=move || is_memo_being_written.get()>
                        <span aria-hidden="true" class="bg-info size-1.5 rounded-full"></span>
                    </Show>
                    "Memo"
                </Button>
            </div>
        </header>
    }
}
