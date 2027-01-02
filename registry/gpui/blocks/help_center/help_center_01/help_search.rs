use gpui::{ClickEvent, KeyDownEvent, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::html::WebKey;
use ndekoui_gpui::icons::{ArrowRightIcon, SearchIcon};
use ndekoui_gpui::motion::{
    PresenceMotion, Target, Transition, TravelGroup, use_presence, use_travel, use_travel_group,
};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::script::Script;
use ndekoui_gpui::time::Frames;
use ndekoui_gpui::{html, page};

use crate::components::lib::demonstration::pressed_quiet_of;
use crate::components::lib::motion_presets::{EASE_OUT_STRONG, spring_of};
use crate::components::lib::recipes::focus_ring;
use crate::components::ui::input::Input;
use crate::components::ui::kbd::Kbd;

use super::data::{Article, CATEGORIES, SITE};
use super::matching::{marked_parts_of, words_of};

const LIST_SHOWN: Target = Target {
    opacity: Some(1.0),
    scale: Some(1.0),
    ..Target::NONE
};

const LIST_HIDDEN: Target = Target {
    opacity: Some(0.0),
    scale: Some(0.97),
    ..Target::NONE
};

const LIST_FADED: Target = Target {
    opacity: Some(0.0),
    scale: Some(1.0),
    ..Target::NONE
};

const LIST_ARRIVE: Transition = Transition::tween(0.15, EASE_OUT_STRONG);

const LIST_LEAVE: Transition = Transition::tween(0.1, EASE_OUT_STRONG);

fn key_motion_look() -> Look {
    Look::new().transition(Moves::MOVE, 150, Curve::Default)
}

fn list_look() -> Look {
    Look::new()
        .surface_raised()
        .absolute()
        .left_0()
        .right_0()
        .top_full()
        .z(20)
        .mt_2()
        .flex()
        .origin(0.5, 0.0)
        .flex_col()
        .rounded(theme().radius_xl)
        .p_1()
}

fn option_look() -> Look {
    Look::new()
        .relative()
        .flex()
        .min_h_11()
        .flex_col()
        .justify_center()
        .gap_0p5()
        .rounded(theme().radius_lg)
        .px_3()
        .py_1p5()
}

fn all_results_look() -> Look {
    Look::new()
        .text_color(theme().primary_ink)
        .flex()
        .items_center()
        .gap_1()
        .rounded(theme().radius_sm)
        .text_xs()
        .line_height(rems(1.0))
        .font_weight(FontWeight::MEDIUM)
}

const NO_MATCH: &str =
    "No article mentions these words yet. Try another word, or write to us below.";

fn list_start_of(should_reduce_motion: bool) -> Target {
    if should_reduce_motion {
        return LIST_FADED;
    }
    LIST_HIDDEN
}

fn list_motion_of(should_reduce_motion: bool) -> PresenceMotion {
    let start = list_start_of(should_reduce_motion);
    PresenceMotion {
        initial: start,
        animate: LIST_SHOWN,
        exit: start,
        transition: LIST_ARRIVE,
        delay: 0.0,
        exit_transition: LIST_LEAVE,
        exit_delay: 0.0,
    }
}

fn option_id_of(list_id: &str, index: i32) -> String {
    format!("{list_id}-{index}")
}

pub fn category_title_of(article: &Article) -> &'static str {
    let category = CATEGORIES
        .iter()
        .find(|candidate| candidate.id == article.category);
    let Some(category) = category else {
        return "";
    };
    category.title
}

fn all_results_line_of(count: usize, query: &str) -> String {
    let trimmed = query.trim();
    if count == 1 {
        return format!("See the 1 result for “{trimmed}”");
    }
    format!("See all {count} results for “{trimmed}”")
}

fn key_look_of(is_pressed: bool) -> Look {
    let pressed_look = pressed_quiet_of(is_pressed);
    cn([key_motion_look(), pressed_look])
}

fn open_active(list_id: &str, active_index: i32) {
    let index = active_index.max(0);
    let option_id = option_id_of(list_id, index);
    page::click_id(&option_id);
}

fn follow_outside_press(field_id: String, on_close: EventHandler<()>) -> Script {
    let running = follow_outside_press_script();
    let _ = running.send(field_id);
    spawn(close_on_outside_press(running, on_close));
    running
}

async fn close_on_outside_press(script: Script, on_close: EventHandler<()>) {
    loop {
        let received = script.recv::<bool>().await;
        if received.is_err() {
            return;
        }
        on_close.call(());
    }
}

fn stop_listening(script: CopyValue<Option<Script>>) {
    let Ok(mut current) = script.try_write() else {
        return;
    };
    let Some(running) = current.take() else {
        return;
    };
    let _ = running.send(true);
}

async fn close_when_left(field_id: String, on_close: EventHandler<()>) {
    let script = focus_stays_inside_script();
    let _ = script.send(field_id);
    let received = script.recv::<bool>().await;
    let stays_inside = received.unwrap_or(false);
    if !stays_inside {
        on_close.call(());
    }
}

struct MarkedTitle {
    key: Key,
    title: &'static str,
    words: Vec<String>,
}

component!(MarkedTitle);

impl MarkedTitle {
    #[track_caller]
    pub fn new(words: Vec<String>) -> Self {
        Self {
            key: Key::here(),
            title: "",
            words,
        }
    }

    pub fn title(mut self, title: &'static str) -> Self {
        self.title = title;
        self
    }
}

impl RenderOnce for MarkedTitle {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { title, words, .. } = self;

        let parts = marked_parts_of(title, &words);
        div()
            .look(Look::new().min_w_0().truncate())
            .children(parts.into_iter().map(|part| {
                if part.is_match {
                    return div()
                        .look(
                            Look::new()
                                .bg(theme().primary.opacity(0.15))
                                .text_color(theme().foreground)
                                .rounded(px(3.0)),
                        )
                        .child(part.text.clone())
                        .into_any_element();
                }
                SharedString::from(part.text.clone()).into_any_element()
            }))
    }
}

struct Highlight {
    key: Key,
    travel: TravelGroup,
    transition: Transition,
}

component!(Highlight);

impl Highlight {
    #[track_caller]
    pub fn new(travel: TravelGroup, transition: Transition) -> Self {
        Self {
            key: Key::here(),
            travel,
            transition,
        }
    }
}

impl RenderOnce for Highlight {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            travel, transition, ..
        } = self;

        let mark = use_travel(window, cx, travel, transition);
        div()
            .look(
                Look::new()
                    .bg(theme().foreground.opacity(0.06))
                    .absolute()
                    .inset_0()
                    .z(-10)
                    .rounded(theme().radius_lg),
            )
            .carried(mark)
    }
}

struct SuggestionRow {
    key: Key,
    article: &'static Article,
    index: i32,
    active_index: i32,
    words: Vec<String>,
    list_id: String,
    travel: TravelGroup,
    travel_transition: Transition,
}

component!(SuggestionRow);

impl SuggestionRow {
    #[track_caller]
    pub fn new(
        article: &'static Article,
        words: Vec<String>,
        travel: TravelGroup,
        travel_transition: Transition,
    ) -> Self {
        Self {
            key: Key::here(),
            article,
            index: 0,
            active_index: 0,
            words,
            list_id: String::new(),
            travel,
            travel_transition,
        }
    }

    pub fn index(mut self, index: i32) -> Self {
        self.index = index;
        self
    }

    pub fn active_index(mut self, active_index: i32) -> Self {
        self.active_index = active_index;
        self
    }

    pub fn list_id(mut self, list_id: impl Into<String>) -> Self {
        self.list_id = list_id.into();
        self
    }
}

impl RenderOnce for SuggestionRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            article,
            index,
            active_index,
            words,
            list_id,
            travel,
            travel_transition,
            ..
        } = self;

        let is_active = index == active_index;
        let option_id = option_id_of(&list_id, index);
        let category_title = category_title_of(article);
        div().child(
            html::anchor()
                .look(option_look())
                .id(option_id)
                .role(Role::ListBoxOption)
                .aria_selected(is_active)
                .href(article.href)
                .tabindex(-1)
                .on_mouse_down(move |_: ClickEvent| prevent_default())
                .when(is_active, |parent| {
                    parent.child(Highlight::new(travel, travel_transition))
                })
                .child(
                    div()
                        .look(
                            Look::new()
                                .flex()
                                .items_center()
                                .gap_2()
                                .text_size(px(13.0))
                                .font_weight(FontWeight::MEDIUM),
                        )
                        .child(MarkedTitle::new(words).title(article.title)),
                )
                .child(
                    div()
                        .look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .text_xs()
                                .line_height(rems(1.0)),
                        )
                        .child(category_title),
                ),
        )
    }
}

pub struct HelpSearch {
    key: Key,
    query: String,
    is_open: bool,
    active_index: i32,
    suggestions: Vec<&'static Article>,
    match_count: usize,
    pressed: Option<&'static str>,
    is_demonstrating: bool,
    on_type: EventHandler<String>,
    on_focus: EventHandler<()>,
    on_move: EventHandler<i32>,
    on_escape: EventHandler<()>,
    on_close: EventHandler<()>,
}

component!(HelpSearch);

#[allow(dead_code)]
impl HelpSearch {
    #[track_caller]
    pub fn new(suggestions: Vec<&'static Article>) -> Self {
        Self {
            key: Key::here(),
            query: String::new(),
            is_open: false,
            active_index: 0,
            suggestions,
            match_count: 0,
            pressed: None,
            is_demonstrating: false,
            on_type: Callback::new(|_| {}),
            on_focus: Callback::new(|_| {}),
            on_move: Callback::new(|_| {}),
            on_escape: Callback::new(|_| {}),
            on_close: Callback::new(|_| {}),
        }
    }

    pub fn query(mut self, query: impl Into<String>) -> Self {
        self.query = query.into();
        self
    }

    pub fn is_open(mut self, is_open: bool) -> Self {
        self.is_open = is_open;
        self
    }

    pub fn active_index(mut self, active_index: i32) -> Self {
        self.active_index = active_index;
        self
    }

    pub fn match_count(mut self, match_count: usize) -> Self {
        self.match_count = match_count;
        self
    }

    pub fn pressed(mut self, pressed: &'static str) -> Self {
        self.pressed = Some(pressed);
        self
    }

    pub fn is_demonstrating(mut self, is_demonstrating: bool) -> Self {
        self.is_demonstrating = is_demonstrating;
        self
    }

    pub fn on_type(mut self, on_type: impl Fn(String) + 'static) -> Self {
        self.on_type = Callback::new(on_type);
        self
    }

    pub fn on_focus(mut self, on_focus: impl Fn(()) + 'static) -> Self {
        self.on_focus = Callback::new(on_focus);
        self
    }

    pub fn on_move(mut self, on_move: impl Fn(i32) + 'static) -> Self {
        self.on_move = Callback::new(on_move);
        self
    }

    pub fn on_escape(mut self, on_escape: impl Fn(()) + 'static) -> Self {
        self.on_escape = Callback::new(on_escape);
        self
    }

    pub fn on_close(mut self, on_close: impl Fn(()) + 'static) -> Self {
        self.on_close = Callback::new(on_close);
        self
    }
}

impl RenderOnce for HelpSearch {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            query,
            is_open,
            active_index,
            suggestions,
            match_count,
            pressed,
            is_demonstrating,
            on_type,
            on_focus,
            on_move,
            on_escape,
            on_close,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let input_id = use_id(window, cx);
        let list_id = use_id(window, cx);
        let words = words_of(&query);
        let has_words = !words.is_empty();
        let is_shown = is_open && has_words;
        let has_suggestions = !suggestions.is_empty();
        let is_listed = is_shown && has_suggestions;
        let listens_outside = is_shown && !is_demonstrating;
        let presence = use_presence(window, cx, is_shown, list_motion_of(should_reduce_motion()));
        let travel = use_travel_group(window, cx);
        let travel_transition = spring_of(should_reduce_motion());
        let script = use_hook(window, cx, || CopyValue::new(None::<Script>));
        let field_id = input_id.clone();
        let left_field = input_id.clone();
        use_reactive_effect(window, cx, (listens_outside,), {
            let on_close = on_close.clone();
            let script = script.clone();
            move |(listens_outside,)| {
                stop_listening(script);
                if !listens_outside {
                    return;
                }
                let running = follow_outside_press(field_id.clone(), on_close.clone());
                script.set(Some(running));
            }
        });
        use_drop(window, cx, move || stop_listening(script));
        let opened_list = list_id.clone();
        let handle_keys = {
            let active_index = active_index.clone();
            let is_listed = is_listed.clone();
            move |event: KeyDownEvent| {
                let key = html::key_of(&event);
                if key == WebKey::ArrowDown {
                    prevent_default();
                    on_move.call(1);
                    return;
                }
                if key == WebKey::ArrowUp {
                    prevent_default();
                    on_move.call(-1);
                    return;
                }
                if key == WebKey::Escape {
                    prevent_default();
                    on_escape.call(());
                    return;
                }
                let is_enter = key == WebKey::Enter;
                let opens = is_enter && is_listed;
                if opens {
                    prevent_default();
                    open_active(&opened_list, active_index);
                }
            }
        };
        let close_when_leaving = move |_: ()| {
            spawn(close_when_left(left_field.clone(), on_close.clone()));
        };
        let rows = suggestions
            .iter()
            .copied()
            .zip(0..)
            .collect::<Vec<(&Article, i32)>>();
        let all_results_line = all_results_line_of(match_count, &query);
        let own_all_results_look = cn([all_results_look(), focus_ring()]);
        let up_look = key_look_of(pressed == Some("key-up"));
        let down_look = key_look_of(pressed == Some("key-down"));
        let escape_look = key_look_of(pressed == Some("key-escape"));
        html::tag()
            .look(
                Look::new()
                    .relative()
                    .w_full()
                    .max_w(rems(36.0))
                    .text_left(),
            )
            .on_focus_out(close_when_leaving)
            .child(page::name_place(format!("{}-box", input_id.clone())))
            .child(
                html::label()
                    .look(Look::new().sr_only())
                    .r#for(input_id.clone())
                    .child("Search the help center"),
            )
            .child(
                SearchIcon::new().look(
                    Look::new()
                        .text_color(theme().muted_foreground)
                        .pointer_events_none()
                        .absolute()
                        .left_4()
                        .top_1_2()
                        .size(px(18.0))
                        .translate_y(relative(-0.5)),
                ),
            )
            .child(
                Input::new()
                    .look(
                        Look::new()
                            .h_12()
                            .rounded(theme().radius_xl)
                            .pl_11()
                            .pr_4()
                            .md(|look| look.text_sm().line_height(rems(1.25))),
                    )
                    .id(input_id.clone())
                    .r#type("search")
                    .role(Role::ComboBox)
                    .aria_expanded(is_listed)
                    .placeholder("Search payroll, people, taxes")
                    .value(query.clone())
                    .on_value_change(move |value: String| on_type.call(value))
                    .on_focus(move |_| on_focus.call(()))
                    .on_key_down(handle_keys),
            )
            .when(presence.is_mounted(), |parent| {
                parent.child(
                    div()
                        .look(cn([list_look(), presence.look()]))
                        .when(has_suggestions, |parent| {
                            parent.child(
                                html::tag()
                                    .look(Look::new().flex().flex_col())
                                    .id(list_id.clone())
                                    .role(Role::ListBox)
                                    .aria_label("Suggested articles")
                                    .children(rows.into_iter().map(|(article, index)| {
                                        SuggestionRow::new(
                                            article,
                                            words.clone(),
                                            travel,
                                            travel_transition,
                                        )
                                        .key(article.id)
                                        .index(index)
                                        .active_index(active_index)
                                        .list_id(list_id.clone())
                                    })),
                            )
                        })
                        .when(!has_suggestions, |parent| {
                            parent.child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .px_3()
                                            .py_3()
                                            .text_size(px(13.0)),
                                    )
                                    .child(NO_MATCH),
                            )
                        })
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .flex()
                                        .flex_wrap()
                                        .items_center()
                                        .gap_x_3()
                                        .gap_y_2()
                                        .px_3()
                                        .pt_2()
                                        .pb_1p5(),
                                )
                                .when(has_suggestions, |parent| {
                                    parent.child(
                                        html::anchor()
                                            .look(own_all_results_look)
                                            .href(SITE.search_href)
                                            .child(all_results_line)
                                            .child(
                                                ArrowRightIcon::new().look(Look::new().size_3p5()),
                                            ),
                                    )
                                })
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_color(theme().muted_foreground)
                                                .ml_auto()
                                                .flex()
                                                .items_center()
                                                .gap_1()
                                                .text_xs()
                                                .line_height(rems(1.0)),
                                        )
                                        .data("aria-hidden", true)
                                        .child(Kbd::new().look(up_look).child("↑"))
                                        .child(Kbd::new().look(down_look).child("↓"))
                                        .child(Kbd::new().look(escape_look).child("Esc")),
                                ),
                        )
                        .carried(presence),
                )
            })
    }
}

pub(super) fn follow_outside_press_script() -> Script {
    Script::run(|item| async move {
        let Ok(field_id) = item.recv::<String>().await else {
            return;
        };
        let name = format!("{field_id}-box");
        let _presses = page::presses_outside(&name, move || {
            let _ = item.send(true);
        });
        let _ = item.recv::<bool>().await;
    })
}

pub(super) fn focus_stays_inside_script() -> Script {
    Script::run(|item| async move {
        let Ok(field_id) = item.recv::<String>().await else {
            return;
        };
        Frames::start().next().await;
        let stays_inside = page::has_focus_inside(&format!("{field_id}-box"));
        let _ = item.send(stays_inside);
    })
}
