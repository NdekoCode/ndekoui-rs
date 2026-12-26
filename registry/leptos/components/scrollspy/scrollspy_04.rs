use leptos::prelude::*;
use ndekoui_leptos::use_id;

use crate::components::ui::copy_button::CopyButton;
use crate::components::ui::input::Input;
use crate::components::ui::page_moves::{reveal_in, scroll_to_start};

use super::parts::reading::{Reading, TOP_GAP, follow, section_id_of};

struct Topic {
    group: usize,
    name: &'static str,
    text: &'static str,
    example: &'static str,
}

const GROUPS: [&str; 3] = ["Start", "Orders", "Deliveries"];

const TOPICS: [Topic; 9] = [
    Topic {
        group: 0,
        name: "Get a key",
        text: "Each shop has one key. Create it from the settings, store it on your server, and never send it to a browser.",
        example: "Authorization: Bearer shop_key",
    },
    Topic {
        group: 0,
        name: "Limits",
        text: "A key can make sixty calls a minute. Past that, the answer tells you how many seconds to wait.",
        example: "Retry-After: 12",
    },
    Topic {
        group: 0,
        name: "Errors",
        text: "Every error has a short code for your program and a sentence for a person.",
        example: "{ \"code\": \"sold_out\" }",
    },
    Topic {
        group: 1,
        name: "Create an order",
        text: "Send the lines and the day. The order stays a draft until you confirm it.",
        example: "POST /orders",
    },
    Topic {
        group: 1,
        name: "Change an order",
        text: "Lines can change until the order is in the oven. After that the answer is an error with the code too_late.",
        example: "PATCH /orders/1042",
    },
    Topic {
        group: 1,
        name: "Cancel an order",
        text: "Cancelling is free until six the evening before.",
        example: "DELETE /orders/1042",
    },
    Topic {
        group: 2,
        name: "Track the van",
        text: "The position updates every thirty seconds while the van is on the road.",
        example: "GET /deliveries/88/position",
    },
    Topic {
        group: 2,
        name: "Proof of delivery",
        text: "A signature or a photo, kept for ninety days.",
        example: "GET /deliveries/88/proof",
    },
    Topic {
        group: 2,
        name: "Missed deliveries",
        text: "The van comes back once, on the same day. You receive a message with the new hour.",
        example: "delivery.missed",
    },
];

const FRAME: &str = "bg-card hairline-ring ring-border grid h-[32rem] w-full min-w-0 max-w-5xl grid-rows-[auto_1fr] overflow-hidden rounded-xl shadow-[0_1px_2px_rgb(0_0_0/0.04)] md:grid-cols-[14rem_1fr] md:grid-rows-1";

const LINK: &str = "text-muted-foreground hover:text-foreground focus-visible:ring-ring/40 aria-[current=location]:bg-foreground/[0.06] aria-[current=location]:text-foreground flex h-8 w-full cursor-pointer items-center gap-2 rounded-md px-2 text-left text-[13px] outline-none transition-colors duration-150 focus-visible:ring-[3px]";

fn topics_in(group: usize) -> Vec<usize> {
    let indexes = 0..TOPICS.len();
    indexes
        .filter(|index| TOPICS[*index].group == group)
        .collect()
}

fn topics_matching(group: usize, query: &str) -> Vec<usize> {
    let query = query.trim().to_lowercase();
    let mut topics = topics_in(group);
    topics.retain(|index| TOPICS[*index].name.to_lowercase().contains(&query));
    topics
}

fn groups_matching(query: &str) -> Vec<usize> {
    let groups = 0..GROUPS.len();
    groups
        .filter(|group| !topics_matching(*group, query).is_empty())
        .collect()
}

fn current_of(is_current: bool) -> Option<&'static str> {
    is_current.then_some("location")
}

fn topic_number(value: &str) -> usize {
    value.parse().unwrap_or_default()
}

#[component]
pub fn Scrollspy04() -> impl IntoView {
    let reading = RwSignal::new(Reading::default());
    let query = RwSignal::new(String::new());
    let id = use_id();
    let base = RwSignal::new(id);
    let go_to = move |index: usize| {
        let base = base.read_untracked();
        scroll_to_start(&base, &section_id_of(&base, index), TOP_GAP);
    };
    let link_id = move |index: usize| {
        let base = base.read_untracked();
        format!("{}-link-{index}", *base)
    };
    let list_id = move || {
        let base = base.read_untracked();
        format!("{}-links", *base)
    };
    Effect::new(move |_| {
        let index = reading.read().index;
        reveal_in(&list_id(), &link_id(index), 24.0);
    });
    view! {
        <div class=FRAME>
            <div class="hairline-b border-border p-3 md:hidden">
                <label class="flex items-center gap-2 text-xs font-medium">
                    "Section"
                    <select
                        class="bg-background hairline-ring ring-border focus-visible:ring-ring/50 h-9 min-w-0 flex-1 rounded-md px-2 text-base outline-none focus-visible:ring-[3px]"
                        on:change=move |event| go_to(topic_number(&event_target_value(&event)))
                    >
                        <For each=move || 0..TOPICS.len() key=|index| *index let:index>
                            <option
                                value=index.to_string()
                                prop:selected=move || reading.read().index == index
                            >
                                {TOPICS[index].name}
                            </option>
                        </For>
                    </select>
                </label>
            </div>
            <aside class="hairline-r border-border hidden min-h-0 flex-col md:flex">
                <div class="p-3 pb-1">
                    <Input
                        attr:placeholder="Filter"
                        attr:aria-label="Filter the sections"
                        value=Signal::derive(move || query.read().clone())
                        on_value_change=move |next: String| query.set(next)
                    />
                </div>
                <nav
                    id=list_id()
                    aria-label="Sections"
                    class="flex min-h-0 flex-1 flex-col gap-3 overflow-y-auto overscroll-contain p-3"
                >
                    <For each=move || groups_matching(&query.read()) key=|group| *group let:group>
                        <div class="flex flex-col">
                            <p class="px-2 pb-1 text-xs font-medium">{GROUPS[group]}</p>
                            <For
                                each=move || topics_matching(group, &query.read())
                                key=|index| *index
                                let:index
                            >
                                <button
                                    type="button"
                                    id=link_id(index)
                                    aria-current=move || current_of(reading.read().index == index)
                                    class=LINK
                                    on:click=move |_| go_to(index)
                                >
                                    {TOPICS[index].name}
                                </button>
                            </For>
                        </div>
                    </For>
                    <Show when=move || groups_matching(&query.read()).is_empty()>
                        <p role="status" class="text-muted-foreground px-2 text-xs">
                            "No section has that name"
                        </p>
                    </Show>
                </nav>
            </aside>
            <div
                id=base.read_untracked().clone()
                tabindex="0"
                role="region"
                aria-label="Documentation"
                class="focus-visible:inset-ring-ring/40 min-h-0 overflow-y-auto overscroll-contain px-5 py-6 outline-none focus-visible:inset-ring-2 md:px-8"
                on:scroll=move |_| follow(&base.read_untracked(), reading)
            >
                <div class="flex flex-col gap-8 pb-24">
                    <For each=move || 0..TOPICS.len() key=|index| *index let:index>
                        <section
                            id=section_id_of(&base.read_untracked(), index)
                            class="flex flex-col gap-2"
                        >
                            <p data-section="" class="text-muted-foreground text-xs">
                                {GROUPS[TOPICS[index].group]}
                            </p>
                            <h3 class="text-lg font-semibold">{TOPICS[index].name}</h3>
                            <p
                                class="text-muted-foreground max-w-prose text-sm leading-relaxed text-pretty"
                            >
                                {TOPICS[index].text}
                            </p>
                            <div
                                class="bg-foreground/[0.04] flex min-h-10 items-center gap-2 rounded-lg pr-1 pl-3"
                            >
                                <code class="min-w-0 flex-1 truncate font-mono text-xs">
                                    {TOPICS[index].example}
                                </code>
                                <CopyButton text=TOPICS[index].example label="Copy the example" />
                            </div>
                        </section>
                    </For>
                </div>
            </div>
        </div>
    }
}
