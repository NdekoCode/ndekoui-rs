use leptos::prelude::*;

use crate::components::lib::demonstration::pressed_quiet_of;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::{Button, ButtonVariant};

use super::data::PERSON;

fn heading_of(query: &str, topic_label: &str, is_in_other_topics: bool) -> String {
    if is_in_other_topics {
        return format!("Nothing in {topic_label} matches “{query}”");
    }
    format!("Nothing matches “{query}”")
}

/// When no question matches: the person who answers by email, a way back to every topic when the
/// words match elsewhere, and a way to clear the search.
#[component]
pub fn AskPerson(
    #[prop(into)] query: Signal<String>,
    #[prop(into)] topic_label: Signal<&'static str>,
    #[prop(into)] is_in_other_topics: Signal<bool>,
    #[prop(into)] is_clear_pressed: Signal<bool>,
    on_clear: Callback<()>,
    on_all_topics: Callback<()>,
) -> impl IntoView {
    let heading = move || {
        let label = topic_label.get();
        let is_elsewhere = is_in_other_topics.get();
        query.with(|query| heading_of(query, label, is_elsewhere))
    };
    let clear_class = Signal::derive(move || {
        let pressed_look = pressed_quiet_of(is_clear_pressed.get());
        pressed_look.to_string()
    });
    view! {
        <div class="bg-foreground/[0.04] flex flex-col gap-4 rounded-xl p-4 @md:flex-row @md:items-center @md:p-5">
            <Avatar seed=PERSON.name class="size-10" />
            <div class="flex min-w-0 flex-1 flex-col gap-0.5">
                <p class="text-sm font-medium break-words">{heading}</p>
                <p class="text-muted-foreground text-[13px] text-pretty">
                    {PERSON.name} ", " {PERSON.role} ", answers by email within a day."
                </p>
            </div>
            <div class="flex flex-wrap gap-2">
                <Button href=PERSON.href>"Ask " {PERSON.first_name}</Button>
                <Show when=move || is_in_other_topics.get()>
                    <Button variant=ButtonVariant::Outline on_click=move |_| on_all_topics.run(())>
                        "Search all topics"
                    </Button>
                </Show>
                <Button
                    variant=ButtonVariant::Ghost
                    on_click=move |_| on_clear.run(())
                    class=clear_class
                >
                    "Clear search"
                </Button>
            </div>
        </div>
    }
}
