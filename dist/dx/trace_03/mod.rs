use dioxus::prelude::*;
use ndekoui_dioxus::effect::{on_cleanup, start_interval, use_cleanup_effect};
use ndekoui_dioxus::icons::{Icon, IconProps, PauseIcon, PlayIcon};
use ndekoui_dioxus::{cn, use_id};

use crate::components::recipes::ControlSize;
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::input::Input;
use crate::components::page_moves::reveal_in;

use self::parts::looks::{BAR, CARD};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Level {
    Info,
    Warning,
    Error,
}

struct Template {
    level: Level,
    source: &'static str,
    text: &'static str,
    detail: &'static str,
}

const TEMPLATES: [Template; 8] = [
    Template {
        level: Level::Info,
        source: "shop",
        text: "Order received",
        detail: "customer: Harbor Row Hotel, lines: 3",
    },
    Template {
        level: Level::Info,
        source: "stock",
        text: "Shelf updated",
        detail: "loaf: rye, left: 14",
    },
    Template {
        level: Level::Warning,
        source: "oven",
        text: "Oven two is slow to heat",
        detail: "wanted: 240, now: 212, minutes: 18",
    },
    Template {
        level: Level::Info,
        source: "van",
        text: "Stop reached",
        detail: "stop: Mill Bridge, early by: 4 minutes",
    },
    Template {
        level: Level::Error,
        source: "payment",
        text: "The bank did not answer",
        detail: "attempt: 1 of 2, waited: 300 ms, next try in: 1 s",
    },
    Template {
        level: Level::Info,
        source: "payment",
        text: "Payment accepted",
        detail: "attempt: 2 of 2, amount: $243.20",
    },
    Template {
        level: Level::Info,
        source: "mail",
        text: "Receipt sent",
        detail: "to: one address, size: 14 kB",
    },
    Template {
        level: Level::Warning,
        source: "stock",
        text: "Barley rolls are running low",
        detail: "left: 6, sold per hour: 11",
    },
];

const LEVELS: [Level; 3] = [Level::Info, Level::Warning, Level::Error];

const FIRST_LINES: usize = 14;

const KEPT_LINES: usize = 200;

const NEXT_MS: u64 = 1400;

const FIRST_SECOND: usize = 7 * 3600 + 212;

const LINE: &str = "hover:bg-foreground/[0.03] focus-visible:inset-ring-ring/40 grid w-full cursor-pointer grid-cols-[4.25rem_0.5rem_4rem_1fr] items-center gap-2.5 px-4 py-1 text-left font-mono text-xs outline-none focus-visible:inset-ring-2";

const CHIP: &str = "text-muted-foreground focus-visible:ring-ring/40 aria-pressed:bg-foreground/[0.07] aria-pressed:text-foreground hover:bg-foreground/5 flex h-7 cursor-pointer items-center gap-1.5 rounded-full px-2.5 text-xs outline-none transition-colors duration-150 focus-visible:ring-[3px]";

impl Level {
    fn name(self) -> &'static str {
        match self {
            Level::Info => "Info",
            Level::Warning => "Warning",
            Level::Error => "Error",
        }
    }

    fn dot(self) -> &'static str {
        match self {
            Level::Info => "bg-info size-2 rounded-full",
            Level::Warning => "bg-warning size-2 rounded-full",
            Level::Error => "bg-destructive size-2 rounded-full",
        }
    }

    fn row(self) -> &'static str {
        match self {
            Level::Info => "",
            Level::Warning => "bg-warning/[0.06]",
            Level::Error => "bg-destructive/[0.07]",
        }
    }
}

fn template_of(line: usize) -> &'static Template {
    &TEMPLATES[line * 5 % TEMPLATES.len()]
}

fn clock_of(line: usize) -> String {
    let second = FIRST_SECOND + line * 3 + line % 2;
    let hours = second / 3600 % 24;
    let minutes = second / 60 % 60;
    let seconds = second % 60;
    format!("{hours:02}:{minutes:02}:{seconds:02}")
}

#[derive(Clone, Debug, PartialEq)]
struct Journal {
    cleared: usize,
    count: usize,
    hidden: Vec<Level>,
    query: String,
    is_live: bool,
    open: Option<usize>,
}

impl Journal {
    fn new() -> Self {
        Self {
            cleared: 0,
            count: FIRST_LINES,
            hidden: Vec::new(),
            query: String::new(),
            is_live: true,
            open: None,
        }
    }

    fn accepts(&self, line: usize) -> bool {
        let template = template_of(line);
        if self.hidden.contains(&template.level) {
            return false;
        }
        let query = self.query.trim().to_lowercase();
        let text = format!("{} {}", template.source, template.text).to_lowercase();
        text.contains(&query)
    }

    fn first_kept(&self) -> usize {
        let oldest = self.count.saturating_sub(KEPT_LINES);
        self.cleared.max(oldest)
    }

    fn lines(&self) -> Vec<usize> {
        let lines = self.first_kept()..self.count;
        lines.filter(|line| self.accepts(*line)).collect()
    }

    fn count_of_level(&self, level: Level) -> String {
        let lines = self.first_kept()..self.count;
        let same = lines.filter(|line| template_of(*line).level == level);
        same.count().to_string()
    }

    fn toggle_level(&mut self, level: Level) {
        if self.hidden.contains(&level) {
            self.hidden.retain(|kept| *kept != level);
            return;
        }
        self.hidden.push(level);
    }

    fn toggle_line(&mut self, line: usize) {
        if self.open == Some(line) {
            self.open = None;
            return;
        }
        self.open = Some(line);
        self.is_live = false;
    }

    fn clear(&mut self) {
        self.cleared = self.count;
        self.open = None;
    }

    fn empty_text(&self) -> &'static str {
        if self.first_kept() == self.count {
            return "Cleared. New lines appear here.";
        }
        "No line matches the filters."
    }
}

fn text_class_of(is_open: bool) -> &'static str {
    if is_open {
        return "min-w-0 wrap-break-word";
    }
    "truncate"
}

fn live_text_of(is_live: bool) -> &'static str {
    if is_live {
        return "Pause";
    }
    "Follow"
}

fn live_icon_of(is_live: bool) -> Icon {
    if is_live {
        return PauseIcon;
    }
    PlayIcon
}

fn line_id_of(base: &str, line: usize) -> String {
    format!("{base}-{line}")
}

#[component]
pub fn Trace03() -> Element {
    let mut journal = use_signal(Journal::new);
    let id = use_id();
    let base = use_signal(|| id);
    let is_live = use_memo(move || journal.read().is_live);
    use_cleanup_effect(move || {
        if !*is_live.read() {
            return;
        }
        let add_line = move || {
            journal.write().count += 1;
            let last = journal.peek().lines().last().copied();
            if let Some(line) = last {
                reveal_in(&base.peek(), &line_id_of(&base.peek(), line), 8.0);
            }
        };
        let timer = start_interval(add_line, NEXT_MS);
        on_cleanup(move || timer.clear());
    });
    let toggle_live = move |_: MouseEvent| {
        let was_live = journal.peek().is_live;
        journal.write().is_live = !was_live;
    };
    rsx! {
        section { aria_label: "Log", class: cn(&[CARD, "max-w-4xl"]),
            header { class: BAR,
                div { role: "group", aria_label: "Levels", class: "flex items-center gap-0.5",
                    for level in LEVELS {
                        button {
                            key: "{level:?}",
                            r#type: "button",
                            aria_pressed: (!journal.read().hidden.contains(&level)).to_string(),
                            class: CHIP,
                            onclick: move |_| journal.write().toggle_level(level),
                            span { aria_hidden: "true", class: level.dot() }
                            {level.name()}
                            span { class: "tabular-nums", {journal.read().count_of_level(level)} }
                        }
                    }
                }
                div { class: "min-w-32 flex-1",
                    Input {
                        size: ControlSize::Sm,
                        placeholder: "Search the log",
                        aria_label: "Search the log",
                        value: journal.read().query.clone(),
                        on_value_change: move |next: String| journal.write().query = next,
                    }
                }
                div { class: "flex items-center gap-1",
                    Button {
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::Sm,
                        onclick: move |_| journal.write().clear(),
                        "Clear"
                    }
                    Button {
                        variant: ButtonVariant::Outline,
                        size: ButtonSize::Sm,
                        onclick: toggle_live,
                        for is_on in [*is_live.read()] {
                            span {
                                key: "{is_on}",
                                class: "flex items-center gap-1.5 [&_svg]:size-3.5",
                                {(live_icon_of(is_on))(IconProps::default())}
                                {live_text_of(is_on)}
                            }
                        }
                    }
                }
            }
            div {
                id: base.peek().clone(),
                role: "region",
                aria_label: "Lines",
                tabindex: "0",
                class: "focus-visible:inset-ring-ring/40 h-80 overflow-y-auto overscroll-contain py-2 outline-none focus-visible:inset-ring-2",
                for line in journal.read().lines() {
                    div {
                        key: "{line}",
                        id: line_id_of(&base.peek(), line),
                        class: template_of(line).level.row(),
                        button {
                            r#type: "button",
                            aria_expanded: (journal.read().open == Some(line)).to_string(),
                            class: LINE,
                            onclick: move |_| journal.write().toggle_line(line),
                            span { class: "text-muted-foreground tabular-nums", {clock_of(line)} }
                            span {
                                role: "img",
                                aria_label: template_of(line).level.name(),
                                class: template_of(line).level.dot(),
                            }
                            span { class: "text-muted-foreground truncate",
                                {template_of(line).source}
                            }
                            span { class: text_class_of(journal.read().open == Some(line)),
                                {template_of(line).text}
                            }
                        }
                        if journal.read().open == Some(line) {
                            p {
                                class: "text-muted-foreground px-4 pt-0.5 pb-2 pl-[calc(1rem+4.25rem+1.75rem)] font-mono text-xs wrap-break-word transition-opacity duration-150 starting:opacity-0",
                                {template_of(line).detail}
                            }
                        }
                    }
                }
                if journal.read().lines().is_empty() {
                    p {
                        role: "status",
                        class: "text-muted-foreground flex h-full items-center justify-center text-[13px]",
                        {journal.read().empty_text()}
                    }
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
