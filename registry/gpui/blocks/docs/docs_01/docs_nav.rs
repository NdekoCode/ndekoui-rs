use gpui::{ClickEvent, KeyDownEvent, Role};
use ndekoui_gpui::control::{prevent_default, stop_propagation};
use ndekoui_gpui::drawing::{RenderRoots, Roots, roots};
use ndekoui_gpui::html::WebKey;
use ndekoui_gpui::icons::{SearchIcon, XIcon};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::{html, page};

use crate::components::core::motion_number::MotionNumber;
use crate::components::lib::demonstration::pressed_quiet_of;
use crate::components::lib::recipes::focus_ring;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::input::Input;

use super::data::{DOCS, NAV, NavItem, NavSection};
use super::matching::{MarkedPart, items_matching, marked_parts_of, words_of};

fn mark_look() -> Look {
    Look::new()
        .bg(theme().primary.opacity(0.15))
        .text_color(theme().foreground)
        .rounded(px(3.0))
}

fn link_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .block()
        .rounded(theme().radius_md)
        .px_2()
        .py_1p5()
        .text_size(px(13.0))
        .transition(Moves::COLORS, 100, Curve::Default)
        .hover(|look| {
            look.bg(theme().foreground.opacity(0.04))
                .text_color(theme().foreground)
        })
}

fn current_link_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.06))
        .text_color(theme().foreground)
}

fn clear_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .absolute()
        .right_1()
        .top_1_2()
        .size_6()
        .translate_y(relative(-0.5))
}

fn every_page_look() -> Look {
    Look::new()
        .text_color(theme().primary_ink)
        .rounded(theme().radius_sm)
        .text_xs()
        .line_height(rems(1.0))
        .font_weight(FontWeight::MEDIUM)
        .hover(|look| look.underline())
}

fn current_of(is_current: bool) -> Option<&'static str> {
    if is_current {
        return Some("page");
    }
    None
}

fn current_look_of(is_current: bool) -> Look {
    if is_current {
        return current_link_look();
    }
    Look::new()
}

fn part_of(part: MarkedPart) -> AnyElement {
    if part.is_match {
        return div()
            .look(mark_look())
            .child(part.text.clone())
            .into_any_element();
    }
    SharedString::from(part.text.clone()).into_any_element()
}

struct Marked {
    key: Key,
    text: &'static str,
    words: Vec<String>,
}

roots!(Marked);

impl Marked {
    #[track_caller]
    pub fn new(words: Vec<String>) -> Self {
        Self {
            key: Key::here(),
            text: "",
            words,
        }
    }

    pub fn text(mut self, text: &'static str) -> Self {
        self.text = text;
        self
    }
}

impl RenderRoots for Marked {
    fn render_roots(self, _: &mut Window, _: &mut App) -> Roots {
        let Self { text, words, .. } = self;

        let parts = marked_parts_of(text, &words);
        Roots::new().children(parts.into_iter().map(|part| part_of(part)))
    }
}

fn has_match(section: &NavSection, words: &[String]) -> bool {
    let items = items_matching(section.items, words);
    !items.is_empty()
}

fn shown_sections_of(words: &[String]) -> Vec<&'static NavSection> {
    let shown = NAV.iter().filter(|section| has_match(section, words));
    shown.collect()
}

fn link_of(
    window: &mut Window,
    cx: &mut App,
    item: &'static NavItem,
    words: &[String],
    on_pick: Option<EventHandler<()>>,
) -> AnyElement {
    let is_current = item.id == DOCS.current_id;
    let current_look = current_look_of(is_current);
    let look = cn([link_look(), current_look, focus_ring()]);
    let words = words.to_vec();
    let pick = move |_: ClickEvent| {
        if let Some(on_pick) = on_pick.clone() {
            on_pick.call(());
        }
    };
    div()
        .id(item.id)
        .child(
            html::anchor()
                .look(look)
                .href(item.href)
                .when_some(current_of(is_current), |parent, text| {
                    parent.aria_current(text)
                })
                .on_click(pick)
                .children(Marked::new(words).text(item.title).roots(window, cx)),
        )
        .into_any_element()
}

fn group_of(
    window: &mut Window,
    cx: &mut App,
    group: &'static NavSection,
    words: &[String],
    base_id: &str,
    on_pick: Option<EventHandler<()>>,
) -> AnyElement {
    let title_id = format!("{base_id}-{}", group.id);
    let items = items_matching(group.items, words);
    let count = items.len() as f64;
    div()
        .id(group.id)
        .look(Look::new().flex().flex_col().gap_1())
        .child(
            div()
                .look(
                    Look::new()
                        .text_color(theme().muted_foreground)
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap_2()
                        .px_2()
                        .text_xs()
                        .line_height(rems(1.0))
                        .font_weight(FontWeight::MEDIUM),
                )
                .child(html::tag().id(title_id).child(group.title))
                .child(MotionNumber::new().look(Look::new().tabular()).value(count)),
        )
        .child(
            div()
                .look(Look::new().flex().flex_col())
                .role(Role::List)
                .children(
                    items
                        .into_iter()
                        .map(|item| link_of(window, cx, item, words, on_pick.clone())),
                ),
        )
        .into_any_element()
}

pub struct DocsNav {
    key: Key,
    query: String,
    pressed: Option<&'static str>,
    on_search: EventHandler<String>,
    on_pick: Option<EventHandler<()>>,
}

component!(DocsNav);
ndekoui_gpui::default_new!(DocsNav);

#[allow(dead_code)]
impl DocsNav {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            query: String::new(),
            pressed: None,
            on_search: Callback::new(|_| {}),
            on_pick: None,
        }
    }

    pub fn query(mut self, query: impl Into<String>) -> Self {
        self.query = query.into();
        self
    }

    pub fn pressed(mut self, pressed: &'static str) -> Self {
        self.pressed = Some(pressed);
        self
    }

    pub fn on_search(mut self, on_search: impl Fn(String) + 'static) -> Self {
        self.on_search = Callback::new(on_search);
        self
    }

    pub fn on_pick(mut self, on_pick: impl Fn(()) + 'static) -> Self {
        self.on_pick = Some(Callback::new(on_pick));
        self
    }
}

impl RenderOnce for DocsNav {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            query,
            pressed,
            on_search,
            on_pick,
            ..
        } = self;

        let search_id = use_id(window, cx);
        let base_id = use_id(window, cx);
        let words = words_of(&query);
        let is_searching = !words.is_empty();
        let has_query = !query.is_empty();
        let shown = shown_sections_of(&words);
        let has_none = shown.is_empty();
        let is_empty = is_searching && has_none;
        let typed = query.trim().to_string();
        let is_clear_pressed = pressed == Some("nav-clear");
        let own_clear_look = pressed_quiet_of(is_clear_pressed);
        let own_clear_look = cn([clear_look(), own_clear_look]);
        let own_every_page_look = cn([every_page_look(), focus_ring()]);
        let clear_on_escape = {
            let has_query = has_query.clone();
            let on_search = on_search.clone();
            move |event: KeyDownEvent| {
                let is_escape = html::key_of(&event) == WebKey::Escape;
                let clears = is_escape && has_query;
                if !clears {
                    return;
                }
                prevent_default();
                stop_propagation();
                on_search.call(String::new());
            }
        };
        let cleared_field = search_id.clone();
        let clear_search = {
            let on_search = on_search.clone();
            move |_: ClickEvent| {
                on_search.call(String::new());
                page::focus_id(&cleared_field.clone());
            }
        };
        let emptied_field = search_id.clone();
        let show_every_page = {
            let on_search = on_search.clone();
            move |_: ClickEvent| {
                focus_field_from_keyboard_script(&emptied_field.clone());
                on_search.call(String::new());
            }
        };
        div()
            .look(Look::new().flex().flex_col().gap_5())
            .role(Role::Navigation)
            .aria_label("Documentation")
            .child(
                div()
                    .look(Look::new().relative())
                    .child(
                        html::label()
                            .look(Look::new().sr_only())
                            .r#for(search_id.clone())
                            .child("Search the docs"),
                    )
                    .child(
                        SearchIcon::new().look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .pointer_events_none()
                                .absolute()
                                .left_2p5()
                                .top_1_2()
                                .size_4()
                                .translate_y(relative(-0.5)),
                        ),
                    )
                    .child(
                        Input::new()
                            .look(Look::new().pl_8().pr_8())
                            .id(search_id.clone())
                            // Drawn last, the field of the sheet is the one that answers.
                            .data("docs-search", true)
                            .r#type("search")
                            .placeholder("Search the docs")
                            .value(query.clone())
                            .on_value_change(move |value: String| on_search.call(value))
                            .on_key_down(clear_on_escape),
                    )
                    .when(has_query, |parent| {
                        parent.child(
                            Button::new()
                                .look(own_clear_look)
                                .r#type("button")
                                .variant(ButtonVariant::Ghost)
                                .size(ButtonSize::IconSm)
                                .aria_label("Clear the search")
                                .on_click(clear_search)
                                .child(XIcon::new().look(Look::new().size_3p5())),
                        )
                    }),
            )
            .children(
                shown
                    .into_iter()
                    .map(|group| group_of(window, cx, group, &words, &base_id, on_pick.clone())),
            )
            .when(is_empty, |parent| {
                parent.child(
                    div()
                        .look(Look::new().flex().flex_col().items_start().gap_2().px_2())
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .text_size(px(13.0)),
                                )
                                .child(format!("No page title holds “{typed}”.")),
                        )
                        .child(
                            html::button()
                                .look(own_every_page_look)
                                .on_click(show_every_page)
                                .child("Show every page"),
                        ),
                )
            })
    }
}

fn focus_field_from_keyboard_script(id: &str) {
    if page::is_focus_visible() {
        page::focus_id(id);
    }
}
