use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::{CheckIcon, CircleDashedIcon};

use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::chip::Chip;
use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;
use crate::components::ui::mesh_tile::MeshTile;
use crate::components::ui::tags_input::TagsInput;

const CARD: &str = "bg-background hairline-ring ring-border grid w-full min-w-0 max-w-3xl gap-1 rounded-2xl p-1 md:grid-cols-[1fr_16rem]";

const FORM: &str = "bg-card hairline-ring ring-border flex min-w-0 flex-col gap-4 rounded-xl p-5 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const FEWEST_TOPICS: usize = 2;

const MOST_TOPICS: usize = 5;

const TOPICS: [&str; 8] = [
    "Rivers",
    "Walking",
    "Maps",
    "Birdwatching",
    "Slow travel",
    "Trains",
    "Winter",
    "Camping",
];

const COLOURS: [&str; 5] = [
    "var(--series-1)",
    "var(--series-2)",
    "var(--series-3)",
    "var(--series-4)",
    "var(--series-5)",
];

fn topic_offers() -> Vec<String> {
    TOPICS.map(str::to_string).to_vec()
}

fn colour_of(index: usize) -> &'static str {
    COLOURS[index % COLOURS.len()]
}

fn checks_of(title: &str, topics: &[String], writers: &[String]) -> [(&'static str, bool); 3] {
    [
        ("A title", !title.trim().is_empty()),
        ("At least 2 topics", topics.len() >= FEWEST_TOPICS),
        ("Somebody signed it", !writers.is_empty()),
    ]
}

fn byline_of(writers: &[String]) -> String {
    match writers {
        [] => "Nobody signed it yet".to_string(),
        [writer] => format!("By {writer}"),
        [others @ .., last] => format!("By {} and {last}", others.join(", ")),
    }
}

fn shown_title_of(title: &str) -> String {
    let title = title.trim();
    if title.is_empty() {
        return "Untitled story".to_string();
    }
    title.to_string()
}

fn publish_label_of(is_online: bool) -> &'static str {
    if is_online {
        return "Take it offline";
    }
    "Publish the story"
}

#[component]
pub fn TagsInput04() -> impl IntoView {
    let title = RwSignal::new("Following the Vell on foot".to_string());
    let topics = RwSignal::new(vec!["Rivers".to_string()]);
    let writers = RwSignal::new(vec!["Ilse Marrow".to_string()]);
    let is_online = RwSignal::new(false);
    let checks = Memo::new(move |_| {
        let topics = topics.get();
        let writers = writers.get();
        title.with(|title| checks_of(title, &topics, &writers))
    });
    let is_blocked =
        Signal::derive(move || checks.with(|checks| checks.iter().any(|(_, is_done)| !is_done)));
    let shown_title = move || title.with(|title| shown_title_of(title));
    let byline = move || writers.with(|writers| byline_of(writers));
    let check_list = move || {
        let rows = checks.get().into_iter().map(|(name, is_done)| {
            let mark = match is_done {
                true => view! {
                    <CheckIcon class="text-success-foreground size-3.5" />
                    <span class="sr-only">"Done:"</span>
                }
                .into_any(),
                false => view! {
                    <CircleDashedIcon class="size-3.5" />
                    <span class="sr-only">"To do:"</span>
                }
                .into_any(),
            };
            view! {
                <li class="text-muted-foreground flex items-center gap-1.5 text-xs">
                    {mark} {name}
                </li>
            }
        });
        rows.collect_view()
    };
    let publish = move || {
        view! {
            <Button disabled=is_blocked on_click=move |_: ev::MouseEvent| is_online.set(true)>
                {publish_label_of(false)}
            </Button>
        }
    };
    let topic_row = move |topic: String| {
        let name = topic.clone();
        let colour = MaybeProp::derive(move || {
            let index = topics.with(|topics| topics.iter().position(|topic| *topic == name));
            Some(colour_of(index.unwrap_or_default()).to_string())
        });
        view! {
            <span class="transition-[scale,opacity] duration-150 starting:scale-90 starting:opacity-0">
                <Chip color=colour>{topic}</Chip>
            </span>
        }
    };
    view! {
        <section aria-label="Story details" class=CARD>
            <div class=FORM>
                <Field>
                    <FieldLabel>"Title"</FieldLabel>
                    <Input
                        disabled=is_online
                        value=title
                        on_value_change=move |next: String| title.set(next)
                    />
                </Field>
                <TagsInput
                    label="Topics"
                    placeholder="Add a topic"
                    max=MOST_TOPICS
                    suggestions=topic_offers()
                    disabled=is_online
                    value=topics
                    on_value_change={move |next: Vec<String>| topics.set(next)}
                />
                <TagsInput
                    label="Writers"
                    placeholder="Add a writer, then a comma"
                    disabled=is_online
                    value=writers
                    on_value_change={move |next: Vec<String>| writers.set(next)}
                />
                <ul class="flex flex-wrap gap-x-4 gap-y-1">{check_list}</ul>
                <Show when=move || is_online.get() fallback=publish>
                    <Button
                        variant=ButtonVariant::Outline
                        on_click=move |_: ev::MouseEvent| is_online.set(false)
                    >
                        {publish_label_of(true)}
                    </Button>
                </Show>
            </div>
            <article aria-label="Preview" class="flex min-w-0 flex-col gap-2.5 p-4">
                <MeshTile seed="river walk" class="aspect-video h-auto w-full rounded-lg" />
                <h3 class="text-sm font-medium text-balance break-words">{shown_title}</h3>
                <p class="text-muted-foreground text-xs">{byline}</p>
                <div class="flex flex-wrap gap-1">
                    <For
                        each=move || topics.get()
                        key=|topic| topic.clone()
                        children=topic_row
                    />
                </div>
                <p aria-live="polite" class="text-success-foreground text-xs">
                    {move || is_online.get().then_some("Online now")}
                </p>
            </article>
        </section>
    }
}
