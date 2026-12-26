use leptos::ev;
use leptos::prelude::*;

use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{BanIcon, EyeOffIcon, HandIcon, PlusIcon, RulerIcon, XIcon};

use crate::components::lib::words::count_of;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::input::Input;
use crate::components::ui::slider::Slider;
use crate::components::ui::switch::Switch;
use crate::components::ui::textarea::Textarea;

use super::parts::panel::{ENTER, HINT, PanelCard, WELL};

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
    #[prop(into)] title: Signal<String>,
    line: Signal<String>,
    is_hit: Signal<bool>,
    is_on: Signal<bool>,
    #[prop(into)] on_change: Callback<bool>,
    children: Children,
) -> impl IntoView {
    view! {
        <div class="flex items-start gap-2.5">
            <span class="text-muted-foreground mt-0.5 [&_svg]:size-4">{children()}</span>
            <div class="min-w-0 flex-1">
                <p class="text-[13px] font-medium">{move || title.get()}</p>
                <p class=move || line_class_of(is_hit.get())>{move || line.get()}</p>
            </div>
            <Switch
                checked=is_on
                attr:aria-label=move || title.get()
                on_checked_change=on_change
            />
        </div>
    }
}

#[component]
fn WordChip(word: String, rules: RwSignal<Rules>) -> impl IntoView {
    let label = format!("Remove {word}");
    let shown = word.clone();
    let remove = move |_: ev::MouseEvent| {
        rules.update(|current| current.words.retain(|kept| *kept != word));
    };
    view! {
        <Badge variant=BadgeVariant::Outline class="bg-card h-auto min-h-6 shrink gap-1 pe-0.5 wrap-anywhere whitespace-normal">
            {shown}
            <Button
                size=ButtonSize::IconSm
                variant=ButtonVariant::Ghost
                class="size-5 [&_svg]:size-3"
                attr:aria-label=label
                on_click=remove
            >
                <XIcon />
            </Button>
        </Badge>
    }
}

#[component]
pub fn AiStudio14() -> impl IntoView {
    let rules = RwSignal::new(starting_rules());
    let reply = RwSignal::new(START_REPLY.to_string());
    let draft = RwSignal::new(String::new());
    let outcome =
        Memo::new(move |_| rules.with(|current| reply.with(|text| outcome_of(current, text))));
    let add_word = move |event: ev::SubmitEvent| {
        event.prevent_default();
        let word = draft.with_untracked(|text| clean_word_of(text));
        let is_known = rules.with_untracked(|current| current.words.contains(&word));
        if word.is_empty() || is_known {
            return;
        }
        rules.update(|current| current.words.push(word));
        draft.set(String::new());
    };
    let blocks_words = Signal::derive(move || rules.with(|current| current.blocks_words));
    let hides_contacts = Signal::derive(move || rules.with(|current| current.hides_contacts));
    let limits_length = Signal::derive(move || rules.with(|current| current.limits_length));
    let longest = move || rules.with(|current| current.longest);
    let words_line =
        Signal::derive(move || outcome.with(|current| words_line_of(current, blocks_words.get())));
    let contacts_line = Signal::derive(move || {
        outcome.with(|current| contacts_line_of(current, hides_contacts.get()))
    });
    let length_line = Signal::derive(move || {
        outcome.with(|current| length_line_of(current, limits_length.get()))
    });
    let has_word = Signal::derive(move || outcome.with(|current| current.found.is_some()));
    let has_contact = Signal::derive(move || outcome.with(|current| current.hidden > 0));
    let is_cut = Signal::derive(move || outcome.with(|current| current.is_cut));
    let length_title = Signal::derive(move || format!("Longest reply, {} words", longest()));
    let has_no_limit = Signal::derive(move || !limits_length.get());
    let longest_value = Signal::derive(move || vec![longest() as f64]);
    let change_words = move |next: bool| rules.update(|current| current.blocks_words = next);
    let change_contacts = move |next: bool| rules.update(|current| current.hides_contacts = next);
    let change_limit = move |next: bool| rules.update(|current| current.limits_length = next);
    let change_longest =
        move |next: Vec<f64>| rules.update(|current| current.longest = next[0] as usize);
    let change_draft = move |next: String| draft.set(next);
    let change_reply = move |next: String| reply.set(next);
    let verdict = Memo::new(move |_| outcome.with(|current| current.verdict));
    let variant = Signal::derive(move || verdict_variant_of(verdict.get()));
    let is_blocked = move || verdict.get() == Verdict::Blocked;

    view! {
        <PanelCard
            class="max-w-4xl"
            title="Guardrails"
            hint="Rules that read each reply before it leaves."
        >
            <div class="grid gap-4 md:grid-cols-2">
                <div class="flex flex-col gap-2">
                    <div class=cn(&[WELL, RULE])>
                        <RuleHead
                            title="Words that stop a reply"
                            line=words_line
                            is_hit=has_word
                            is_on=blocks_words
                            on_change=change_words
                        >
                            <BanIcon />
                        </RuleHead>
                        <div class="flex flex-wrap gap-1.5">
                            <For
                                each=move || rules.with(|current| current.words.clone())
                                key=|word| word.clone()
                                let:word
                            >
                                <WordChip word=word rules=rules />
                            </For>
                        </div>
                        <form class="flex gap-1.5" on:submit=add_word>
                            <Input
                                value=draft
                                class="bg-card"
                                attr:aria-label="New word to stop"
                                attr:placeholder="Add a word"
                                on_value_change=change_draft
                            />
                            <Button
                                r#type="submit"
                                size=ButtonSize::Icon
                                variant=ButtonVariant::Outline
                                attr:aria-label="Add the word"
                            >
                                <PlusIcon />
                            </Button>
                        </form>
                    </div>
                    <div class=cn(&[WELL, RULE])>
                        <RuleHead
                            title="Hide emails and numbers"
                            line=contacts_line
                            is_hit=has_contact
                            is_on=hides_contacts
                            on_change=change_contacts
                        >
                            <EyeOffIcon />
                        </RuleHead>
                    </div>
                    <div class=cn(&[WELL, RULE])>
                        <RuleHead
                            title=length_title
                            line=length_line
                            is_hit=is_cut
                            is_on=limits_length
                            on_change=change_limit
                        >
                            <RulerIcon />
                        </RuleHead>
                        <Slider
                            value=longest_value
                            min=5.0
                            max=60.0
                            step=5.0
                            disabled=has_no_limit
                            thumb_labels=vec!["Longest reply in words".to_string()]
                            on_value_change=change_longest
                        />
                    </div>
                </div>
                <div class="flex min-w-0 flex-col gap-3">
                    <div class="flex flex-col gap-1.5">
                        <span class="text-[13px] font-medium">"Try a reply"</span>
                        <Textarea
                            value=reply
                            class="min-h-28"
                            attr:aria-label="Reply to test"
                            attr:placeholder="Paste a reply of the model"
                            on_value_change=change_reply
                        />
                    </div>
                    <div aria-live="polite" class="flex flex-col gap-2">
                        <div class="flex items-center justify-between gap-2">
                            <span class="text-[13px] font-medium">"What the customer gets"</span>
                            <Badge variant=variant>
                                {move || verdict_label_of(verdict.get())}
                            </Badge>
                        </div>
                        <div class=cn(&[WELL, ENTER, "flex gap-2.5 p-3 text-[13px]"])>
                            <Show when=is_blocked>
                                <HandIcon class="text-muted-foreground mt-0.5 size-4 shrink-0" />
                            </Show>
                            <p class="min-w-0 break-words text-pretty">
                                {move || outcome.with(shown_reply_of)}
                            </p>
                        </div>
                        <Show when=is_blocked>
                            <p class=HINT>"A stopped reply is replaced with this safe one."</p>
                        </Show>
                    </div>
                </div>
            </div>
        </PanelCard>
    }
}
