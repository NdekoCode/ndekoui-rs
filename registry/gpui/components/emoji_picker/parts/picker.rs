use gpui::{FocusHandle, KeyDownEvent, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::html::{PointerEvent, ScrollEvent};
use ndekoui_gpui::icons::{
    ClockIcon, CoffeeIcon, HashIcon, Icon, LeafIcon, LightbulbIcon, PlaneIcon, SearchIcon,
    SmileIcon, TrophyIcon, UsersIcon,
};
use ndekoui_gpui::page::{PixelsVector2D, ScrollBehavior};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;
use ndekoui_gpui::{html, page};

use super::emojis::{
    CATEGORIES, Emoji, Section, Spot, TONES, VIEW_PX, emoji_at, emoji_of, moved_spot, remembered,
    scroll_for, section_at, sections_of, toned, top_of,
};

fn search_look() -> Look {
    Look::new()
        .hairline_b()
        .border_color(theme().border)
        .flex()
        .h_10()
        .items_center()
        .gap_2()
        .px_3()
        .svg_look(|look| {
            look.text_color(theme().muted_foreground)
                .size_4()
                .flex_shrink_0()
        })
}

fn search_field_look() -> Look {
    Look::new()
        .h_full()
        .min_w_0()
        .flex_1()
        .bg(transparent_black())
        .text_base()
        .line_height(rems(1.5))
        .placeholder(|look| look.text_color(theme().muted_foreground.opacity(0.75)))
        .md(|look| look.text_size(px(13.0)))
}

fn body_look() -> Look {
    Look::new().relative().overflow_y_scroll().px_2()
}

fn heading_look() -> Look {
    Look::new()
        .bg(theme().popover)
        .text_color(theme().muted_foreground)
        .sticky()
        .top_0()
        .z(10)
        .flex()
        .h_7()
        .items_center()
        .px_1()
        .text_xs()
        .line_height(rems(1.0))
        .font_weight(FontWeight::MEDIUM)
}

fn cell_look() -> Look {
    Look::new()
        .flex()
        .size_9()
        .cursor_pointer()
        .items_center()
        .justify_center()
        .rounded(theme().radius_md)
        .text_size(px(22.0))
        .line_height(relative(1.0))
        .transition(Moves::MOVE, 150, Curve::Default)
        .select_none()
        .active(|look| look.scale(0.9))
        .when_data("active", |look| look.bg(theme().foreground.opacity(0.08)))
        .motion_reduce(|look| look.no_transition())
}

fn tab_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .flex()
        .size_8()
        .cursor_pointer()
        .items_center()
        .justify_center()
        .rounded_full()
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| look.text_color(theme().foreground))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.4)))
        .disabled(|look| look.pointer_events_none().opacity(0.4))
        .when_data("aria-pressed", |look| {
            look.text_color(theme().primary_ink)
                .bg(theme().primary.opacity(0.1))
        })
        .svg_look(|look| look.size_4())
}

fn tone_look() -> Look {
    Look::new()
        .flex()
        .size_7()
        .cursor_pointer()
        .items_center()
        .justify_center()
        .rounded_full()
        .text_base()
        .line_height(relative(1.0))
        .hover(|look| look.bg(theme().foreground.opacity(0.05)))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.4)))
        .when_data("aria-checked", |look| {
            look.bg(theme().foreground.opacity(0.08))
        })
}

fn foot_look() -> Look {
    Look::new()
        .hairline_t()
        .border_color(theme().border)
        .flex()
        .h_11()
        .items_center()
        .gap_2()
        .px_3()
}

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

#[track_caller]
pub fn use_picker_memory(window: &mut Window, cx: &mut App) -> PickerMemory {
    let recents = use_signal(window, cx, first_recents);
    let tone = use_signal(window, cx, || 0_usize);
    PickerMemory { recents, tone }
}

fn icon_view(name: &str) -> AnyElement {
    let icon = icon_of(name);
    icon.draw().into_any_element()
}

fn cell_view(
    emoji: Emoji,
    spot: Spot,
    tone: usize,
    base: &str,
    active: Signal<Spot>,
    pick: Callback<Emoji>,
) -> AnyElement {
    let is_active = active() == spot;
    html::tag()
        .key(spot.index)
        .look(cell_look())
        .id(cell_id_of(base, spot))
        .role(Role::ListBoxOption)
        .aria_selected(is_active)
        .aria_label(emoji.name)
        .data("active", present_if(is_active).is_some())
        .data("active=false", !present_if(is_active).is_some())
        .data("active=true", present_if(is_active).is_some())
        .on_pointer_enter(move |_| active.set(spot))
        .on_pointer_down(move |_: PointerEvent| prevent_default())
        .on_click({
            let emoji = emoji.clone();
            move |_| pick.call(emoji)
        })
        .child(toned(emoji, tone))
        .into_any_element()
}

pub struct EmojiPicker {
    key: Key,
    memory: PickerMemory,
    on_pick: EventHandler<String>,
}

component!(EmojiPicker);

#[allow(dead_code)]
impl EmojiPicker {
    #[track_caller]
    pub fn new(memory: PickerMemory) -> Self {
        Self {
            key: Key::here(),
            memory,
            on_pick: Callback::new(|_| {}),
        }
    }

    pub fn on_pick(mut self, on_pick: impl Fn(String) + 'static) -> Self {
        self.on_pick = Callback::new(on_pick);
        self
    }
}

impl RenderOnce for EmojiPicker {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            memory, on_pick, ..
        } = self;

        let base = use_id(window, cx);
        let query = use_signal(window, cx, String::new);
        let active = use_signal(window, cx, Spot::default);
        let scrolled = use_signal(window, cx, || 0.0_f64);
        let body = use_signal(window, cx, || None::<FocusHandle>);
        let recents = memory.recents;
        let tone = memory.tone;
        let opened_with = use_hook(window, cx, || recents.peek().clone());
        let sections = sections_of(&query.read(), &opened_with);
        let is_empty = sections.is_empty();
        let current = section_at(&sections, scrolled());
        let current_name = sections.get(current).map(|section| section.name);
        let shown = emoji_at(&sections, active());
        let scroll_body = {
            let body = body.clone();
            move |top: f64| {
                let mounted = body.peek().clone();
                spawn(async move {
                    if let Some(mounted) = mounted {
                        let target = PixelsVector2D::new(0.0, top);
                        let _ = page::scroll_node(&mounted, target, ScrollBehavior::Instant);
                    }
                });
            }
        };
        let pick = use_callback(window, cx, {
            let tone = tone.clone();
            move |emoji: Emoji| {
                let next = remembered(&recents.peek(), emoji);
                recents.set(next);
                on_pick.call(toned(emoji, *tone.peek()));
            }
        });
        let key_sections = sections.clone();
        let press_key = {
            let active = active.clone();
            let pick = pick.clone();
            let scroll_body = scroll_body.clone();
            let scrolled = scrolled.clone();
            move |event: KeyDownEvent| {
                let key = html::key_of(&event).to_string();
                if key == "Enter" {
                    prevent_default();
                    if let Some(emoji) = emoji_at(&key_sections, *active.peek()) {
                        pick.call(emoji);
                    }
                    return;
                }
                let Some(next) = moved_spot(&key_sections, *active.peek(), &key) else {
                    return;
                };
                prevent_default();
                active.set(next);
                if let Some(top) = scroll_for(&key_sections, next, *scrolled.peek()) {
                    scroll_body(top);
                }
            }
        };
        let tab_places = CATEGORIES.iter().map(|category| category.name);
        let tabs = std::iter::once("Recent").chain(tab_places).map(|name| {
            let place = place_of(&sections, name);
            let top = place.map(|place| top_of(&sections, place));
            (name, top)
        });
        let tabs: Vec<(&'static str, Option<f64>)> = tabs.collect();
        div()
            .look(Look::new().flex().w(rems(19.0)).max_w_full().flex_col())
            .child(
                div()
                    .look(search_look())
                    .child(SearchIcon::new())
                    .child(
                        html::input()
                            .look(search_field_look())
                            .r#type("text")
                            .role(Role::ComboBox)
                            .aria_label("Search emoji")
                            .aria_expanded(true)
                            .placeholder("Search emoji")
                            .value(query())
                            .on_key_down(press_key)
                            .on_input({
                                let active = active.clone();
                                let scroll_body = scroll_body.clone();
                                move |event: FormEvent| {
                                    query.set(event.value());
                                    active.set(Spot::default());
                                    scroll_body(0.0);
                                }
                            }),
                    ),
            )
            .child(
                html::tag()
                    .look(cn([body_look(), Look::new().h(px(VIEW_PX as f32))]))
                    .id(format!("{base}-list"))
                    .role(Role::ListBox)
                    .aria_label("Emoji")
                    .on_mounted(move |event: FocusHandle| body.set(Some(event)))
                    .on_scroll(move |event: ScrollEvent| {
                        scrolled.set(event.scroll_top())
                    })
                    .children(
                        sections
                            .iter()
                            .enumerate()
                            .map(|(place, section)| {
                                div()
                                    .id(section.name)
                                    .look(Look::new())
                                    .role(Role::Group)
                                    .aria_label(section.name)
                                    .child(div().look(heading_look()).child(section.name))
                                    .child(
                                        div()
                                            .look(Look::new().grid().grid_cols(8))
                                            .children(
                                                section
                                                    .emojis
                                                    .iter()
                                                    .enumerate()
                                                    .map(|(index, emoji)| {
                                                        let spot = Spot { section: place, index };
                                                        cell_view(*emoji, spot, tone(), &base, active, pick.clone())
                                                    }),
                                            ),
                                    )
                            }),
                    )
                    .when(
                        is_empty,
                        |parent| {
                            parent
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_color(theme().muted_foreground)
                                                .px_6()
                                                .py_20()
                                                .text_center()
                                                .text_size(px(13.0)),
                                        )
                                        .role(Role::Status)
                                        .child(
                                            "No emoji goes by that name. Try a feeling or a thing, like happy or cake.",
                                        ),
                                )
                        },
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .hairline_t()
                            .border_color(theme().border)
                            .flex()
                            .items_center()
                            .justify_between()
                            .px_2()
                            .py_1(),
                    )
                    .role(Role::Group)
                    .aria_label("Categories")
                    .children(
                        tabs
                            .into_iter()
                            .map(|(name, top)| {
                                html::button()
                                    .key(name)
                                    .look(tab_look())
                                    .aria_label(name)
                                    .aria_pressed(current_name == Some(name))
                                    .disabled(top.is_none())
                                    .on_click({
                                        let scroll_body = scroll_body.clone();
                                        move |_| scroll_body(top.unwrap_or_default())
                                    })
                                    .child(icon_view(name))
                            }),
                    ),
            )
            .child(
                div()
                    .look(foot_look())
                    .map(|parent| {
                        if let Some(emoji) = shown {
                            return parent
                                .child(
                                    div()
                                        .look(Look::new().text_xl().line_height(relative(1.0)))
                                        .child(toned(emoji, tone())),
                                )
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .min_w_0()
                                                .flex_1()
                                                .truncate()
                                                .text_xs()
                                                .line_height(rems(1.0)),
                                        )
                                        .child(emoji.name),
                                );
                        }
                        parent.child(div().look(Look::new().flex_1()))
                    })
                    .child(
                        div()
                            .look(Look::new().flex().items_center())
                            .role(Role::RadioGroup)
                            .aria_label("Skin tone")
                            .children(
                                TONES
                                    .into_iter()
                                    .enumerate()
                                    .map(|(index, (label, _))| {
                                        html::button()
                                            .key(label)
                                            .look(tone_look())
                                            .role(Role::RadioButton)
                                            .aria_label(label)
                                            .aria_checked(tone() == index)
                                            .on_click({
                                                let index = index.clone();
                                                let tone = tone.clone();
                                                move |_| tone.set(index)
                                            })
                                            .child(hand_in(index))
                                    }),
                            ),
                    ),
            )
    }
}
