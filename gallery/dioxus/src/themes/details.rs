//! The preset that is picked: its install command, its contrasts and its
//! stylesheet, as `theme-details.tsx` shows them.

use dioxus::prelude::*;

use super::SHORT_CODE;
use super::contrast_table::ContrastTable;
use super::css_lines::CssLines;
use super::model::presets::Preset;
use crate::site::code_preview::CodePreview;
use crate::site::copy_field::CopyField;
use crate::site::install_command::install_command_of;

#[component]
pub fn ThemeDetails(preset: &'static Preset) -> Element {
    let title = preset.title;
    let command = install_command_of(preset.item_name);
    let copy_label = format!("Copy the install command of {title}");
    let stylesheet = preset.stylesheet();
    rsx! {
        section {
            "aria-labelledby": "themes-details-title",
            class: "flex flex-col gap-4",
            div { class: "flex flex-col gap-1",
                h3 { id: "themes-details-title", class: "text-sm font-medium", "{title}" }
                p { class: "text-muted-foreground text-[13px]", "{preset.description}" }
            }
            CopyField { value: command, label: copy_label }
            ContrastTable { checks: preset.checks() }
            div { class: SHORT_CODE,
                div { class: "not-prose rounded-xl text-[13px]",
                    CodePreview { code: stylesheet,
                        CssLines { css: stylesheet }
                    }
                }
            }
        }
    }
}
