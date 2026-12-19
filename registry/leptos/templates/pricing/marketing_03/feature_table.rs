use leptos::prelude::*;

use super::data::{FEATURE_GROUPS, FeatureGroup, FeatureRow};

fn row_of(row: &'static FeatureRow) -> impl IntoView + use<> {
    view! {
        <tr class="hairline-b border-border">
            <th scope="row" class="py-3 pe-4 text-left font-normal">
                {row.feature}
            </th>
            <td class="text-muted-foreground py-3 text-right">{row.value}</td>
        </tr>
    }
}

fn group_of(group: &'static FeatureGroup) -> impl IntoView + use<> {
    let rows = group.rows.iter().map(row_of);
    let rows = rows.collect_view();
    view! {
        <tbody>
            <tr>
                <th scope="rowgroup" colspan="2" class="pt-7 pb-2 text-left text-sm font-medium">
                    {group.title}
                </th>
            </tr>
            {rows}
        </tbody>
    }
}

/// The grouped table of everything the plan includes.
#[component]
pub fn FeatureTable() -> impl IntoView {
    let groups = FEATURE_GROUPS.iter().map(group_of);
    let groups = groups.collect_view();
    view! {
        <table class="w-full text-[13px]">
            <caption class="sr-only">"What the Studio plan includes"</caption>
            <thead>
                <tr class="hairline-b border-border text-muted-foreground text-xs">
                    <th scope="col" class="pb-3 text-left font-medium">
                        "Feature"
                    </th>
                    <th scope="col" class="pb-3 text-right font-medium">
                        "In the Studio plan"
                    </th>
                </tr>
            </thead>
            {groups}
        </table>
    }
}
