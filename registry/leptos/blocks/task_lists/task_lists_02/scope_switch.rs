use leptos::prelude::*;

use crate::components::core::motion_number::MotionNumber;
use crate::components::ui::tabs::{Tabs, TabsList, TabsListVariant, TabsTab};

use super::task_model::{SCOPES, Scope, ScopeCounts, ScopeOption, scope_id_of};

fn scope_tab_of(option: ScopeOption, counts: Signal<ScopeCounts>) -> impl IntoView + use<> {
    let count = Signal::derive(move || {
        let current = counts.get();
        let count = current.of(option.id);
        count as f64
    });
    view! {
        <TabsTab value=option.id.value()>
            {option.label}
            <MotionNumber value=count class="text-muted-foreground text-xs" />
        </TabsTab>
    }
}

/// The tabs that show the active, done or all tasks, with their counts.
#[component]
pub fn ScopeSwitch(
    #[prop(into)] scope: Signal<Scope>,
    #[prop(into)] counts: Signal<ScopeCounts>,
    on_change: Callback<Scope>,
) -> impl IntoView {
    let value = Signal::derive(move || scope.get().value().to_string());
    let change = move |value: String| {
        let picked = scope_id_of(&value);
        if let Some(picked) = picked {
            on_change.run(picked);
        }
    };
    let tabs = move || {
        let options = SCOPES.into_iter();
        let tabs = options.map(move |option| scope_tab_of(option, counts));
        tabs.collect_view()
    };
    view! {
        <Tabs value=value on_value_change=change>
            <TabsList variant=TabsListVariant::Segmented attr:aria-label="Which tasks to show">
                {tabs}
            </TabsList>
        </Tabs>
    }
}
