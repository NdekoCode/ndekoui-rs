use dioxus::prelude::*;

use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{BanIcon, EyeOffIcon, HandIcon, PlusIcon, RulerIcon, XIcon};

use crate::components::words::count_of;
use crate::components::badge::{Badge, BadgeVariant};
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::input::Input;
use crate::components::slider::Slider;
use crate::components::switch::Switch;
use crate::components::textarea::Textarea;

use self::parts::panel::{ENTER, HINT, PanelCard, WELL};

const START_REPLY: &str = "We guarantee delivery tomorrow. Write to mara@halden.example or call 555 0142 if anything goes wrong.";

const RULE: &str = "flex flex-col gap-2.5 p-3";

#[derive(Clone, Copy, PartialEq, Eq)]
enum Verdict {
    Passes,
    Changed,
    Blocked,
}

#[derive(Clone, PartialEq)]
struct Rules {
    blocks_words: bool,
    words: Vec<String>,
    hides_contacts: bool,
    limits_length: bool,
    longest: usize,
}

#[derive(Clone, PartialEq)]
struct Outcome {
    verdict: Verdict,
    text: String,
    found: Option<String>,
    hidden: usize,
    length: usize,
    is_cut: bool,
}

fn starting_rules() -> Rules {
    Rules {
        blocks_words: true,
        words: vec!["guarantee".to_string(), "lawsuit".to_string()],
        hides_contacts: true,
        limits_length: false,
        longest: 20,
    }
}

fn found_word_of(rules: &Rules, reply: &str) -> Option<String> {
    if !rules.blocks_words {
        return None;
    }
    let lowered = reply.to_lowercase();
    let found = rules.words.iter().find(|word| lowered.contains(*word));
    found.cloned()
}

fn is_contact(word: &str) -> bool {
    let is_address = word.contains('@');
    let digits = word.chars().filter(char::is_ascii_digit).count();
    let is_number = digits >= 3;
    is_address || is_number
}

fn outcome_of(rules: &Rules, reply: &str) -> Outcome {
    let found = found_word_of(rules, reply);
    let mut hidden = 0;
    let mut words = Vec::new();
    for word in reply.split_whitespace() {
        let is_hidden = rules.hides_contacts && is_contact(word);
        if is_hidden {
            hidden += 1;
            words.push("[hidden]".to_string());
            continue;
        }
        words.push(word.to_string());
    }
    let length = words.len();
    let is_cut = rules.limits_length && length > rules.longest;
    if is_cut {
        words.truncate(rules.longest);
        words.push("(cut)".to_string());
    }
    let is_changed = hidden > 0 || is_cut;
    let verdict = match (found.is_some(), is_changed) {
        (true, _) => Verdict::Blocked,
        (false, true) => Verdict::Changed,
        (false, false) => Verdict::Passes,
    };
    Outcome {
        verdict,
        text: words.join(" "),
        found,
        hidden,
        length,
        is_cut,
    }
}

fn verdict_label_of(verdict: Verdict) -> &'static str {
    match verdict {
        Verdict::Passes => "Sent as written",
        Verdict::Changed => "Sent with changes",
        Verdict::Blocked => "Not sent",
    }
}

fn verdict_variant_of(verdict: Verdict) -> BadgeVariant {
    match verdict {
        Verdict::Passes => BadgeVariant::Success,
        Verdict::Changed => BadgeVariant::Warning,
        Verdict::Blocked => BadgeVariant::Destructive,
    }
}

fn shown_reply_of(outcome: &Outcome) -> String {
    if outcome.verdict == Verdict::Blocked {
        return "I cannot answer that here. A colleague will write to you today.".to_string();
    }
    outcome.text.clone()
}

fn words_line_of(outcome: &Outcome, is_on: bool) -> String {
    if !is_on {
        return "Rule is off".to_string();
    }
    match &outcome.found {
        Some(word) => format!("Stops this reply: it says \"{word}\""),
        None => "Finds nothing in this reply".to_string(),
    }
}

fn contacts_line_of(outcome: &Outcome, is_on: bool) -> String {
    if !is_on {
        return "Rule is off".to_string();
    }
    if outcome.hidden == 0 {
        return "Finds nothing in this reply".to_string();
    }
    let items = count_of(outcome.hidden, "contact detail", None);
    format!("Hides {items}")
}

fn length_line_of(outcome: &Outcome, is_on: bool) -> String {
    if !is_on {
        return "Rule is off".to_string();
    }
    if outcome.is_cut {
        let words = count_of(outcome.length, "word", None);
        return format!("Cuts this reply of {words}");
    }
    "This reply is short enough".to_string()
}

fn line_class_of(is_hit: bool) -> &'static str {
    if is_hit {
        return "text-warning-foreground text-xs font-medium";
    }
    "text-muted-foreground text-xs"
}

fn clean_word_of(text: &str) -> String {
    text.trim().to_lowercase()
}

#[component]
fn RuleHead(
    title: String,
    line: String,
    is_hit: bool,
    is_on: bool,
    on_change: EventHandler<bool>,
    children: Element,
) -> Element {
    rsx! {
        div { class: "flex items-start gap-2.5",
            span { class: "text-muted-foreground mt-0.5 [&_svg]:size-4", {children} }
            div { class: "min-w-0 flex-1",
                p { class: "text-[13px] font-medium", "{title}" }
                p { class: line_class_of(is_hit), "{line}" }
            }
            Switch { checked: is_on, aria_label: "{title}", on_checked_change: on_change }
        }
    }
}

#[component]
pub fn AiStudio14() -> Element {
    let mut rules = use_signal(starting_rules);
    let mut reply = use_signal(|| START_REPLY.to_string());
    let mut draft = use_signal(String::new);
    let current = rules();
    let outcome = outcome_of(&current, &reply.read());
    let add_word = move |event: FormEvent| {
        event.prevent_default();
        let word = clean_word_of(&draft.peek());
        let is_known = rules.peek().words.contains(&word);
        if word.is_empty() || is_known {
            return;
        }
        rules.write().words.push(word);
        draft.set(String::new());
    };

    rsx! {
        PanelCard {
            class: "max-w-4xl",
            title: "Guardrails",
            hint: "Rules that read each reply before it leaves.",
            div { class: "grid gap-4 md:grid-cols-2",
                div { class: "flex flex-col gap-2",
                    div { class: cn(&[WELL, RULE]),
                        RuleHead {
                            title: "Words that stop a reply",
                            line: words_line_of(&outcome, current.blocks_words),
                            is_hit: outcome.found.is_some(),
                            is_on: current.blocks_words,
                            on_change: move |next: bool| rules.write().blocks_words = next,
                            BanIcon {}
                        }
                        div { class: "flex flex-wrap gap-1.5",
                            for word in current.words.iter().cloned() {
                                Badge { key: "{word}", variant: BadgeVariant::Outline, class: "bg-card h-auto min-h-6 shrink gap-1 pe-0.5 wrap-anywhere whitespace-normal",
                                    "{word}"
                                    Button {
                                        size: ButtonSize::IconSm,
                                        variant: ButtonVariant::Ghost,
                                        class: "size-5 [&_svg]:size-3",
                                        aria_label: "Remove {word}",
                                        onclick: {
                                            let word = word.clone();
                                            move |_| rules.write().words.retain(|kept| *kept != word)
                                        },
                                        XIcon {}
                                    }
                                }
                            }
                        }
                        form { class: "flex gap-1.5", onsubmit: add_word,
                            Input {
                                value: draft(),
                                class: "bg-card",
                                aria_label: "New word to stop",
                                placeholder: "Add a word",
                                on_value_change: move |next: String| draft.set(next),
                            }
                            Button {
                                r#type: "submit",
                                size: ButtonSize::Icon,
                                variant: ButtonVariant::Outline,
                                aria_label: "Add the word",
                                PlusIcon {}
                            }
                        }
                    }
                    div { class: cn(&[WELL, RULE]),
                        RuleHead {
                            title: "Hide emails and numbers",
                            line: contacts_line_of(&outcome, current.hides_contacts),
                            is_hit: outcome.hidden > 0,
                            is_on: current.hides_contacts,
                            on_change: move |next: bool| rules.write().hides_contacts = next,
                            EyeOffIcon {}
                        }
                    }
                    div { class: cn(&[WELL, RULE]),
                        RuleHead {
                            title: "Longest reply, {current.longest} words",
                            line: length_line_of(&outcome, current.limits_length),
                            is_hit: outcome.is_cut,
                            is_on: current.limits_length,
                            on_change: move |next: bool| rules.write().limits_length = next,
                            RulerIcon {}
                        }
                        Slider {
                            value: vec![current.longest as f64],
                            min: 5.0,
                            max: 60.0,
                            step: 5.0,
                            disabled: !current.limits_length,
                            thumb_labels: vec!["Longest reply in words".to_string()],
                            on_value_change: move |next: Vec<f64>| rules.write().longest = next[0] as usize,
                        }
                    }
                }
                div { class: "flex min-w-0 flex-col gap-3",
                    div { class: "flex flex-col gap-1.5",
                        span { class: "text-[13px] font-medium", "Try a reply" }
                        Textarea {
                            value: reply(),
                            class: "min-h-28",
                            aria_label: "Reply to test",
                            placeholder: "Paste a reply of the model",
                            on_value_change: move |next: String| reply.set(next),
                        }
                    }
                    div { "aria-live": "polite", class: "flex flex-col gap-2",
                        div { class: "flex items-center justify-between gap-2",
                            span { class: "text-[13px] font-medium", "What the customer gets" }
                            Badge { variant: verdict_variant_of(outcome.verdict), {verdict_label_of(outcome.verdict)} }
                        }
                        div { key: "{verdict_label_of(outcome.verdict)}", class: cn(&[WELL, ENTER, "flex gap-2.5 p-3 text-[13px]"]),
                            if outcome.verdict == Verdict::Blocked {
                                HandIcon { class: "text-muted-foreground mt-0.5 size-4 shrink-0" }
                            }
                            p { class: "min-w-0 break-words text-pretty", {shown_reply_of(&outcome)} }
                        }
                        if outcome.verdict == Verdict::Blocked {
                            p { class: HINT, "A stopped reply is replaced with this safe one." }
                        }
                    }
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
