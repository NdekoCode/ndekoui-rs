use leptos::prelude::*;

use crate::components::ui::tabs::{Tabs, TabsList, TabsListVariant, TabsTab};

#[component]
pub fn AppToggle() -> impl IntoView {
    view! {
        <Tabs default_value="wireframe">
            <TabsList variant=TabsListVariant::Segmented attr:aria-label="View">
                <TabsTab value="sitemap">"Sitemap"</TabsTab>
                <TabsTab value="wireframe">"Wireframe"</TabsTab>
            </TabsList>
        </Tabs>
    }
}
