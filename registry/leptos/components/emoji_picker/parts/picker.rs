use leptos::ev;
use leptos::html::Div;
use leptos::prelude::*;
use ndekoui_leptos::icons::{
    ClockIcon, CoffeeIcon, HashIcon, Icon, IconProps, LeafIcon, LightbulbIcon, PlaneIcon,
    SearchIcon, SmileIcon, TrophyIcon, UsersIcon,
};
use ndekoui_leptos::use_id;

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

#[derive(Clone, Copy)]
pub struct PickerMemory {
    pub recents: RwSignal<Vec<Emoji>>,
    pub tone: RwSignal<usize>,
}

pub fn use_picker_memory() -> PickerMemory {
    let recents = RwSignal::new(first_recents());
    let tone = RwSignal::new(0_usize);
    PickerMemory { recents, tone }
}

fn icon_view(name: &str) -> impl IntoView + use<> {
    let icon = icon_of(name);
    icon(IconProps::builder().build())
}

fn cell_view(
    emoji: Emoji,
    spot: Spot,
    tone: RwSignal<usize>,
    base: &str,
    active: RwSignal<Spot>,
    pick: Callback<Emoji>,
) -> impl IntoView + use<> {
    let is_active = move || active.get() == spot;
    view! {
        <div
            id=cell_id_of(base, spot)
            role="option"
            aria-selected=move || is_active().to_string()
            aria-label=emoji.name
            data-active=move || present_if(is_active())
            class=CELL
            on:pointerenter=move |_| active.set(spot)
            on:pointerdown=move |event| event.prevent_default()
            on:click=move |_| pick.run(emoji)
        >
            {move || toned(emoji, tone.get())}
        </div>
    }
}

#[component]
pub fn EmojiPicker(memory: PickerMemory, #[prop(into)] on_pick: Callback<String>) -> impl IntoView {
    let base = StoredValue::new(use_id());
    let list_id = format!("{}-list", base.get_value());
    let query = RwSignal::new(String::new());
    let active = RwSignal::new(Spot::default());
    let scrolled = RwSignal::new(0.0_f64);
    let body = NodeRef::<Div>::new();
    let recents = memory.recents;
    let tone = memory.tone;
    let opened_with = recents.get_untracked();
    let sections = Memo::new(move |_| query.with(|query| sections_of(query, &opened_with)));
    let is_empty = move || sections.with(Vec::is_empty);
    let current_name = Memo::new(move |_| {
        let scrolled = scrolled.get();
        sections.with(|sections| {
            let current = section_at(sections, scrolled);
            sections.get(current).map(|section| section.name)
        })
    });
    let shown = move || sections.with(|sections| emoji_at(sections, active.get()));
    let scroll_body = move |top: f64| {
        if let Some(body) = body.get_untracked() {
            body.set_scroll_top(top as i32);
        }
    };
    let pick = Callback::new(move |emoji: Emoji| {
        recents.update(|recents| *recents = remembered(recents, emoji));
        on_pick.run(toned(emoji, tone.get_untracked()));
    });
    let press_key = move |event: ev::KeyboardEvent| {
        let key = event.key();
        let spot = active.get_untracked();
        if key == "Enter" {
            event.prevent_default();
            let chosen = sections.with_untracked(|sections| emoji_at(sections, spot));
            if let Some(emoji) = chosen {
                pick.run(emoji);
            }
            return;
        }
        let next = sections.with_untracked(|sections| moved_spot(sections, spot, &key));
        let Some(next) = next else {
            return;
        };
        event.prevent_default();
        active.set(next);
        let scrolled = scrolled.get_untracked();
        let top = sections.with_untracked(|sections| scroll_for(sections, next, scrolled));
        if let Some(top) = top {
            scroll_body(top);
        }
    };
    let search = move |event: ev::Event| {
        query.set(event_target_value(&event));
        active.set(Spot::default());
        scroll_body(0.0);
    };
    let follow_scroll = move |_: ev::Event| {
        if let Some(body) = body.get_untracked() {
            scrolled.set(f64::from(body.scroll_top()));
        }
    };
    let section_view = move |(place, section): (usize, Section)| {
        let name = section.name;
        let cells = section.emojis.into_iter().enumerate();
        let cells = cells.map(move |(index, emoji)| {
            let spot = Spot {
                section: place,
                index,
            };
            base.with_value(|base| cell_view(emoji, spot, tone, base, active, pick))
        });
        view! {
            <div role="group" aria-label=name>
                <div class=HEADING>{name}</div>
                <div class="grid grid-cols-8">{cells.collect_view()}</div>
            </div>
        }
    };
    let section_views = move || {
        let sections = sections.get().into_iter().enumerate();
        sections.map(section_view).collect_view()
    };
    let tab_view = move |name: &'static str| {
        let top = move || {
            sections.with(|sections| {
                let place = place_of(sections, name)?;
                Some(top_of(sections, place))
            })
        };
        view! {
            <button
                type="button"
                aria-label=name
                aria-pressed=move || (current_name.get() == Some(name)).to_string()
                disabled=move || top().is_none()
                class=TAB
                on:click=move |_| scroll_body(untrack(top).unwrap_or_default())
            >
                {icon_view(name)}
            </button>
        }
    };
    let categories = CATEGORIES.iter().map(|category| category.name);
    let tabs = std::iter::once("Recent").chain(categories).map(tab_view);
    let tones = TONES.into_iter().enumerate().map(|(index, (label, _))| {
        view! {
            <button
                type="button"
                role="radio"
                aria-label=label
                aria-checked=move || (tone.get() == index).to_string()
                class=TONE
                on:click=move |_| tone.set(index)
            >
                {hand_in(index)}
            </button>
        }
    });
    let preview = move || {
        shown().map(|emoji| {
            view! {
                <span class="text-xl leading-none">{toned(emoji, tone.get())}</span>
                <span class="truncate text-xs">{emoji.name}</span>
            }
        })
    };
    view! {
        <div class="flex w-76 max-w-full flex-col">
            <div class=SEARCH>
                <SearchIcon />
                <input
                    type="text"
                    role="combobox"
                    aria-label="Search emoji"
                    aria-expanded="true"
                    aria-controls=list_id.clone()
                    aria-activedescendant=move || {
                        base.with_value(|base| cell_id_of(base, active.get()))
                    }
                    placeholder="Search emoji"
                    autocomplete="off"
                    class=SEARCH_FIELD
                    prop:value=move || query.get()
                    on:keydown=press_key
                    on:input=search
                />
            </div>
            <div
                node_ref=body
                id=list_id
                role="listbox"
                aria-label="Emoji"
                class=BODY
                style=format!("height:{VIEW_PX}px")
                on:scroll=follow_scroll
            >
                {section_views}
                <Show when=is_empty>
                    <p
                        role="status"
                        class="text-muted-foreground px-6 py-20 text-center text-[13px]"
                    >
                        "No emoji goes by that name. Try a feeling or a thing, like happy or cake."
                    </p>
                </Show>
            </div>
            <div
                class="hairline-t border-border flex items-center justify-between px-2 py-1"
                role="group"
                aria-label="Categories"
            >
                {tabs.collect_view()}
            </div>
            <div class=FOOT>
                <span class="flex min-w-0 flex-1 items-center gap-2">{preview}</span>
                <div role="radiogroup" aria-label="Skin tone" class="flex items-center">
                    {tones.collect_view()}
                </div>
            </div>
        </div>
    }
}
