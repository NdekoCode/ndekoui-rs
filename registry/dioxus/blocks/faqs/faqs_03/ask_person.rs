use dioxus::prelude::*;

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
    query: String,
    topic_label: &'static str,
    is_in_other_topics: bool,
    is_clear_pressed: bool,
    on_clear: EventHandler<()>,
    on_all_topics: EventHandler<()>,
) -> Element {
    let heading = heading_of(&query, topic_label, is_in_other_topics);
    let clear_class = pressed_quiet_of(is_clear_pressed);
    rsx! {
        div { class: "bg-foreground/[0.04] flex flex-col gap-4 rounded-xl p-4 @md:flex-row @md:items-center @md:p-5",
            Avatar { seed: PERSON.name, class: "size-10" }
            div { class: "flex min-w-0 flex-1 flex-col gap-0.5",
                p { class: "text-sm font-medium break-words", "{heading}" }
                p { class: "text-muted-foreground text-[13px] text-pretty",
                    "{PERSON.name}, {PERSON.role}, answers by email within a day."
                }
            }
            div { class: "flex flex-wrap gap-2",
                Button { href: PERSON.href, "Ask {PERSON.first_name}" }
                if is_in_other_topics {
                    Button {
                        variant: ButtonVariant::Outline,
                        onclick: move |_| on_all_topics.call(()),
                        "Search all topics"
                    }
                }
                Button {
                    variant: ButtonVariant::Ghost,
                    onclick: move |_| on_clear.call(()),
                    class: clear_class,
                    "Clear search"
                }
            }
        }
    }
}
