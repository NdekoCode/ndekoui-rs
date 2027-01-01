use std::ops::Range;

use gpui::{ClickEvent, KeyDownEvent, Role};
use ndekoui_gpui::control::{prevent_default, stop_propagation};
use ndekoui_gpui::html::WebKey;
use ndekoui_gpui::icons::AtSignIcon;
use ndekoui_gpui::motion::{
    PresenceMode, PresenceMotion, PresenceRow, Target, Transition, use_presence, use_presence_list,
    use_row_presence,
};
use ndekoui_gpui::page::{TextTint, tint_text};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::script::Script;
use ndekoui_gpui::text_field::FormEvent;
use ndekoui_gpui::{control, html, page};

use crate::components::lib::recipes::menu_item;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use super::parts::comment_model::{
    CommentItem, MENTION_TRIGGER, comment_of, draft_comment_of, segments_of,
};
use super::parts::comment_parts::{CommentBlock, PersonAvatar};
use super::parts::motion_parts::{EASE_OUT_STRONG, height_presence_of};
use super::parts::people::{CURRENT_USER_ID, PEOPLE, Person};

const MAX_QUERY_LENGTH: usize = 24;

const MAX_SUGGESTIONS: usize = 5;

fn field_box_look() -> Look {
    Look::new()
        .max_h_40()
        .min_h_16()
        .w_full()
        .px_3()
        .pt_2p5()
        .pb_1()
}

fn field_text_look() -> Look {
    Look::new()
        .text_base()
        .line_height(rems(1.25))
        .whitespace_normal()
        .md(|look| look.text_size(px(13.0)))
}

fn mention_tint_of(range: Range<usize>) -> TextTint {
    let mut strength = 0.15;
    if theme().is_dark {
        strength = 0.25;
    }
    TextTint {
        range,
        color: theme().primary.opacity(strength),
        radius: px(3.0),
        share: 1.0,
    }
}

/// The people named in the text, coloured under their letters.
fn mention_tints_of(text: &str) -> Vec<TextTint> {
    let mut tints = Vec::new();
    let mut start = 0;
    for segment in segments_of(text) {
        let end = start + segment.text.len();
        if segment.is_mention {
            tints.push(mention_tint_of(start..end));
        }
        start = end;
    }
    tints
}

fn field_selector_of(mark: &str) -> String {
    format!("[data-ndekoui-mention-field=\"{mark}\"]")
}

fn form_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().foreground.opacity(0.12))
        .relative()
        .rounded(theme().radius_lg)
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.05)).blur_radius(px(2.0))])
        .transition(Moves::SHADOW, 150, Curve::Default)
        .focus_within(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .dark(|look| {
            look.bg(theme().foreground.opacity(0.04))
                .ring_color(theme().foreground.opacity(0.15))
        })
}

fn popup_look() -> Look {
    Look::new()
        .surface_raised()
        .absolute()
        .bottom_full()
        .left_0()
        .z(20)
        .mb_2()
        .w(rems(15.0))
        .origin(0.0, 1.0)
        .rounded(theme().radius_xl)
        .p_1()
}

const POPUP_ENTER: Transition = Transition::tween(0.15, EASE_OUT_STRONG);

const POPUP_EXIT: Transition = Transition::tween(0.1, EASE_OUT_STRONG);

const POPUP_HIDDEN: Target = Target {
    opacity: Some(0.0),
    scale: Some(0.95),
    ..Target::NONE
};

const POPUP_MOTION: PresenceMotion = PresenceMotion {
    initial: POPUP_HIDDEN,
    animate: Target {
        opacity: Some(1.0),
        scale: Some(1.0),
        ..Target::NONE
    },
    exit: POPUP_HIDDEN,
    transition: POPUP_ENTER,
    delay: 0.0,
    exit_transition: POPUP_EXIT,
    exit_delay: 0.0,
};

const FADE_HIDDEN: Target = Target {
    opacity: Some(0.0),
    ..Target::NONE
};

const POPUP_FADE: PresenceMotion = PresenceMotion {
    initial: FADE_HIDDEN,
    animate: Target {
        opacity: Some(1.0),
        ..Target::NONE
    },
    exit: FADE_HIDDEN,
    transition: POPUP_ENTER,
    delay: 0.0,
    exit_transition: POPUP_EXIT,
    exit_delay: 0.0,
};

#[derive(Clone, Debug, PartialEq)]
struct MentionQuery {
    start: usize,
    text: String,
}

#[derive(Clone, Debug, PartialEq)]
struct TextEdit {
    value: String,
    caret: usize,
}

fn first_comments() -> Vec<CommentItem> {
    vec![comment_of(
        "m1",
        "leo",
        "2026-11-05T10:02:00",
        "The column picker is in review. @Tomás Rivera has the dates part.",
    )]
}

fn popup_motion_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return POPUP_FADE;
    }
    POPUP_MOTION
}

fn utf16_length_of(text: &str) -> usize {
    text.encode_utf16().count()
}

fn byte_index_of(text: &str, units: usize) -> usize {
    let mut counted = 0;
    for (index, letter) in text.char_indices() {
        if counted >= units {
            return index;
        }
        counted += letter.len_utf16();
    }
    text.len()
}

fn starts_word(text: &str, index: usize) -> bool {
    if index == 0 {
        return true;
    }
    let end = byte_index_of(text, index);
    let before = &text[..end];
    let previous = before.chars().next_back();
    previous.is_some_and(char::is_whitespace)
}

fn mention_query_before(text: &str, caret: usize) -> Option<MentionQuery> {
    let caret_index = byte_index_of(text, caret);
    let before = &text[..caret_index];
    let start_index = before.rfind(MENTION_TRIGGER)?;
    let start = utf16_length_of(&text[..start_index]);
    if !starts_word(text, start) {
        return None;
    }
    let query_index = start_index + MENTION_TRIGGER.len();
    let query = &before[query_index..];
    let is_short_enough = utf16_length_of(query) <= MAX_QUERY_LENGTH;
    let is_one_line = !query.contains('\n');
    let space_count = query.matches(' ').count();
    let is_two_words_at_most = space_count <= 1;
    let is_one_short_line = is_short_enough && is_one_line;
    let is_query = is_one_short_line && is_two_words_at_most;
    if !is_query {
        return None;
    }
    let mention = MentionQuery {
        start,
        text: query.to_string(),
    };
    Some(mention)
}

fn matches_query(person: &Person, query: &str) -> bool {
    let lowered = query.to_lowercase();
    let name = person.name.to_lowercase();
    if name.starts_with(&lowered) {
        return true;
    }
    let mut words = name.split(' ');
    words.any(|word| word.starts_with(&lowered))
}

fn suggestions_of(query: Option<&MentionQuery>) -> Vec<Person> {
    let Some(query) = query else {
        return Vec::new();
    };
    let others = PEOPLE.iter().filter(|person| person.id != CURRENT_USER_ID);
    let matching = others.filter(|person| matches_query(person, &query.text));
    matching.take(MAX_SUGGESTIONS).copied().collect()
}

fn wrapped_index(index: isize, count: usize) -> usize {
    let count = count as isize;
    let shifted = index + count;
    let wrapped = shifted.rem_euclid(count);
    wrapped as usize
}

fn trigger_for(text: &str, caret: usize) -> String {
    if starts_word(text, caret) {
        return MENTION_TRIGGER.to_string();
    }
    format!(" {MENTION_TRIGGER}")
}

fn inserted_at(text: &str, start: usize, end: usize, insert: &str) -> TextEdit {
    let start_index = byte_index_of(text, start);
    let end_index = byte_index_of(text, end);
    let head = &text[..start_index];
    let tail = &text[end_index..];
    let value = format!("{head}{insert}{tail}");
    let caret = start + utf16_length_of(insert);
    TextEdit { value, caret }
}

fn highlighted_of(active_index: usize, count: usize) -> usize {
    let last = count.saturating_sub(1);
    active_index.min(last)
}

fn option_id_of(list_id: &str, index: usize) -> String {
    format!("{list_id}-{index}")
}

/// The page counts letters, the draft counts in UTF-16 units.
async fn caret_of(mark: String, body: String) -> usize {
    let fallback = utf16_length_of(&body);
    let answer = Script::run(|answer| async move {
        page::with_selection_on(&field_selector_of(&mark), move |_, end| {
            let _ = answer.send(end);
        });
    });
    let Ok(letters) = answer.join::<usize>().await else {
        return fallback;
    };
    let before: String = body.chars().take(letters).collect();
    utf16_length_of(&before)
}

fn place_caret(mark: &str, text: &str, caret: usize) {
    let end = byte_index_of(text, caret);
    let letters = text[..end].chars().count();
    page::select_range_on(&field_selector_of(mark), letters, letters);
}

struct SuggestionOption {
    key: Key,
    person: Person,
    index: usize,
    list_id: String,
    is_active: bool,
    on_pick: EventHandler<Person>,
    on_highlight: EventHandler<usize>,
}

component!(SuggestionOption);

impl SuggestionOption {
    #[track_caller]
    pub fn new(person: Person) -> Self {
        Self {
            key: Key::here(),
            person,
            index: 0,
            list_id: String::new(),
            is_active: false,
            on_pick: Callback::new(|_| {}),
            on_highlight: Callback::new(|_| {}),
        }
    }

    pub fn index(mut self, index: usize) -> Self {
        self.index = index;
        self
    }

    pub fn list_id(mut self, list_id: impl Into<String>) -> Self {
        self.list_id = list_id.into();
        self
    }

    pub fn is_active(mut self, is_active: bool) -> Self {
        self.is_active = is_active;
        self
    }

    pub fn on_pick(mut self, on_pick: impl Fn(Person) + 'static) -> Self {
        self.on_pick = Callback::new(on_pick);
        self
    }

    pub fn on_highlight(mut self, on_highlight: impl Fn(usize) + 'static) -> Self {
        self.on_highlight = Callback::new(on_highlight);
        self
    }
}

impl RenderOnce for SuggestionOption {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            person,
            index,
            list_id,
            is_active,
            on_pick,
            on_highlight,
            ..
        } = self;

        let looks = cn([menu_item(), Look::new().cursor_pointer()]);
        let highlighted_mark = is_active.then_some("true");
        html::tag()
            .look(looks)
            .id(option_id_of(&list_id, index))
            .role(Role::ListBoxOption)
            .tabindex(-1)
            .aria_selected(is_active)
            .data("highlighted", highlighted_mark.is_some())
            .on_mouse_down({
                let person = person.clone();
                move |_: ClickEvent| {
                    prevent_default();
                    on_pick.call(person);
                }
            })
            .on_mouse_enter(move |_| on_highlight.call(index))
            .child(PersonAvatar::new(person).look(Look::new().size_5().text_size(px(9.0))))
            .child(
                div()
                    .look(Look::new().min_w_0().flex_1().truncate())
                    .child(person.name),
            )
    }
}

struct PostedComment {
    key: Key,
    comment: CommentItem,
    presence: PresenceRow,
    motion: PresenceMotion,
}

component!(PostedComment);

impl PostedComment {
    #[track_caller]
    pub fn new(comment: CommentItem, presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            comment,
            presence,
            motion,
        }
    }
}

impl RenderOnce for PostedComment {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            comment,
            presence,
            motion,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        div()
            .look(cn([Look::new().overflow_hidden(), presence.look()]))
            .child(CommentBlock::new(comment).look(Look::new().pb_4()))
            .carried(presence)
    }
}

pub struct Comment02 {
    key: Key,
}

component!(Comment02);
ndekoui_gpui::default_new!(Comment02);

#[allow(dead_code)]
impl Comment02 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Comment02 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let list_id = use_id(window, cx);
        let field_mark = use_id(window, cx);
        let is_mounted = use_signal(window, cx, || false);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let reduce = should_reduce_motion();
        let row_motion = height_presence_of(reduce);
        let popup_motion = popup_motion_of(reduce);
        let comments = use_signal(window, cx, first_comments);
        let body = use_signal(window, cx, String::new);
        let query = use_signal(window, cx, || None::<MentionQuery>);
        let active_index = use_signal(window, cx, || 0usize);
        let kept_people = use_hook(window, cx, || CopyValue::new(Vec::<Person>::new()));
        let suggestions = suggestions_of(query.read().as_ref());
        let shows_suggestions = !suggestions.is_empty();
        if shows_suggestions {
            kept_people.set(suggestions.clone());
        }
        let shown_people = kept_people.peek().clone();
        let highlighted = highlighted_of(active_index(), suggestions.len());
        let can_send = !body.read().trim().is_empty();
        let field_mark_shown = is_mounted().then(|| field_mark.clone());
        let text = body();
        let shown_value = is_mounted().then_some(text);
        let list = use_presence_list(
            window,
            cx,
            &comments.read(),
            |comment: &CommentItem| comment.id.clone(),
            PresenceMode::Sync,
        );
        let rows = list.rows();
        let popup = use_presence(window, cx, shows_suggestions, popup_motion);
        let read_query = {
            let active_index = active_index.clone();
            let query = query.clone();
            move |text: &str, caret: usize| {
                query.set(mention_query_before(text, caret));
                active_index.set(0);
            }
        };
        let apply = {
            let body = body.clone();
            let read_query = read_query.clone();
            move |edit: TextEdit, mark: String| {
                body.set(edit.value.clone());
                read_query(&edit.value, edit.caret);
                place_caret(&mark, &edit.value, edit.caret);
            }
        };
        let pick_mark = field_mark.clone();
        let pick = {
            let apply = apply.clone();
            let body = body.clone();
            let query = query.clone();
            move |person: Person| {
                let Some(current) = query.peek().clone() else {
                    return;
                };
                let mark = pick_mark.clone();
                spawn({
                    let apply = apply.clone();
                    let body = body.clone();
                    async move {
                        let mention = format!("{MENTION_TRIGGER}{} ", person.name);
                        let text = body.peek().clone();
                        let caret = caret_of(mark.clone(), text.clone()).await;
                        let edit = inserted_at(&text, current.start, caret, &mention);
                        apply(edit, mark);
                    }
                });
            }
        };
        let start_mark = field_mark.clone();
        let start_mention = {
            let body = body.clone();
            move |_| {
                let mark = start_mark.clone();
                spawn({
                    let apply = apply.clone();
                    let body = body.clone();
                    async move {
                        let text = body.peek().clone();
                        let caret = caret_of(mark.clone(), text.clone()).await;
                        let trigger = trigger_for(&text, caret);
                        let edit = inserted_at(&text, caret, caret, &trigger);
                        apply(edit, mark);
                    }
                });
            }
        };
        let send = {
            let body = body.clone();
            let can_send = can_send.clone();
            let query = query.clone();
            move || {
                if !can_send {
                    return;
                }
                let trimmed = body.peek().trim().to_string();
                let comment = draft_comment_of(&trimmed);
                comments.write().push(comment);
                body.set(String::new());
                query.set(None);
            }
        };
        let pick_highlighted = pick.clone();
        let handle_suggestion_key = {
            let active_index = active_index.clone();
            let highlighted = highlighted.clone();
            let query = query.clone();
            move |event: &KeyDownEvent| -> bool {
                let count = suggestions.len();
                let current = highlighted as isize;
                let key = html::key_of(&event);
                if key == WebKey::ArrowDown {
                    prevent_default();
                    active_index.set(wrapped_index(current + 1, count));
                    return true;
                }
                if key == WebKey::ArrowUp {
                    prevent_default();
                    active_index.set(wrapped_index(current - 1, count));
                    return true;
                }
                let is_pick_key = key == WebKey::Enter || key == WebKey::Tab;
                if is_pick_key {
                    prevent_default();
                    if let Some(person) = suggestions.get(highlighted) {
                        pick_highlighted(*person);
                    }
                    return true;
                }
                if key == WebKey::Escape {
                    prevent_default();
                    stop_propagation();
                    query.set(None);
                    return true;
                }
                false
            }
        };
        let handle_key_down = {
            let send = send.clone();
            move |event: KeyDownEvent| {
                if shows_suggestions {
                    let is_handled = handle_suggestion_key(&event);
                    if is_handled {
                        return;
                    }
                }
                let modifiers = event.keystroke.modifiers;
                let is_command = modifiers.platform || modifiers.control;
                let is_send_key = is_command && html::key_of(&event) == WebKey::Enter;
                if is_send_key {
                    prevent_default();
                    send();
                }
            }
        };
        let input_mark = field_mark.clone();
        let handle_input = {
            let body = body.clone();
            move |event: FormEvent| {
                let text = event.value();
                body.set(text.clone());
                let mark = input_mark.clone();
                spawn({
                    let read_query = read_query.clone();
                    async move {
                        let caret = caret_of(mark, text.clone()).await;
                        read_query(&text, caret);
                    }
                });
            }
        };
        let select_mark = field_mark.clone();
        let handle_select = {
            let body = body.clone();
            let query = query.clone();
            move |_| {
                let mark = select_mark.clone();
                spawn({
                    let body = body.clone();
                    let query = query.clone();
                    async move {
                        let text = body.peek().clone();
                        let caret = caret_of(mark, text.clone()).await;
                        query.set(mention_query_before(&text, caret));
                    }
                });
            }
        };
        let field_looks = cn([
            field_box_look(),
            field_text_look(),
            Look::new()
                .relative()
                .bg(transparent_black())
                .placeholder(|look| look.text_color(theme().muted_foreground.opacity(0.75))),
        ]);
        div()
            .look(Look::new().w_full().max_w(rems(28.0)))
            .role(Role::Region)
            .aria_label("Comments")
            .child(
                div()
                    .look(Look::new())
                    .role(Role::List)
                    .children(rows.into_iter().map(|row| {
                        PostedComment::new(row.item, row.presence, row_motion).key(row.key.clone())
                    })),
            )
            .child(control::form(
                move |_: FormEvent| {
                    prevent_default();
                    send();
                },
                div()
                    .look(form_look())
                    .child(
                        div()
                            .look(Look::new().relative())
                            .child(tint_text(
                                field_selector_of(&field_mark),
                                mention_tints_of(&body.read()),
                            ))
                            .child(
                                html::textarea()
                                    .look(field_looks)
                                    .when_some(shown_value, |parent, text| parent.value(text))
                                    .on_input(handle_input)
                                    .on_select(handle_select)
                                    .on_key_down(handle_key_down)
                                    .on_blur(move |_| query.set(None))
                                    .on_mounted(move |_| is_mounted.set(true))
                                    .rows(2)
                                    .aria_label("Comment, type @ to mention someone")
                                    .placeholder("Comment or type @ to mention someone")
                                    .when_some(field_mark_shown, |parent, mark| {
                                        parent.data(format!("ndekoui-mention-field={}", mark), true)
                                    }),
                            ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .items_center()
                                    .justify_between()
                                    .px_1p5()
                                    .pb_1p5(),
                            )
                            .child(
                                Button::new()
                                    .look(Look::new().text_color(theme().muted_foreground))
                                    .r#type("button")
                                    .variant(ButtonVariant::Ghost)
                                    .size(ButtonSize::IconSm)
                                    .aria_label("Mention someone")
                                    .on_click(start_mention)
                                    .child(AtSignIcon::new()),
                            )
                            .child(
                                Button::new()
                                    .r#type("submit")
                                    .size(ButtonSize::Sm)
                                    .disabled(!can_send)
                                    .child("Comment"),
                            ),
                    )
                    .when(popup.is_mounted(), |parent| {
                        parent.child(
                            div()
                                .look(cn([popup_look(), popup.look()]))
                                .role(Role::ListBox)
                                .aria_label("People to mention")
                                .children(shown_people.into_iter().enumerate().map(
                                    |(index, person)| {
                                        SuggestionOption::new(person)
                                            .key(person.id)
                                            .index(index)
                                            .list_id(list_id.clone())
                                            .is_active(index == highlighted)
                                            .on_pick(pick.clone())
                                            .on_highlight({
                                                let active_index = active_index.clone();
                                                move |index: usize| active_index.set(index)
                                            })
                                    },
                                ))
                                .carried(popup),
                        )
                    }),
            ))
    }
}
