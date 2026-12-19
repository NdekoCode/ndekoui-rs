use leptos::prelude::*;

use crate::components::ui::radio_group::{RadioGroup, RadioGroupItem};

use super::data::RoleOption;

const ROLE: &str = "has-data-checked:bg-primary/[0.06] flex cursor-pointer items-start gap-3 px-4 py-3 transition-colors duration-150 first:rounded-t-xl last:rounded-b-xl";

fn holders_line_of(holders: u32) -> String {
    if holders == 1 {
        return "1 person has this role today".to_string();
    }
    format!("{holders} people have this role today")
}

fn role_of(option: &'static RoleOption) -> impl IntoView + use<> {
    let holders_line = holders_line_of(option.holders);
    view! {
        <label class=ROLE>
            <RadioGroupItem value=option.value class="mt-0.5" />
            <span class="flex min-w-0 flex-col gap-0.5">
                <span class="text-[13px] font-medium">{option.label}</span>
                <span class="text-muted-foreground text-xs">{option.line}</span>
                <span class="text-muted-foreground text-xs tabular-nums">{holders_line}</span>
            </span>
        </label>
    }
}

/// A choice that changes what new people can do: each option says what it allows and who holds
/// it now.
#[component]
pub fn RoleChoice(
    labelled_by: String,
    options: &'static [RoleOption],
    #[prop(into)] value: Signal<&'static str>,
    #[prop(into)] on_value_change: Callback<&'static str>,
) -> impl IntoView {
    let picked = Signal::derive(move || value.get().to_string());
    let change_value = move |next: String| {
        let found = options.iter().find(|candidate| candidate.value == next);
        if let Some(option) = found {
            on_value_change.run(option.value);
        }
    };
    // Built inside the group, so each radio reads its context.
    let roles = move || {
        let roles = options.iter().map(role_of);
        roles.collect_view()
    };
    view! {
        <RadioGroup
            value=picked
            on_value_change=change_value
            class="hairline-divide-y divide-border gap-0"
            attr:aria-labelledby=labelled_by
        >
            {roles}
        </RadioGroup>
    }
}
