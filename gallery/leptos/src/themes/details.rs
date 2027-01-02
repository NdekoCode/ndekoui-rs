use leptos::prelude::*;

use super::SHORT_CODE;
use super::contrast_table::ContrastTable;
use super::css_lines::CssLines;
use super::model::presets::Preset;
use super::model::written::preset_code_of;
use crate::site::code_preview::CodePreview;
use crate::site::copy_field::CopyField;
use crate::site::framework_switch::use_chosen_framework;
use crate::site::install_command::install_command_of;
use crate::site::tray::{Tray, TrayCell};
use crate::site::tray_style::TRAY_CORNERS;

#[component]
pub fn ThemeDetails(#[prop(into)] preset: Signal<&'static Preset>) -> impl IntoView {
    let command = Signal::derive(move || install_command_of(preset.get().item_name));
    let copy_label = Signal::derive(move || {
        let title = preset.get().title;
        format!("Copy the install command of {title}")
    });
    let checks = Signal::derive(move || preset.get().checks());
    let framework = use_chosen_framework();
    let code = Signal::derive(move || preset_code_of(preset.get(), framework.get()));
    view! {
        <section aria-labelledby="themes-details-title">
            <Tray>
                <TrayCell class="flex flex-col gap-4 p-5">
                    <div class="flex flex-col gap-0.5">
                        <h3 id="themes-details-title" class="text-base font-medium">
                            {move || preset.get().title}
                        </h3>
                        <p class="text-muted-foreground text-[13px]">
                            {move || preset.get().description}
                        </p>
                    </div>
                    <CopyField value=command label=copy_label />
                </TrayCell>
                <TrayCell class="p-5">
                    <ContrastTable checks />
                </TrayCell>
                <div class=SHORT_CODE>
                    <CodePreview code=code class=TRAY_CORNERS>
                        <CssLines css=code />
                    </CodePreview>
                </div>
            </Tray>
        </section>
    }
}
