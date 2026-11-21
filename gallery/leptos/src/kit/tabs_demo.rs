//! The tabs' demo, as `app/kit/_demos/navigation-demos.tsx` draws it in
//! ndekoui.

use leptos::prelude::*;

use crate::components::ui::tabs::{Tabs, TabsList, TabsListVariant, TabsPanel, TabsTab};

const TAB_PANEL: &str = "text-muted-foreground text-[13px]";

/// Two tab lists side by side: tabs on a hairline, and tabs in a tray.
#[component]
pub fn TabsDemo() -> impl IntoView {
    view! {
        <div class="grid w-full gap-8 sm:grid-cols-2">
            <Tabs default_value="overview">
                <TabsList>
                    <TabsTab value="overview">"Overview"</TabsTab>
                    <TabsTab value="activity">"Activity"</TabsTab>
                    <TabsTab value="settings">"Settings"</TabsTab>
                </TabsList>
                <TabsPanel value="overview" class=TAB_PANEL>
                    "The project at a glance."
                </TabsPanel>
                <TabsPanel value="activity" class=TAB_PANEL>
                    "What changed, newest first."
                </TabsPanel>
                <TabsPanel value="settings" class=TAB_PANEL>
                    "Name, members and access."
                </TabsPanel>
            </Tabs>
            <Tabs default_value="list">
                <TabsList variant=TabsListVariant::Segmented>
                    <TabsTab value="list">"List"</TabsTab>
                    <TabsTab value="board">"Board"</TabsTab>
                    <TabsTab value="timeline">"Timeline"</TabsTab>
                </TabsList>
                <TabsPanel value="list" class=TAB_PANEL>
                    "Rows grouped by status."
                </TabsPanel>
                <TabsPanel value="board" class=TAB_PANEL>
                    "Columns you can drag cards across."
                </TabsPanel>
                <TabsPanel value="timeline" class=TAB_PANEL>
                    "Bars on a calendar."
                </TabsPanel>
            </Tabs>
        </div>
    }
}

/// The demo, for its tile on the kit page.
pub fn render() -> AnyView {
    view! { <TabsDemo /> }.into_any()
}
