use leptos::prelude::*;
use ndekoui_leptos::character_limit::js_length;
use ndekoui_leptos::icons::{CheckIcon, CircleIcon};
use ndekoui_leptos::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};
use ndekoui_leptos::{cn, use_id, use_prefers_reduced_motion};

use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;

/// A password rule and the test that meets it.
struct Rule {
    label: &'static str,
    is_met_by: fn(&str) -> bool,
}

const MIN_LENGTH: usize = 12;

fn has_min_length(password: &str) -> bool {
    let length = js_length(password);
    length >= MIN_LENGTH
}

fn has_mixed_case(password: &str) -> bool {
    let has_lower = password.chars().any(|letter| letter.is_ascii_lowercase());
    let has_upper = password.chars().any(|letter| letter.is_ascii_uppercase());
    has_lower && has_upper
}

fn has_number(password: &str) -> bool {
    password.chars().any(|letter| letter.is_ascii_digit())
}

fn has_symbol(password: &str) -> bool {
    password
        .chars()
        .any(|letter| !letter.is_ascii_alphanumeric())
}

const RULES: [Rule; 4] = [
    Rule {
        label: "12+ characters",
        is_met_by: has_min_length,
    },
    Rule {
        label: "Upper and lower case",
        is_met_by: has_mixed_case,
    },
    Rule {
        label: "A number",
        is_met_by: has_number,
    },
    Rule {
        label: "A symbol",
        is_met_by: has_symbol,
    },
];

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

fn badge_variant_of(is_met: bool) -> BadgeVariant {
    if is_met {
        return BadgeVariant::Success;
    }
    BadgeVariant::Secondary
}

fn badge_ink_of(is_met: bool) -> &'static str {
    if is_met {
        return "";
    }
    "text-muted-foreground"
}

fn rule_status_of(is_met: bool) -> &'static str {
    if is_met {
        return "met";
    }
    "not met yet"
}

fn met_count_of(password: &str) -> usize {
    let met = RULES.iter().filter(|rule| (rule.is_met_by)(password));
    met.count()
}

fn summary_of(met_count: usize) -> String {
    let total = RULES.len();
    if met_count == total {
        return "Every rule is met".to_string();
    }
    format!("{met_count} of {total} rules met")
}

fn rule_glyph_of(is_met: bool) -> AnyView {
    if is_met {
        return view! { <CheckIcon stroke_width=2.25 /> }.into_any();
    }
    view! { <CircleIcon class="opacity-60" /> }.into_any()
}

/// A new password field with its rules as badges below: each badge turns
/// green and swaps its circle for a check once its rule is met.
#[component]
pub fn Input64() -> impl IntoView {
    let rules_id = use_id();
    let described_by = rules_id.clone();
    let password = RwSignal::new(String::new());
    let should_reduce_motion = use_prefers_reduced_motion();
    let swap_motion = Signal::derive(move || swap_variants_of(should_reduce_motion.get()));
    let summary = move || {
        let met_count = password.with(|password| met_count_of(password));
        summary_of(met_count)
    };
    let change_password = move |text: String| password.set(text);
    let checks = move || {
        let checks = RULES.iter().map(|rule| {
            let is_met =
                Signal::derive(move || password.with(|password| (rule.is_met_by)(password)));
            view! { <RuleBadge label=rule.label is_met=is_met motion=swap_motion /> }
        });
        checks.collect_view()
    };
    view! {
        <div class="flex w-full max-w-xs flex-col gap-3">
            <Field>
                <FieldLabel>"Password"</FieldLabel>
                <Input
                    attr:r#type="password"
                    attr:autocomplete="new-password"
                    attr:placeholder="Choose a password"
                    value=password
                    on_value_change=change_password
                    aria_describedby=described_by
                />
            </Field>
            <ul id=rules_id class="flex flex-wrap gap-1.5" aria-label="Password rules">
                {checks}
            </ul>
            <span class="sr-only" aria-live="polite">{summary}</span>
        </div>
    }
}

/// One rule as a badge, its glyph swapping as the rule is met or lost.
#[component]
fn RuleBadge(
    label: &'static str,
    is_met: Signal<bool>,
    motion: Signal<PresenceMotion>,
) -> impl IntoView {
    let variant = Signal::derive(move || badge_variant_of(is_met.get()));
    let class = Signal::derive(move || {
        let ink = badge_ink_of(is_met.get());
        cn(&["transition-colors duration-150", ink])
    });
    let swap = use_swap(is_met, |is_met: &bool| *is_met);
    let status = move || rule_status_of(is_met.get());
    view! {
        <li>
            <Badge variant=variant class=class>
                <span class="relative flex">
                    <For each=move || swap.rows() key=|row| row.key let:row>
                        <GlyphRow is_met=row.item presence=row.presence motion=motion />
                    </For>
                </span>
                {label}
                <span class="sr-only">", " {status}</span>
            </Badge>
        </li>
    }
}

/// One glyph of a rule, entering and leaving its place.
#[component]
fn GlyphRow(is_met: bool, presence: PresenceRow, motion: Signal<PresenceMotion>) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    view! {
        <span class="flex" style=move || presence.style() node_ref=presence.node()>
            {rule_glyph_of(is_met)}
        </span>
    }
}
