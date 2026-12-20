//! The preset that is picked: its install command, its contrasts and its
//! stylesheet, as `theme-details.tsx` shows them.

use leptos::prelude::*;

use super::SHORT_CODE;
use super::contrast_table::ContrastTable;
use super::css_lines::CssLines;
use super::model::presets::Preset;
use crate::site::code_preview::CodePreview;
use crate::site::copy_field::CopyField;
use crate::site::install_command::install_command_of;

#[component]
pub fn ThemeDetails(#[prop(into)] preset: Signal<&'static Preset>) -> impl IntoView {
    let command = Signal::derive(move || install_command_of(preset.get().item_name));
    let copy_label = Signal::derive(move || {
        let title = preset.get().title;
        format!("Copy the install command of {title}")
    });
    let checks = Signal::derive(move || preset.get().checks());
    let stylesheet = Signal::derive(move || preset.get().stylesheet().to_string());
    view! {
        <section aria-labelledby="themes-details-title" class="flex flex-col gap-4">
            <div class="flex flex-col gap-1">
                <h3 id="themes-details-title" class="text-sm font-medium">
                    {move || preset.get().title}
                </h3>
                <p class="text-muted-foreground text-[13px]">
                    {move || preset.get().description}
                </p>
            </div>
            <CopyField value=command label=copy_label />
            <ContrastTable checks />
            <div class=SHORT_CODE>
                <div class="not-prose rounded-xl text-[13px]">
                    <CodePreview code=stylesheet>
                        <CssLines css=stylesheet />
                    </CodePreview>
                </div>
            </div>
        </section>
    }
}
