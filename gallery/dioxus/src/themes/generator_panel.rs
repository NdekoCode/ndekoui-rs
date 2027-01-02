use dioxus::prelude::*;

use super::SHORT_CODE;
use super::contrast_table::ContrastTable;
use super::css_lines::CssLines;
use super::hue_slider::HueSlider;
use super::miniature::ThemeMiniature;
use super::model::css::CUSTOM_SCOPE;
use super::model::generator::{GeneratedTheme, GeneratorChoice, RADII};
use super::model::neutrals::{NEUTRAL_FAMILIES, NeutralFamily};
use super::model::written::{code_note_of, code_title_of};
use crate::components::ui::segments::{Segment, Segments};
use crate::site::code_preview::CodePreview;
use crate::site::copy_field::CopyField;
use crate::site::framework_switch::use_chosen_framework;
use crate::site::tray::{Tray, TrayCell};
use crate::site::tray_style::TRAY_CORNERS;

fn neutral_segments() -> Vec<Segment> {
    let segment_of = |family: NeutralFamily| Segment::new(family.id(), family.label());
    NEUTRAL_FAMILIES.into_iter().map(segment_of).collect()
}

fn radius_label_of(radius: &'static str) -> &'static str {
    if radius == "0rem" {
        return "0";
    }
    radius
}

fn radius_segments() -> Vec<Segment> {
    let segment_of = |radius| Segment::new(radius, radius_label_of(radius));
    RADII.into_iter().map(segment_of).collect()
}

#[component]
fn ControlRow(
    label: &'static str,
    #[props(into)] value: Option<String>,
    children: Element,
) -> Element {
    rsx! {
        div { class: "flex flex-col gap-1.5",
            div { class: "flex items-baseline justify-between gap-3",
                span { class: "text-[13px] font-medium", "{label}" }
                if let Some(value) = value {
                    span { class: "text-muted-foreground text-xs tabular-nums", "{value}" }
                }
            }
            {children}
        }
    }
}

#[component]
pub fn ThemeGeneratorPanel(
    choice: GeneratorChoice,
    theme: GeneratedTheme,
    code: String,
    share_url: String,
    on_change: EventHandler<GeneratorChoice>,
) -> Element {
    let change_hue = move |hue: u16| {
        on_change.call(GeneratorChoice { hue, ..choice });
    };
    let change_neutral = move |id: String| {
        let Some(neutral) = NeutralFamily::from_id(&id) else {
            return;
        };
        on_change.call(GeneratorChoice { neutral, ..choice });
    };
    let change_radius = move |picked: String| {
        let radius = RADII.into_iter().find(|radius| *radius == picked);
        let Some(radius) = radius else {
            return;
        };
        on_change.call(GeneratorChoice { radius, ..choice });
    };

    let framework = use_chosen_framework();

    rsx! {
        Tray {
            TrayCell { class: "flex flex-col gap-5 p-5",
                ControlRow { label: "Hue", value: "{choice.hue}°",
                    HueSlider { hue: choice.hue, on_hue_change: change_hue }
                }
                ControlRow { label: "Neutral family",
                    Segments {
                        value: choice.neutral.id(),
                        segments: neutral_segments(),
                        on_value_change: change_neutral,
                        label: "Neutral family",
                        class: "w-full sm:w-64",
                    }
                }
                ControlRow { label: "Radius",
                    Segments {
                        value: choice.radius,
                        segments: radius_segments(),
                        on_value_change: change_radius,
                        label: "Radius",
                        class: "w-full sm:w-80",
                    }
                }
            }
            TrayCell { class: "flex flex-col gap-4 p-5",
                div { class: "flex flex-wrap items-start gap-x-4 gap-y-3",
                    ThemeMiniature { scope: CUSTOM_SCOPE, class: "w-32 shrink-0" }
                    ul { class: "text-muted-foreground flex min-w-48 flex-1 flex-col gap-1 text-xs",
                        for note in theme.notes {
                            li { key: "{note}", "{note}" }
                        }
                    }
                }
                ContrastTable { checks: theme.checks }
            }
            div { class: "flex flex-wrap items-baseline justify-between gap-x-4 px-5 pt-3 pb-1.5",
                span { class: "text-[13px] font-medium", {code_title_of(framework())} }
                p { class: "text-muted-foreground text-xs",
                    {code_note_of(framework())}
                }
            }
            div { class: SHORT_CODE,
                CodePreview { code: code.clone(), class: TRAY_CORNERS,
                    CssLines { css: code }
                }
            }
            TrayCell { class: "p-5",
                ControlRow { label: "Link to this theme",
                    CopyField { value: share_url, label: "Copy the link to this theme" }
                }
            }
        }
    }
}
