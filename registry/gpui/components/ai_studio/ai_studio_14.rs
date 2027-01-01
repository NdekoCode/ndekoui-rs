use ndekoui_gpui::control;
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::icons::{BanIcon, EyeOffIcon, HandIcon, PlusIcon, RulerIcon, XIcon};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;

use crate::components::lib::words::count_of;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::input::Input;
use crate::components::ui::slider::Slider;
use crate::components::ui::switch::Switch;
use crate::components::ui::textarea::Textarea;

use super::parts::panel::{PanelCard, enter_look, hint_look, well_look};

const START_REPLY: &str = "We guarantee delivery tomorrow. Write to mara@halden.example or call 555 0142 if anything goes wrong.";

fn rule_look() -> Look {
    Look::new().flex().flex_col().gap_2p5().p_3()
}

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

fn line_look_of(is_hit: bool) -> Look {
    if is_hit {
        return Look::new()
            .text_color(theme().warning_foreground)
            .text_xs()
            .line_height(rems(1.0))
            .font_weight(FontWeight::MEDIUM);
    }
    Look::new()
        .text_color(theme().muted_foreground)
        .text_xs()
        .line_height(rems(1.0))
}

fn clean_word_of(text: &str) -> String {
    text.trim().to_lowercase()
}

struct RuleHead {
    key: Key,
    title: String,
    line: String,
    is_hit: bool,
    is_on: bool,
    on_change: EventHandler<bool>,
    children: Vec<AnyElement>,
}

component!(RuleHead);

impl RuleHead {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            title: String::new(),
            line: String::new(),
            is_hit: false,
            is_on: false,
            on_change: Callback::new(|_| {}),
            children: Vec::new(),
        }
    }

    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = title.into();
        self
    }

    pub fn line(mut self, line: impl Into<String>) -> Self {
        self.line = line.into();
        self
    }

    pub fn is_hit(mut self, is_hit: bool) -> Self {
        self.is_hit = is_hit;
        self
    }

    pub fn is_on(mut self, is_on: bool) -> Self {
        self.is_on = is_on;
        self
    }

    pub fn on_change(mut self, on_change: impl Fn(bool) + 'static) -> Self {
        self.on_change = Callback::new(on_change);
        self
    }
}

impl ParentElement for RuleHead {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for RuleHead {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            title,
            line,
            is_hit,
            is_on,
            on_change,
            children,
            ..
        } = self;

        div()
            .look(Look::new().flex().items_start().gap_2p5())
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .mt_0p5()
                            .svg_look(|look| look.size_4()),
                    )
                    .children(children),
            )
            .child(
                div()
                    .look(Look::new().min_w_0().flex_1())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(title.clone()),
                    )
                    .child(div().look(line_look_of(is_hit)).child(line)),
            )
            .child(
                Switch::new()
                    .checked(is_on)
                    .aria_label(title)
                    .on_checked_change(move |event| on_change.call(event)),
            )
    }
}

pub struct AiStudio14 {
    key: Key,
}

component!(AiStudio14);
ndekoui_gpui::default_new!(AiStudio14);

#[allow(dead_code)]
impl AiStudio14 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for AiStudio14 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let rules = use_signal(window, cx, starting_rules);
        let reply = use_signal(window, cx, || START_REPLY.to_string());
        let draft = use_signal(window, cx, String::new);
        let current = rules();
        let outcome = outcome_of(&current, &reply.read());
        let add_word = {
            let draft = draft.clone();
            let rules = rules.clone();
            move |_: FormEvent| {
                prevent_default();
                let word = clean_word_of(&draft.peek());
                let is_known = rules.peek().words.contains(&word);
                if word.is_empty() || is_known {
                    return;
                }
                rules.write().words.push(word);
                draft.set(String::new());
            }
        };

        PanelCard::new()
            .look(Look::new().max_w(rems(56.0)))
            .title("Guardrails")
            .hint("Rules that read each reply before it leaves.")
            .child(
                div()
                    .look(Look::new().grid().gap_4().md(|look| look.grid_cols(2)))
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().gap_2())
                            .child(
                                div()
                                    .look(cn([well_look(), rule_look()]))
                                    .child(
                                        RuleHead::new()
                                            .title("Words that stop a reply")
                                            .line(words_line_of(&outcome, current.blocks_words))
                                            .is_hit(outcome.found.is_some())
                                            .is_on(current.blocks_words)
                                            .on_change({
                                                let rules = rules.clone();
                                                move |next: bool| rules.write().blocks_words = next
                                            })
                                            .child(BanIcon::new()),
                                    )
                                    .child(
                                        div()
                                            .look(Look::new().flex().flex_wrap().gap_1p5())
                                            .children(current.words.iter().cloned().map(|word| {
                                                Badge::new()
                                                    .key(word.clone())
                                                    .look(
                                                        Look::new()
                                                            .bg(theme().card)
                                                            .h_auto()
                                                            .min_h_6()
                                                            .flex_shrink_1()
                                                            .gap_1()
                                                            .pr_0p5()
                                                            .whitespace_normal(),
                                                    )
                                                    .variant(BadgeVariant::Outline)
                                                    .child(word.clone())
                                                    .child(
                                                        Button::new()
                                                            .look(Look::new().size_5())
                                                            .size(ButtonSize::IconSm)
                                                            .variant(ButtonVariant::Ghost)
                                                            .aria_label(format!("Remove {word}"))
                                                            .on_click({
                                                                let word = word.clone();
                                                                {
                                                                    let rules = rules.clone();
                                                                    move |_| {
                                                                        rules.write().words.retain(
                                                                            |kept| *kept != word,
                                                                        )
                                                                    }
                                                                }
                                                            })
                                                            .child(XIcon::new()),
                                                    )
                                            })),
                                    )
                                    .child(control::form(
                                        add_word,
                                        div()
                                            .look(Look::new().flex().gap_1p5())
                                            .child(
                                                Input::new()
                                                    .look(Look::new().bg(theme().card))
                                                    .value(draft())
                                                    .aria_label("New word to stop")
                                                    .placeholder("Add a word")
                                                    .on_value_change(move |next: String| {
                                                        draft.set(next)
                                                    }),
                                            )
                                            .child(
                                                Button::new()
                                                    .r#type("submit")
                                                    .size(ButtonSize::Icon)
                                                    .variant(ButtonVariant::Outline)
                                                    .aria_label("Add the word")
                                                    .child(PlusIcon::new()),
                                            ),
                                    )),
                            )
                            .child(
                                div().look(cn([well_look(), rule_look()])).child(
                                    RuleHead::new()
                                        .title("Hide emails and numbers")
                                        .line(contacts_line_of(&outcome, current.hides_contacts))
                                        .is_hit(outcome.hidden > 0)
                                        .is_on(current.hides_contacts)
                                        .on_change({
                                            let rules = rules.clone();
                                            move |next: bool| rules.write().hides_contacts = next
                                        })
                                        .child(EyeOffIcon::new()),
                                ),
                            )
                            .child(
                                div()
                                    .look(cn([well_look(), rule_look()]))
                                    .child(
                                        RuleHead::new()
                                            .title(format!(
                                                "Longest reply, {} words",
                                                current.longest
                                            ))
                                            .line(length_line_of(&outcome, current.limits_length))
                                            .is_hit(outcome.is_cut)
                                            .is_on(current.limits_length)
                                            .on_change({
                                                let rules = rules.clone();
                                                move |next: bool| rules.write().limits_length = next
                                            })
                                            .child(RulerIcon::new()),
                                    )
                                    .child(
                                        Slider::new()
                                            .value(vec![current.longest as f64])
                                            .min(5.0)
                                            .max(60.0)
                                            .step(5.0)
                                            .disabled(!current.limits_length)
                                            .thumb_labels(vec![
                                                "Longest reply in words".to_string(),
                                            ])
                                            .on_value_change(move |next: Vec<f64>| {
                                                rules.write().longest = next[0] as usize;
                                            }),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().min_w_0().flex_col().gap_3())
                            .child(
                                div()
                                    .look(Look::new().flex().flex_col().gap_1p5())
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_size(px(13.0))
                                                    .font_weight(FontWeight::MEDIUM),
                                            )
                                            .child("Try a reply"),
                                    )
                                    .child(
                                        Textarea::new()
                                            .look(Look::new().min_h(rems(7.0)))
                                            .value(reply())
                                            .aria_label("Reply to test")
                                            .placeholder("Paste a reply of the model")
                                            .on_value_change(move |next: String| reply.set(next)),
                                    ),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().flex_col().gap_2())
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .flex()
                                                    .items_center()
                                                    .justify_between()
                                                    .gap_2(),
                                            )
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .text_size(px(13.0))
                                                            .font_weight(FontWeight::MEDIUM),
                                                    )
                                                    .child("What the customer gets"),
                                            )
                                            .child(
                                                Badge::new()
                                                    .variant(verdict_variant_of(outcome.verdict))
                                                    .child(verdict_label_of(outcome.verdict)),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .id(verdict_label_of(outcome.verdict))
                                            .look(cn([
                                                well_look(),
                                                enter_look(),
                                                Look::new()
                                                    .flex()
                                                    .gap_2p5()
                                                    .p_3()
                                                    .text_size(px(13.0)),
                                            ]))
                                            .when(outcome.verdict == Verdict::Blocked, |parent| {
                                                parent.child(
                                                    HandIcon::new().look(
                                                        Look::new()
                                                            .text_color(theme().muted_foreground)
                                                            .mt_0p5()
                                                            .size_4()
                                                            .flex_shrink_0(),
                                                    ),
                                                )
                                            })
                                            .child(
                                                div()
                                                    .look(Look::new().min_w_0())
                                                    .child(shown_reply_of(&outcome)),
                                            ),
                                    )
                                    .when(outcome.verdict == Verdict::Blocked, |parent| {
                                        parent.child(div().look(hint_look()).child(
                                            "A stopped reply is replaced with this safe one.",
                                        ))
                                    }),
                            ),
                    ),
            )
    }
}
