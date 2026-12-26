use std::rc::Rc;

use dioxus::html::ScrollBehavior;
use dioxus::html::geometry::PixelsVector2D;
use dioxus::prelude::*;
use ndekoui_dioxus::icons::{
    ClockIcon, CoffeeIcon, HashIcon, Icon, IconProps, LeafIcon, LightbulbIcon, PlaneIcon,
    SearchIcon, SmileIcon, TrophyIcon, UsersIcon,
};
use ndekoui_dioxus::use_id;

use super::emojis::{
    CATEGORIES, Emoji, Section, Spot, TONES, VIEW_PX, emoji_at, emoji_of, moved_spot, remembered,
    scroll_for, section_at, sections_of, toned, top_of,
};

const SEARCH: &str = "hairline-b border-border flex h-10 items-center gap-2 px-3 [&_svg]:text-muted-foreground [&_svg]:size-4 [&_svg]:shrink-0";

const SEARCH_FIELD: &str = "placeholder:text-muted-foreground/75 h-full min-w-0 flex-1 bg-transparent text-base outline-none md:text-[13px]";

const BODY: &str = "relative overflow-y-auto overscroll-contain px-2";

const HEADING: &str = "bg-popover text-muted-foreground sticky top-0 z-10 flex h-7 items-center px-1 text-xs font-medium";

const CELL: &str = "data-active:bg-foreground/[0.08] flex size-9 cursor-pointer items-center justify-center rounded-md text-[22px] leading-none transition-transform duration-150 select-none active:scale-90 motion-reduce:transition-none";

const TAB: &str = "text-muted-foreground hover:text-foreground focus-visible:ring-ring/40 aria-pressed:text-primary-ink aria-pressed:bg-primary/10 flex size-8 cursor-pointer items-center justify-center rounded-full outline-none transition-colors duration-150 focus-visible:ring-[3px] disabled:pointer-events-none disabled:opacity-40 [&_svg]:size-4";

const TONE: &str = "focus-visible:ring-ring/40 aria-checked:bg-foreground/[0.08] hover:bg-foreground/5 flex size-7 cursor-pointer items-center justify-center rounded-full text-base leading-none outline-none focus-visible:ring-[3px]";

const FOOT: &str = "hairline-t border-border flex h-11 items-center gap-2 px-3";

pub fn first_recents() -> Vec<Emoji> {
    let glyphs = ["🎉", "👍", "🚀", "👀"];
    glyphs.into_iter().filter_map(emoji_of).collect()
}

fn icon_of(name: &str) -> Icon {
    match name {
        "Recent" => ClockIcon,
        "Smileys" => SmileIcon,
        "People" => UsersIcon,
        "Nature" => LeafIcon,
        "Food" => CoffeeIcon,
        "Activities" => TrophyIcon,
        "Travel" => PlaneIcon,
        "Objects" => LightbulbIcon,
        _ => HashIcon,
    }
}

fn cell_id_of(base: &str, spot: Spot) -> String {
    format!("{base}-{}-{}", spot.section, spot.index)
}

fn place_of(sections: &[Section], name: &str) -> Option<usize> {
    sections.iter().position(|section| section.name == name)
}

fn hand_in(tone: usize) -> String {
    let hand = emoji_of("✋");
    hand.map(|hand| toned(hand, tone)).unwrap_or_default()
}

fn present_if(is_present: bool) -> Option<&'static str> {
    is_present.then_some("")
}

#[derive(Clone, Copy, PartialEq)]
pub struct PickerMemory {
    pub recents: Signal<Vec<Emoji>>,
    pub tone: Signal<usize>,
}

pub fn use_picker_memory() -> PickerMemory {
    let recents = use_signal(first_recents);
    let tone = use_signal(|| 0_usize);
    PickerMemory { recents, tone }
}

fn icon_view(name: &str) -> Element {
    let icon = icon_of(name);
    icon(IconProps::default())
}

fn cell_view(
    emoji: Emoji,
    spot: Spot,
    tone: usize,
    base: &str,
    mut active: Signal<Spot>,
    pick: Callback<Emoji>,
) -> Element {
    let is_active = active() == spot;
    rsx! {
        div {
            key: "{spot.index}",
            id: cell_id_of(base, spot),
            role: "option",
            aria_selected: "{is_active}",
            aria_label: emoji.name,
            "data-active": present_if(is_active),
            class: CELL,
            onpointerenter: move |_| active.set(spot),
            onpointerdown: move |event: PointerEvent| event.prevent_default(),
            onclick: move |_| pick.call(emoji),
            {toned(emoji, tone)}
        }
    }
}

#[component]
pub fn EmojiPicker(memory: PickerMemory, on_pick: EventHandler<String>) -> Element {
    let base = use_id();
    let mut query = use_signal(String::new);
    let mut active = use_signal(Spot::default);
    let mut scrolled = use_signal(|| 0.0_f64);
    let mut body = use_signal(|| None::<Rc<MountedData>>);
    let mut recents = memory.recents;
    let mut tone = memory.tone;
    let opened_with = use_hook(|| recents.peek().clone());
    let sections = sections_of(&query.read(), &opened_with);
    let is_empty = sections.is_empty();
    let current = section_at(&sections, scrolled());
    let current_name = sections.get(current).map(|section| section.name);
    let shown = emoji_at(&sections, active());
    let scroll_body = move |top: f64| {
        let mounted = body.peek().clone();
        spawn(async move {
            if let Some(mounted) = mounted {
                let target = PixelsVector2D::new(0.0, top);
                let _ = mounted.scroll(target, ScrollBehavior::Instant).await;
            }
        });
    };
    let pick = use_callback(move |emoji: Emoji| {
        let next = remembered(&recents.peek(), emoji);
        recents.set(next);
        on_pick.call(toned(emoji, *tone.peek()));
    });
    let key_sections = sections.clone();
    let press_key = move |event: KeyboardEvent| {
        let key = event.key().to_string();
        if key == "Enter" {
            event.prevent_default();
            if let Some(emoji) = emoji_at(&key_sections, *active.peek()) {
                pick.call(emoji);
            }
            return;
        }
        let Some(next) = moved_spot(&key_sections, *active.peek(), &key) else {
            return;
        };
        event.prevent_default();
        active.set(next);
        if let Some(top) = scroll_for(&key_sections, next, *scrolled.peek()) {
            scroll_body(top);
        }
    };
    let tab_places = CATEGORIES.iter().map(|category| category.name);
    let tabs = std::iter::once("Recent").chain(tab_places).map(|name| {
        let place = place_of(&sections, name);
        let top = place.map(|place| top_of(&sections, place));
        (name, top)
    });
    let tabs: Vec<(&'static str, Option<f64>)> = tabs.collect();
    rsx! {
        div { class: "flex w-76 max-w-full flex-col",
            div { class: SEARCH,
                SearchIcon {}
                input {
                    r#type: "text",
                    role: "combobox",
                    aria_label: "Search emoji",
                    aria_expanded: "true",
                    aria_controls: "{base}-list",
                    aria_activedescendant: cell_id_of(&base, active()),
                    placeholder: "Search emoji",
                    autocomplete: "off",
                    class: SEARCH_FIELD,
                    value: query(),
                    onkeydown: press_key,
                    oninput: move |event: FormEvent| {
                        query.set(event.value());
                        active.set(Spot::default());
                        scroll_body(0.0);
                    },
                }
            }
            div {
                id: "{base}-list",
                role: "listbox",
                aria_label: "Emoji",
                class: BODY,
                style: "height:{VIEW_PX}px",
                onmounted: move |event: MountedEvent| body.set(Some(event.data())),
                onscroll: move |event: ScrollEvent| scrolled.set(event.scroll_top()),
                for (place, section) in sections.iter().enumerate() {
                    div { key: "{section.name}", role: "group", aria_label: section.name,
                        div { class: HEADING, "{section.name}" }
                        div { class: "grid grid-cols-8",
                            {section.emojis.iter().enumerate().map(|(index, emoji)| {
                                let spot = Spot { section: place, index };
                                cell_view(*emoji, spot, tone(), &base, active, pick)
                            })}
                        }
                    }
                }
                if is_empty {
                    p { role: "status", class: "text-muted-foreground px-6 py-20 text-center text-[13px]",
                        "No emoji goes by that name. Try a feeling or a thing, like happy or cake."
                    }
                }
            }
            div { class: "hairline-t border-border flex items-center justify-between px-2 py-1", role: "group", aria_label: "Categories",
                for (name, top) in tabs {
                    button {
                        key: "{name}",
                        r#type: "button",
                        aria_label: name,
                        aria_pressed: "{current_name == Some(name)}",
                        disabled: top.is_none(),
                        class: TAB,
                        onclick: move |_| scroll_body(top.unwrap_or_default()),
                        {icon_view(name)}
                    }
                }
            }
            div { class: FOOT,
                if let Some(emoji) = shown {
                    span { class: "text-xl leading-none", {toned(emoji, tone())} }
                    span { class: "min-w-0 flex-1 truncate text-xs", "{emoji.name}" }
                } else {
                    span { class: "flex-1" }
                }
                div { role: "radiogroup", aria_label: "Skin tone", class: "flex items-center",
                    for (index, (label, _)) in TONES.into_iter().enumerate() {
                        button {
                            key: "{label}",
                            r#type: "button",
                            role: "radio",
                            aria_label: label,
                            aria_checked: "{tone() == index}",
                            class: TONE,
                            onclick: move |_| tone.set(index),
                            {hand_in(index)}
                        }
                    }
                }
            }
        }
    }
}
