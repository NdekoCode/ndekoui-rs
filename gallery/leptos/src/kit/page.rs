use leptos::prelude::*;

use super::kit_group::{KitGroupSection, shown_units_of};
use super::kit_group_nav::{KitGroupLink, KitGroupNav, kit_group_id_of};
use super::{KIT_GROUPS, KitGroup};
use crate::registry::PRIMITIVE_COUNT;
use crate::site::framework_switch::FrameworkSupport;
use crate::site::page_heading::PageHeading;
use crate::site::scroll::scroll_to_named_target;

const PAGE_TITLE: &str = "Primitives - ndekoui";

pub fn count_label_of(count: usize, singular: &str, plural: &str) -> String {
    if count == 1 {
        return format!("1 {singular}");
    }
    format!("{count} {plural}")
}

fn group_link_of(group: &'static KitGroup) -> KitGroupLink {
    KitGroupLink {
        section_id: kit_group_id_of(group.id),
        title: group.title,
        count: shown_units_of(group).len(),
    }
}

fn section_of(group: &'static KitGroup) -> impl IntoView {
    view! { <KitGroupSection group /> }
}

#[component]
pub fn KitPage() -> impl IntoView {
    document().set_title(PAGE_TITLE);
    let links: Vec<KitGroupLink> = KIT_GROUPS.iter().map(group_link_of).collect();
    let shown_count: usize = links.iter().map(|link| link.count).sum();
    let lead = format!("{shown_count} of the {PRIMITIVE_COUNT} primitives, live on this page.");
    let sections = KIT_GROUPS.iter().map(section_of);
    let sections = sections.collect_view();
    Effect::new(move |_| scroll_to_named_target());
    view! {
        <div class="flex flex-col gap-14">
            <PageHeading
                title="Primitives"
                lead
                description="Open the code of any of them to copy it or the command that installs it. The others come with the components that use them."
                action=|| view! { <FrameworkSupport /> }
            />
            <KitGroupNav links />
            {sections}
        </div>
    }
}
