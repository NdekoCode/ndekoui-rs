use dioxus::prelude::*;
use ndekoui_dioxus::icons::PlusIcon;

use crate::components::words::count_of;
use crate::components::animated_size::AnimatedSize;

use self::parts::emojis::name_of;
use self::parts::picker::{EmojiPicker, use_picker_memory};

struct Quick {
    glyph: &'static str,
    word: &'static str,
    count: usize,
}

const QUICK: [Quick; 5] = [
    Quick {
        glyph: "👍",
        word: "Like",
        count: 8,
    },
    Quick {
        glyph: "👏",
        word: "Bravo",
        count: 5,
    },
    Quick {
        glyph: "💡",
        word: "Clever",
        count: 3,
    },
    Quick {
        glyph: "😂",
        word: "Funny",
        count: 1,
    },
    Quick {
        glyph: "😢",
        word: "Sad",
        count: 0,
    },
];

const CARD: &str = "bg-card hairline-ring ring-border flex flex-col gap-3 rounded-xl p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const BAR: &str = "surface-raised w-fit max-w-full rounded-[22px]";

const CHOICE: &str = "group/choice focus-visible:ring-ring/40 aria-pressed:bg-primary/12 relative flex size-9 cursor-pointer items-center justify-center rounded-full text-[22px] leading-none outline-none focus-visible:ring-[3px]";

const GLYPH: &str = "transition-transform duration-200 ease-(--ease-out-strong) group-hover/choice:-translate-y-1 group-hover/choice:scale-125 group-focus-visible/choice:-translate-y-1 group-focus-visible/choice:scale-125 group-active/choice:scale-100 motion-reduce:transform-none motion-reduce:transition-none";

const WORD: &str = "bg-foreground text-background pointer-events-none absolute -top-7 rounded-md px-1.5 py-0.5 text-[11px] leading-4 font-medium opacity-0 transition-opacity duration-150 group-hover/choice:opacity-100 group-focus-visible/choice:opacity-100";

const MORE: &str = "text-muted-foreground hover:bg-foreground/5 hover:text-foreground focus-visible:ring-ring/40 flex size-9 cursor-pointer items-center justify-center rounded-full outline-none transition-[background-color,color,rotate] duration-200 focus-visible:ring-[3px] aria-expanded:rotate-45 motion-reduce:transition-colors [&_svg]:size-4";

fn total_of(chosen: Option<&str>) -> usize {
    let others: usize = QUICK.iter().map(|quick| quick.count).sum();
    others + usize::from(chosen.is_some())
}

fn summary_of(chosen: Option<&str>) -> String {
    let total = count_of(total_of(chosen), "reaction", None);
    let Some(glyph) = chosen else {
        return total;
    };
    format!("{total}, yours is {}", name_of(glyph))
}

fn shown_glyphs(chosen: Option<&str>) -> Vec<String> {
    let mut quick: Vec<&Quick> = QUICK.iter().filter(|quick| quick.count > 0).collect();
    quick.sort_by_key(|quick| std::cmp::Reverse(quick.count));
    let mut glyphs: Vec<String> = quick.iter().map(|quick| quick.glyph.to_string()).collect();
    glyphs.truncate(3);
    let Some(chosen) = chosen else {
        return glyphs;
    };
    glyphs.retain(|glyph| glyph != chosen);
    glyphs.truncate(2);
    glyphs.insert(0, chosen.to_string());
    glyphs
}

fn next_choice_of(chosen: Option<&str>, glyph: &str) -> Option<String> {
    let is_same = chosen == Some(glyph);
    (!is_same).then(|| glyph.to_string())
}

#[component]
pub fn EmojiPicker02() -> Element {
    let memory = use_picker_memory();
    let mut chosen = use_signal(|| None::<String>);
    let mut is_open = use_signal(|| false);
    let current = chosen();
    let current = current.as_deref();
    let mut choose = move |glyph: &str| {
        let next = next_choice_of(chosen.peek().as_deref(), glyph);
        chosen.set(next);
        is_open.set(false);
    };
    rsx! {
        section { aria_label: "Post with reactions", class: "flex w-full max-w-md flex-col gap-2",
            div { class: CARD,
                h3 { class: "text-sm font-medium", "The night shift now ends at five" }
                p { class: "text-muted-foreground text-[13px] text-pretty",
                    "Proofing moved to the cold room, so the first loaves go in an hour later. Thank you to everyone who tried it last week."
                }
                div { class: "flex items-center gap-2",
                    span { aria_hidden: "true", class: "flex items-center gap-0.5 text-base leading-none",
                        for glyph in shown_glyphs(current) {
                            span { key: "{glyph}", class: "transition-[opacity,scale] duration-200 starting:scale-60 starting:opacity-0", "{glyph}" }
                        }
                    }
                    p { role: "status", class: "text-muted-foreground text-xs tabular-nums", {summary_of(current)} }
                }
            }
            div { class: BAR,
                AnimatedSize {
                    div { role: "group", aria_label: "React", class: "flex w-fit items-center gap-0.5 p-1",
                        for quick in QUICK.iter() {
                            button {
                                key: "{quick.glyph}",
                                r#type: "button",
                                aria_label: quick.word,
                                aria_pressed: "{current == Some(quick.glyph)}",
                                class: CHOICE,
                                onclick: move |_| choose(quick.glyph),
                                span { class: GLYPH, "{quick.glyph}" }
                                span { aria_hidden: "true", class: WORD, "{quick.word}" }
                            }
                        }
                        button {
                            r#type: "button",
                            aria_label: "Every emoji",
                            aria_expanded: "{is_open()}",
                            class: MORE,
                            onclick: move |_| is_open.toggle(),
                            PlusIcon {}
                        }
                    }
                    if is_open() {
                        div { class: "hairline-t border-border transition-opacity duration-200 starting:opacity-0",
                            EmojiPicker { memory, on_pick: move |glyph: String| choose(&glyph) }
                        }
                    }
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
