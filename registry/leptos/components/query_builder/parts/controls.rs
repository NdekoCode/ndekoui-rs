#![allow(dead_code, reason = "an item uses only some of the helpers")]

use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::XIcon;

use crate::components::lib::recipes::ControlSize;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::input::Input;
use crate::components::ui::select::{
    Select, SelectContent, SelectItem, SelectTrigger, SelectValue,
};

use super::fields::{FIELDS, Field, field_named};
use super::query::Query;

pub const CARD: &str = "bg-card hairline-ring ring-border flex w-full flex-col overflow-hidden rounded-xl shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const ROW: &str = "flex items-start gap-2 transition-[opacity,translate] duration-200 ease-(--ease-out-strong) starting:-translate-y-1 starting:opacity-0 motion-reduce:transition-opacity";

const JOINER: &str = "text-muted-foreground flex h-8 w-11 shrink-0 items-center text-xs";

#[component]
pub fn WordSelect(
    label: String,
    #[prop(into)] value: Signal<String>,
    #[prop(into)] options: Signal<Vec<&'static str>>,
    #[prop(into)] on_choose: Callback<String>,
) -> impl IntoView {
    let choose = move |next: Option<String>| {
        if let Some(next) = next {
            on_choose.run(next);
        }
    };
    view! {
        <Select value=Signal::derive(move || Some(value.get())) on_value_change=choose>
            <SelectTrigger
                size=ControlSize::Sm
                class="w-auto max-w-full min-w-0"
                attr:aria-label=label.clone()
            >
                <SelectValue />
            </SelectTrigger>
            <SelectContent>
                <For each=move || options.get() key=|option| *option let:option>
                    <SelectItem value=option>{option}</SelectItem>
                </For>
            </SelectContent>
        </Select>
    }
}

fn field_labels() -> Vec<&'static str> {
    FIELDS.into_iter().map(Field::label).collect()
}

#[component]
pub fn RuleRow(id: usize, query: RwSignal<Query>) -> impl IntoView {
    let set_field = move |next: String| {
        let field = field_named(&next);
        query.write().edit_rule(id, |rule| rule.set_field(field));
    };
    let set_test = move |next: String| {
        query.write().edit_rule(id, |rule| rule.set_test(&next));
    };
    let set_value = move |next: String| {
        query.write().edit_rule(id, |rule| rule.value = next);
    };
    view! {
        <div role="group" aria-label=move || query.read().rule(id).text() class=ROW>
            <span class=JOINER>{move || query.read().joiner_of(id)}</span>
            <div class="flex min-w-0 flex-1 flex-wrap items-center gap-1.5">
                <WordSelect
                    label="Field".to_string()
                    value=Signal::derive(move || query.read().rule(id).field.label().to_string())
                    options=Signal::derive(field_labels)
                    on_choose=set_field
                />
                <WordSelect
                    label="Test".to_string()
                    value=Signal::derive(move || query.read().rule(id).test.to_string())
                    options=Signal::derive(move || query.read().rule(id).field.tests().to_vec())
                    on_choose=set_test
                />
                <Show
                    when=move || query.read().rule(id).field.is_number()
                    fallback=move || {
                        view! {
                            <WordSelect
                                label="Value".to_string()
                                value=Signal::derive(move || query.read().rule(id).value)
                                options=Signal::derive(move || query.read().rule(id).field.options().to_vec())
                                on_choose=set_value
                            />
                        }
                    }
                >
                    <Input
                        size=ControlSize::Sm
                        class="w-24 tabular-nums"
                        attr:inputmode="numeric"
                        attr:aria-label="Value"
                        attr:aria-invalid=move || (!query.read().rule(id).is_ready()).to_string()
                        value=Signal::derive(move || query.read().rule(id).value)
                        on_value_change=set_value
                    />
                </Show>
                <Show when=move || !query.read().rule(id).is_ready()>
                    <p role="alert" class="text-destructive-ink text-xs">"Enter a whole number"</p>
                </Show>
            </div>
            <Button
                variant=ButtonVariant::Ghost
                size=ButtonSize::Icon
                attr:aria-label="Remove this rule"
                on_click=move |_: ev::MouseEvent| query.write().remove(id)
            >
                <XIcon />
            </Button>
        </div>
    }
}
