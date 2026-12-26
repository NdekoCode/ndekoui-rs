use leptos::ev;
use leptos::prelude::*;

use ndekoui_leptos::cn;
use ndekoui_leptos::icons::SearchIcon;

use crate::components::lib::words::count_of;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::input::Input;

use super::data::{PASSAGES, Source, found_for, name_of};
use super::panel::{ENTER, HINT, PanelCard, WELL};

const TRIES: [&str; 3] = [
    "How long can I keep a bike?",
    "Are you open on Sunday?",
    "What does a day cost?",
];

fn status_of(count: usize) -> String {
    if count == 0 {
        return "Nothing found. The assistant would say that it does not know.".to_string();
    }
    let passages = count_of(count, "passage", None);
    format!("{passages}, closest first")
}

#[component]
pub fn SearchTest(sources: RwSignal<Vec<Source>>) -> impl IntoView {
    let draft = RwSignal::new(TRIES[0].to_string());
    let question = RwSignal::new(TRIES[0].to_string());
    let found =
        Memo::new(move |_| sources.with(|current| question.with(|text| found_for(text, current))));
    let change_draft = move |next: String| draft.set(next);
    let search = move |event: ev::SubmitEvent| {
        event.prevent_default();
        question.set(draft.get_untracked());
    };
    let samples = TRIES.into_iter().map(move |sample| {
        let choose = move |_: ev::MouseEvent| {
            draft.set(sample.to_string());
            question.set(sample.to_string());
        };
        view! {
            <Button size=ButtonSize::Sm variant=ButtonVariant::Outline on_click=choose>
                {sample}
            </Button>
        }
    });
    let result_view = move |index: usize| {
        let passage = &PASSAGES[index];
        let place = sources.with_untracked(|current| name_of(passage.source, current));
        view! {
            <li class=cn(&[WELL, ENTER, "flex flex-col gap-1 p-3"])>
                <p class="text-[13px] text-pretty">{passage.text}</p>
                <p class=cn(&[HINT, "break-words"])>{format!("{place}, {}", passage.place)}</p>
            </li>
        }
    };

    view! {
        <PanelCard
            title="Try a question"
            hint="Only the sources that are switched on are searched."
            note="Simulated search on shared words."
        >
            <form class="flex gap-1.5" on:submit=search>
                <Input
                    value=draft
                    attr:aria-label="Question"
                    attr:placeholder="Ask as a customer would"
                    on_value_change=change_draft
                />
                <Button
                    r#type="submit"
                    size=ButtonSize::Icon
                    attr:aria-label="Search the sources"
                >
                    <SearchIcon />
                </Button>
            </form>
            <div class="flex flex-wrap gap-1.5">{samples.collect_view()}</div>
            <p role="status" class=HINT>
                {move || status_of(found.with(Vec::len))}
            </p>
            <ol class="flex flex-col gap-1.5">
                <For each=move || found.get() key=|index| *index children=result_view />
            </ol>
        </PanelCard>
    }
}
