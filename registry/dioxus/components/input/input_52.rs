use dioxus::prelude::*;
use ndekoui_dioxus::character_limit::js_length;
use ndekoui_dioxus::icons::{CheckIcon, EyeIcon, EyeOffIcon, XIcon};
use ndekoui_dioxus::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};
use ndekoui_dioxus::{cn, use_id, use_prefers_reduced_motion};

use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;

/// A rule the password must follow.
struct Requirement {
    is_met_by: fn(&str) -> bool,
    label: &'static str,
}

fn has_eight_characters(password: &str) -> bool {
    let length = js_length(password);
    length >= 8
}

fn has_number(password: &str) -> bool {
    password.chars().any(|letter| letter.is_ascii_digit())
}

fn has_lowercase(password: &str) -> bool {
    password.chars().any(|letter| letter.is_ascii_lowercase())
}

fn has_uppercase(password: &str) -> bool {
    password.chars().any(|letter| letter.is_ascii_uppercase())
}

const REQUIREMENTS: [Requirement; 4] = [
    Requirement {
        is_met_by: has_eight_characters,
        label: "At least 8 characters",
    },
    Requirement {
        is_met_by: has_number,
        label: "At least 1 number",
    },
    Requirement {
        is_met_by: has_lowercase,
        label: "At least 1 lowercase letter",
    },
    Requirement {
        is_met_by: has_uppercase,
        label: "At least 1 uppercase letter",
    },
];

const MAX_SCORE: usize = REQUIREMENTS.len();

const FIELD_BUTTON: &str = "text-muted-foreground hover:bg-foreground/5 hover:text-foreground focus-visible:ring-ring/25 absolute inset-y-0 end-1 my-auto flex size-6 items-center justify-center rounded-md outline-none transition-[color,background-color,box-shadow] focus-visible:ring-[3px] disabled:pointer-events-none disabled:opacity-50";

const STRENGTH_FILL: &str = concat!(
    "h-full w-full rounded-full ",
    "-translate-x-(--strength-remaining) rtl:translate-x-(--strength-remaining) ",
    "transition-[translate,background-color] duration-300 ease-(--ease-out-strong)",
);

const STRENGTH_TRACK: &str =
    "bg-foreground/[0.08] mt-3 mb-4 h-1 w-full overflow-hidden rounded-full";

const REQUIREMENT_LABEL: &str = "text-muted-foreground text-xs transition-colors";

const SWAP_TRANSITION: Transition = Transition::tween(0.15, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

const SWAP_HIDDEN: Target = Target {
    opacity: Some(0.0),
    scale: Some(0.6),
    blur: Some(2.0),
    ..Target::NONE
};

const SWAP_VARIANTS: PresenceMotion = PresenceMotion {
    initial: SWAP_HIDDEN,
    animate: Target {
        opacity: Some(1.0),
        scale: Some(1.0),
        blur: Some(0.0),
        ..Target::NONE
    },
    exit: SWAP_HIDDEN,
    transition: SWAP_TRANSITION,
    delay: 0.0,
    exit_transition: SWAP_TRANSITION,
    exit_delay: 0.0,
};

const FADE_HIDDEN: Target = Target {
    opacity: Some(0.0),
    ..Target::NONE
};

const FADE_VARIANTS: PresenceMotion = PresenceMotion {
    initial: FADE_HIDDEN,
    animate: Target {
        opacity: Some(1.0),
        ..Target::NONE
    },
    exit: FADE_HIDDEN,
    transition: SWAP_TRANSITION,
    delay: 0.0,
    exit_transition: SWAP_TRANSITION,
    exit_delay: 0.0,
};

fn swap_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    SWAP_VARIANTS
}

fn input_type_of(is_visible: bool) -> &'static str {
    if is_visible {
        return "text";
    }
    "password"
}

fn requirement_status_of(is_met: bool) -> &'static str {
    if is_met {
        return "met";
    }
    "not met"
}

fn requirement_ink_of(is_met: bool) -> &'static str {
    if is_met {
        return "text-success-foreground";
    }
    ""
}

fn strength_tone_of(score: usize) -> &'static str {
    if score == 0 {
        return "bg-transparent";
    }
    if score <= 2 {
        return "bg-destructive";
    }
    if score == 3 {
        return "bg-warning";
    }
    "bg-success"
}

fn strength_label_of(score: usize) -> &'static str {
    if score == 0 {
        return "Enter a password";
    }
    if score <= 2 {
        return "Weak password";
    }
    if score == 3 {
        return "Medium password";
    }
    "Strong password"
}

fn score_of(password: &str) -> usize {
    let met = REQUIREMENTS
        .iter()
        .filter(|requirement| (requirement.is_met_by)(password));
    met.count()
}

/// The fill's offset: the share of the bar still empty.
fn fill_style_of(score: usize) -> String {
    let strength_ratio = score as f64 / MAX_SCORE as f64;
    let strength_percent = strength_ratio * 100.0;
    let strength_remaining = 100.0 - strength_percent;
    format!("--strength-remaining:{strength_remaining}%")
}

fn visibility_glyph_of(is_visible: bool) -> Element {
    if is_visible {
        return rsx! {
            EyeOffIcon { class: "size-4" }
        };
    }
    rsx! {
        EyeIcon { class: "size-4" }
    }
}

fn requirement_glyph_of(is_met: bool) -> Element {
    if is_met {
        return rsx! {
            CheckIcon { class: "text-success-foreground size-4" }
        };
    }
    rsx! {
        XIcon { class: "text-muted-foreground size-4" }
    }
}

/// A password field with a strength bar and its requirements: the bar
/// fills and changes tone, and each requirement swaps its cross for a check.
#[component]
pub fn Input52() -> Element {
    let input_id = use_id();
    let description_id = use_id();
    let mut password = use_signal(String::new);
    let mut is_visible = use_signal(|| false);
    let should_reduce_motion = use_prefers_reduced_motion();
    let swap_motion = swap_variants_of(should_reduce_motion());
    let typed = password();
    let visible = is_visible();
    let score = score_of(&typed);
    let strength_label = strength_label_of(score);
    let glyphs = use_swap(&visible, |is_visible: &bool| *is_visible);
    let glyph_rows = glyphs.rows();
    let labels = use_swap(&strength_label, |label: &&'static str| *label);
    let label_rows = labels.rows();
    let fill_class = cn(&[STRENGTH_FILL, strength_tone_of(score)]);
    let fill_style = fill_style_of(score);
    let change_password = move |text: String| password.set(text);
    let toggle_visibility = move |_| is_visible.toggle();
    rsx! {
        div { class: "flex w-full max-w-xs flex-col",
            Field {
                FieldLabel { "Password" }
                div { class: "relative",
                    Input {
                        id: "{input_id}",
                        class: "pe-8",
                        r#type: input_type_of(visible),
                        placeholder: "Choose a password",
                        value: "{typed}",
                        on_value_change: change_password,
                        aria_describedby: "{description_id}",
                    }
                    button {
                        r#type: "button",
                        class: FIELD_BUTTON,
                        onclick: toggle_visibility,
                        aria_label: "Show password",
                        aria_pressed: "{visible}",
                        aria_controls: "{input_id}",
                        for row in glyph_rows {
                            SwapRow {
                                key: "{row.key}",
                                class: "flex",
                                presence: row.presence,
                                motion: swap_motion,
                                {visibility_glyph_of(row.item)}
                            }
                        }
                    }
                }
            }
            div {
                class: STRENGTH_TRACK,
                role: "progressbar",
                aria_valuenow: "{score}",
                aria_valuemin: "0",
                aria_valuemax: "{MAX_SCORE}",
                aria_label: "Password strength",
                div { class: fill_class, style: fill_style }
            }
            p { id: "{description_id}", class: "mb-2 text-[13px] font-medium",
                span { class: "sr-only", "{strength_label}. Must contain:" }
                span { aria_hidden: "true",
                    span { class: "relative inline-flex",
                        for row in label_rows {
                            SwapRow {
                                key: "{row.key}",
                                class: "inline-flex",
                                presence: row.presence,
                                motion: swap_motion,
                                "{row.item}"
                            }
                        }
                    }
                    ". Must contain:"
                }
            }
            ul {
                class: "flex flex-col gap-1.5",
                aria_label: "Password requirements",
                for requirement in REQUIREMENTS.iter() {
                    RequirementRow {
                        key: "{requirement.label}",
                        label: requirement.label,
                        is_met: (requirement.is_met_by)(&typed),
                        motion: swap_motion,
                    }
                }
            }
        }
    }
}

/// One requirement, its glyph swapping as it is met or lost.
#[component]
fn RequirementRow(label: &'static str, is_met: bool, motion: PresenceMotion) -> Element {
    let swap = use_swap(&is_met, |is_met: &bool| *is_met);
    let rows = swap.rows();
    let label_class = cn(&[REQUIREMENT_LABEL, requirement_ink_of(is_met)]);
    rsx! {
        li { class: "flex items-center gap-2",
            span { class: "relative flex",
                for row in rows {
                    SwapRow {
                        key: "{row.key}",
                        class: "flex",
                        presence: row.presence,
                        motion,
                        {requirement_glyph_of(row.item)}
                    }
                }
            }
            span { class: label_class,
                "{label}"
                span { class: "sr-only", ", requirement {requirement_status_of(is_met)}" }
            }
        }
    }
}

/// One value of a swap, entering and leaving its place.
#[component]
fn SwapRow(
    class: &'static str,
    presence: PresenceRow,
    motion: PresenceMotion,
    children: Element,
) -> Element {
    let presence = use_row_presence(presence, motion);
    rsx! {
        span {
            class,
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            {children}
        }
    }
}
