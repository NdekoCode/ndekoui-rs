use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{FolderPlusIcon, PlusIcon, Trash2Icon};

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::segments::{Segment, Segments};

use super::parts::controls::{CARD, RuleRow};
use super::parts::fields::{CUSTOMERS, Field, Rule};
use super::parts::query::{Query, ROOT};

const GROUP: &str = "flex flex-col gap-2";

const NESTED: &str =
    "bg-foreground/[0.025] hairline-ring ring-border min-w-0 flex-1 rounded-lg p-2.5";

const JOINER: &str =
    "text-muted-foreground flex h-12 w-11 shrink-0 max-sm:h-8 items-center text-xs";

fn first_query() -> Query {
    let mut query = Query::new();
    query.add_rule(ROOT, Rule::with(Field::Orders, "is over", "20"));
    let group = query.add_group(ROOT, true);
    query.add_rule(group, Rule::with(Field::Town, "is", "Harbor Row"));
    query.add_rule(group, Rule::with(Field::Plan, "is", "Weekly"));
    query
}

fn join_segments() -> Vec<Segment> {
    vec![
        Segment::new("all", "All of these"),
        Segment::new("any", "Any of these"),
    ]
}

fn join_value_of(takes_any: bool) -> String {
    if takes_any {
        return "any".to_string();
    }
    "all".to_string()
}

fn result_text_of(count: usize) -> String {
    let total = CUSTOMERS.len();
    format!("{count} of {total} customers")
}

#[component]
fn GroupHead(id: usize, query: RwSignal<Query>) -> impl IntoView {
    let set_join = move |next: String| query.write().set_takes_any(id, next == "any");
    view! {
        <div class="flex items-center justify-between gap-2">
            <Segments
                label="How the rules join"
                value=Signal::derive(move || join_value_of(query.read().takes_any(id)))
                segments=join_segments()
                on_value_change=set_join
            />
            <Show when=move || id != ROOT>
                <Button
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::Icon
                    attr:aria-label="Remove this group"
                    on_click=move |_: ev::MouseEvent| query.write().remove(id)
                >
                    <Trash2Icon />
                </Button>
            </Show>
        </div>
    }
}

#[component]
fn GroupFoot(id: usize, query: RwSignal<Query>) -> impl IntoView {
    let add_group = move |_: ev::MouseEvent| {
        let mut query = query.write();
        let group = query.add_group(id, true);
        query.add_rule(group, Rule::new(Field::Town));
    };
    view! {
        <div class="flex flex-wrap items-center gap-1">
            <Button
                variant=ButtonVariant::Ghost
                size=ButtonSize::Sm
                on_click=move |_: ev::MouseEvent| query.write().add_rule(id, Rule::new(Field::Town))
            >
                <PlusIcon />
                "Rule"
            </Button>
            <Show when=move || query.read().can_nest(id)>
                <Button variant=ButtonVariant::Ghost size=ButtonSize::Sm on_click=add_group>
                    <FolderPlusIcon />
                    "Group"
                </Button>
            </Show>
        </div>
    }
}

#[component]
fn InnerGroup(id: usize, query: RwSignal<Query>) -> impl IntoView {
    view! {
        <div class="flex items-start gap-2 max-sm:flex-col max-sm:items-stretch max-sm:gap-0 transition-opacity duration-200 starting:opacity-0">
            <span class=JOINER>{move || query.read().joiner_of(id)}</span>
            <div role="group" aria-label="Group of rules" class=cn(&[GROUP, NESTED])>
                <GroupHead id=id query=query />
                <For each=move || query.read().children_of(id) key=|child| *child let:child>
                    <div>
                        <Show
                            when=move || query.read().is_group(child)
                            fallback=move || {
                                view! {
                                    <RuleRow id=child query=query />
                                }
                            }
                        >
                            <LeafGroup id=child query=query />
                        </Show>
                    </div>
                </For>
                <GroupFoot id=id query=query />
            </div>
        </div>
    }
}

#[component]
fn LeafGroup(id: usize, query: RwSignal<Query>) -> impl IntoView {
    view! {
        <div class="flex items-start gap-2 max-sm:flex-col max-sm:items-stretch max-sm:gap-0 transition-opacity duration-200 starting:opacity-0">
            <span class=JOINER>{move || query.read().joiner_of(id)}</span>
            <div role="group" aria-label="Inner group of rules" class=cn(&[GROUP, NESTED])>
                <GroupHead id=id query=query />
                <For each=move || query.read().children_of(id) key=|child| *child let:child>
                    <RuleRow id=child query=query />
                </For>
                <GroupFoot id=id query=query />
            </div>
        </div>
    }
}

#[component]
pub fn QueryBuilder01() -> impl IntoView {
    let query = RwSignal::new(first_query());
    view! {
        <section aria-label="Find customers" class=cn(&[CARD, "max-w-2xl"])>
            <div class=cn(&[GROUP, "p-4"])>
                <GroupHead id=ROOT query=query />
                <For each=move || query.read().children_of(ROOT) key=|child| *child let:child>
                    <div>
                        <Show
                            when=move || query.read().is_group(child)
                            fallback=move || {
                                view! {
                                    <RuleRow id=child query=query />
                                }
                            }
                        >
                            <InnerGroup id=child query=query />
                        </Show>
                    </div>
                </For>
                <Show when=move || query.read().is_empty()>
                    <p class="text-muted-foreground py-4 text-center text-[13px]">
                        "No rule yet, so every customer matches."
                    </p>
                </Show>
                <GroupFoot id=ROOT query=query />
            </div>
            <footer class="hairline-t border-border flex flex-col gap-2 px-4 py-3">
                <div class="flex items-center justify-between gap-2">
                    <p role="status" class="text-[13px] font-medium tabular-nums">
                        {move || result_text_of(query.read().matching().len())}
                    </p>
                    <div class="flex items-center gap-1">
                        <Button
                            variant=ButtonVariant::Ghost
                            size=ButtonSize::Sm
                            disabled=Signal::derive(move || query.read().is_empty())
                            on_click=move |_: ev::MouseEvent| query.write().clear()
                        >
                            "Clear"
                        </Button>
                        <Button
                            variant=ButtonVariant::Ghost
                            size=ButtonSize::Sm
                            on_click=move |_: ev::MouseEvent| query.set(first_query())
                        >
                            "Start again"
                        </Button>
                    </div>
                </div>
                <p class="text-muted-foreground font-mono text-xs wrap-break-word">
                    {move || query.read().text()}
                </p>
            </footer>
        </section>
    }
}
