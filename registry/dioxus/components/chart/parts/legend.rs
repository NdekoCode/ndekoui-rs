use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use crate::components::lib::demonstration::pressed_quiet_of;

const TOGGLE: &str = "hover:bg-foreground/5 focus-visible:ring-ring/25 flex h-7 cursor-pointer items-center gap-2 rounded-md px-1.5 text-xs outline-none";

const TOGGLE_MOTION: &str = "transition-[color,background-color,scale] duration-150 ease-(--ease-out-strong) focus-visible:ring-[3px] active:scale-[0.97]";

/// One series in the legend.
#[derive(Clone, Debug, PartialEq)]
pub struct LegendEntry {
    pub id: String,
    pub label: String,
    /// The colour of the mark. The label keeps a text colour.
    pub color: String,
    /// A series taken off the plot keeps its place and its colour, faded.
    pub is_off: bool,
}

fn key_opacity_of(is_off: bool) -> &'static str {
    if is_off {
        return "opacity-30";
    }
    ""
}

fn label_tone_of(is_off: bool) -> &'static str {
    if is_off {
        return "text-muted-foreground";
    }
    "text-foreground"
}

/// The coloured mark of a series.
#[component]
fn LegendKey(color: String, is_off: bool) -> Element {
    let classes = cn(&[
        "h-0.5 w-3 shrink-0 rounded-full transition-opacity duration-150",
        key_opacity_of(is_off),
    ]);
    rsx! {
        span {
            "aria-hidden": "true",
            class: "{classes}",
            style: "background-color:{color}",
        }
    }
}

/// The series of a chart by name and colour. With `on_toggle` each entry is a button that takes its
/// series off the plot and puts it back.
#[component]
pub fn Legend(
    entries: Vec<LegendEntry>,
    /// What the list names, for screen readers.
    #[props(into)]
    label: String,
    on_toggle: Option<Callback<String>>,
    /// The entry a demonstration is pressing.
    pressed_id: Option<String>,
    #[props(into)] class: Option<String>,
) -> Element {
    let classes = cn(&[
        "-mx-1.5 flex flex-wrap gap-x-1 gap-y-0.5",
        class.as_deref().unwrap_or_default(),
    ]);
    rsx! {
        ul { "aria-label": label, class: "{classes}",
            for entry in entries {
                li { key: "{entry.id}",
                    if let Some(on_toggle) = on_toggle {
                        button {
                            r#type: "button",
                            "aria-pressed": "{!entry.is_off}",
                            onclick: {
                                let id = entry.id.clone();
                                move |_| on_toggle.call(id.clone())
                            },
                            class: cn(
                                &[
                                    TOGGLE,
                                    TOGGLE_MOTION,
                                    label_tone_of(entry.is_off),
                                    pressed_quiet_of(pressed_id.as_deref() == Some(entry.id.as_str())),
                                ],
                            ),
                            LegendKey {
                                color: entry.color.clone(),
                                is_off: entry.is_off,
                            }
                            "{entry.label}"
                        }
                    } else {
                        span { class: "flex h-7 items-center gap-2 px-1.5 text-xs",
                            LegendKey {
                                color: entry.color.clone(),
                                is_off: entry.is_off,
                            }
                            "{entry.label}"
                        }
                    }
                }
            }
        }
    }
}
