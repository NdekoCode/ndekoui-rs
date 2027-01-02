use dioxus::prelude::*;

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
pub fn ThemeDetails(preset: &'static Preset) -> Element {
    let title = preset.title;
    let command = install_command_of(preset.item_name);
    let copy_label = format!("Copy the install command of {title}");
    let framework = use_chosen_framework();
    let code = preset_code_of(preset, framework());
    rsx! {
        section { "aria-labelledby": "themes-details-title",
            Tray {
                TrayCell { class: "flex flex-col gap-4 p-5",
                    div { class: "flex flex-col gap-0.5",
                        h3 {
                            id: "themes-details-title",
                            class: "text-base font-medium",
                            "{title}"
                        }
                        p { class: "text-muted-foreground text-[13px]", "{preset.description}" }
                    }
                    CopyField { value: command, label: copy_label }
                }
                TrayCell { class: "p-5",
                    ContrastTable { checks: preset.checks() }
                }
                div { class: SHORT_CODE,
                    CodePreview { code: code.clone(), class: TRAY_CORNERS,
                        CssLines { css: code }
                    }
                }
            }
        }
    }
}
