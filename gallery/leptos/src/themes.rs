mod contrast_table;
mod css_lines;
mod details;
mod generator_panel;
mod hue_slider;
mod miniature;
#[path = "../../shared/themes/mod.rs"]
pub mod model;
mod preset_gallery;
mod preview;
mod preview_chart;
mod preview_parts;
mod workbench;
#[path = "../../shared/themes/written.rs"]
mod written;

use leptos::prelude::*;

use self::model::presets::PRESETS;
use self::workbench::ThemesWorkbench;
use crate::kit::page::count_label_of;
use crate::site::page_heading::PageHeading;
use crate::site::scroll::scroll_to_named_target;

const PAGE_TITLE: &str = "Themes for Leptos, Dioxus and GPUI - ndekoui";

const SHORT_CODE: &str = "[&_.overflow-auto]:max-h-80";

#[component]
pub fn ThemesPage() -> impl IntoView {
    document().set_title(PAGE_TITLE);
    let count = count_label_of(PRESETS.len(), "theme", "themes");
    let lead = format!("{count} that recolour every piece at once.");
    Effect::new(move |_| scroll_to_named_target());
    view! {
        <div class="flex flex-col gap-14">
            <PageHeading title="Themes" lead description="Each sets the primary colour, brand text, the focus ring and the chart colours, measured against WCAG AA in light and dark." />
            <ThemesWorkbench />
        </div>
    }
}
