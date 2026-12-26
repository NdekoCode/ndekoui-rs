use leptos::prelude::*;

use crate::components::ui::company_mark::{CompanyMark, CompanyMarkSize};

const NAMED_COMPANIES: [&str; 3] = ["Tidewell", "Brightmoor Supply", "Mossline"];

const OTHER_COMPANIES: [&str; 5] = [
    "Harbor",
    "Calder Freight",
    "Pinecrest",
    "Solway Books",
    "Oatfield",
];

fn named_row_of(company: &'static str) -> impl IntoView {
    view! {
        <li class="flex items-center gap-2">
            <CompanyMark seed=company />
            {company}
        </li>
    }
}

fn other_mark_of(company: &'static str) -> impl IntoView {
    view! { <CompanyMark seed=company size=CompanyMarkSize::Lg title=company /> }
}

#[component]
pub fn CompanyMarkDemo() -> impl IntoView {
    let named = NAMED_COMPANIES.into_iter().map(named_row_of);
    let named = named.collect_view();
    let others = OTHER_COMPANIES.into_iter().map(other_mark_of);
    let others = others.collect_view();

    view! {
        <div class="flex flex-col gap-3 text-[13px]">
            <ul class="flex flex-col gap-2">{named}</ul>
            <div class="flex items-center gap-1.5">{others}</div>
        </div>
    }
}

pub fn render() -> AnyView {
    view! { <CompanyMarkDemo /> }.into_any()
}
