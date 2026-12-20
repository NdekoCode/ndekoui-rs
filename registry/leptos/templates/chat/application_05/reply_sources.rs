use leptos::prelude::*;

use crate::components::ui::chat_source::{Source, SourceContent, SourceTrigger};

use super::data::SOURCES;

/// The pages the reply cites, each a pill with its preview on hover.
#[component]
pub fn ReplySources() -> impl IntoView {
    let items = move || {
        SOURCES
            .iter()
            .map(|source| {
                view! {
                    <li>
                        <Source href=source.href>
                            <SourceTrigger label=source.title show_mark=true />
                            <SourceContent title=source.title description=source.description />
                        </Source>
                    </li>
                }
            })
            .collect_view()
    };
    view! {
        <div class="space-y-2">
            <p class="text-muted-foreground text-xs font-medium">"Sources"</p>
            <ul class="flex flex-wrap gap-1.5">{items}</ul>
        </div>
    }
}
