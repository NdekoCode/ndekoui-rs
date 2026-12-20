use dioxus::prelude::*;
use ndekoui_dioxus::icons::AtSignIcon;
use ndekoui_dioxus::motion::{
    PresenceMode, PresenceMotion, PresenceRow, Target, Transition, use_presence, use_presence_list,
    use_row_presence,
};
use ndekoui_dioxus::{cn, use_id, use_prefers_reduced_motion};

use crate::components::recipes::MENU_ITEM;
use crate::components::button::{Button, ButtonSize, ButtonVariant};

use self::parts::comment_model::{
    CommentItem, MENTION_TRIGGER, comment_of, draft_comment_of, segments_of,
};
use self::parts::comment_parts::{CommentBlock, PersonAvatar};
use self::parts::motion_parts::{EASE_OUT_STRONG, height_presence_of};
use self::parts::people::{CURRENT_USER_ID, PEOPLE, Person};

/// The longest text after `@` still read as a name being typed.
const MAX_QUERY_LENGTH: usize = 24;

const MAX_SUGGESTIONS: usize = 5;

/// The field and the layer of marks under it share one box and one text
/// setting, or the marks drift off the words.
const FIELD_BOX: &str = "col-start-1 row-start-1 max-h-40 min-h-16 w-full px-3 pt-2.5 pb-1";

const FIELD_TEXT: &str =
    "text-base leading-5 whitespace-pre-wrap [overflow-wrap:anywhere] md:text-[13px]";

const MENTION_MARK: &str = "rounded-[3px] bg-primary/15 text-transparent dark:bg-primary/25";

/// Keeps a last empty line drawn in the layer when the text ends with a
/// line break.
const MIRROR_TAIL: &str = "\u{200B}";

const FORM: &str = "bg-card hairline-ring ring-foreground/12 focus-within:ring-ring/25 dark:bg-foreground/[0.04] dark:ring-foreground/15 relative rounded-lg shadow-[0_1px_2px_rgb(0_0_0/0.05)] transition-shadow duration-150 focus-within:ring-[3px]";

const POPUP: &str =
    "surface-raised absolute bottom-full left-0 z-20 mb-2 w-60 origin-bottom-left rounded-xl p-1";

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

/// The name being typed after `@`: where the `@` stands, in UTF-16 units as
/// the field counts, and the text after it.
#[derive(Clone, Debug, PartialEq)]
struct MentionQuery {
    start: usize,
    text: String,
}

/// The field's text after an edit, with where the caret goes.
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

/// The byte index of `text` at `units` UTF-16 units, as the field counts
/// its caret; the end of the text past it.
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

/// The index of the highlighted suggestion, kept inside the list.
fn highlighted_of(active_index: usize, count: usize) -> usize {
    let last = count.saturating_sub(1);
    active_index.min(last)
}

fn option_id_of(list_id: &str, index: usize) -> String {
    format!("{list_id}-{index}")
}

/// Sends the caret of the field the mark names, in UTF-16 units.
const READ_CARET: &str = r#"
const mark = await dioxus.recv();
const field = document.querySelector(`[data-ndekoui-mention-field="${mark}"]`);
dioxus.send(field ? field.selectionStart : 0);
"#;

/// Focuses the field the mark names and puts its caret at the sent place,
/// once the page shows the new text.
const PLACE_CARET: &str = r#"
const [mark, caret] = await dioxus.recv();
requestAnimationFrame(() => {
  const field = document.querySelector(`[data-ndekoui-mention-field="${mark}"]`);
  field?.focus();
  field?.setSelectionRange(caret, caret);
});
"#;

/// Scrolls the layer of marks with the field the mark names.
const SYNC_LAYER: &str = r#"
const mark = await dioxus.recv();
const field = document.querySelector(`[data-ndekoui-mention-field="${mark}"]`);
const layer = field?.previousElementSibling;
if (layer) {
  layer.scrollTop = field.scrollTop;
}
"#;

/// The caret of the field `mark` names, or the end of `body` when the page
/// cannot tell.
async fn caret_of(mark: String, body: String) -> usize {
    let fallback = utf16_length_of(&body);
    let script = document::eval(READ_CARET);
    let sent = script.send(mark);
    if sent.is_err() {
        return fallback;
    }
    let answer = script.join::<usize>().await;
    answer.unwrap_or(fallback)
}

fn place_caret(mark: String, caret: usize) {
    let script = document::eval(PLACE_CARET);
    let _ = script.send((mark, caret));
}

fn sync_layer(mark: String) {
    let script = document::eval(SYNC_LAYER);
    let _ = script.send(mark);
}

/// The words of the field drawn again under it, with each mention marked,
/// so the mentions show tinted through the transparent field.
#[component]
fn MentionLayer(text: String) -> Element {
    let classes = cn(&[
        FIELD_BOX,
        FIELD_TEXT,
        "pointer-events-none overflow-hidden text-transparent",
    ]);
    let segments = segments_of(&text);
    rsx! {
        div { aria_hidden: "true", class: classes,
            for (index, segment) in segments.iter().enumerate() {
                if segment.is_mention {
                    mark { key: "{index}-{segment.text}", class: MENTION_MARK, "{segment.text}" }
                } else {
                    span { key: "{index}-{segment.text}", "{segment.text}" }
                }
            }
            {MIRROR_TAIL}
        }
    }
}

#[component]
fn SuggestionOption(
    person: Person,
    index: usize,
    list_id: String,
    is_active: bool,
    on_pick: EventHandler<Person>,
    on_highlight: EventHandler<usize>,
) -> Element {
    let classes = cn(&[MENU_ITEM, "cursor-pointer"]);
    let highlighted_mark = is_active.then_some("true");
    rsx! {
        div {
            id: option_id_of(&list_id, index),
            role: "option",
            tabindex: "-1",
            aria_selected: "{is_active}",
            "data-highlighted": highlighted_mark,
            onmousedown: move |event: MouseEvent| {
                event.prevent_default();
                on_pick.call(person);
            },
            onmouseenter: move |_| on_highlight.call(index),
            class: classes,
            PersonAvatar { person, class: "size-5 text-[9px]" }
            span { class: "min-w-0 flex-1 truncate", {person.name} }
        }
    }
}

#[component]
fn PostedComment(comment: CommentItem, presence: PresenceRow, motion: PresenceMotion) -> Element {
    let presence = use_row_presence(presence, motion);
    rsx! {
        li {
            class: "overflow-hidden",
            style: presence.style(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |mounted| presence.on_mounted(mounted),
            CommentBlock { comment, class: "pb-4" }
        }
    }
}

/// A comment field that suggests people as one types `@` and a name, marks
/// each mention in the text, and posts the comment above it.
#[component]
pub fn Comment02() -> Element {
    let list_id = use_id();
    let field_mark = use_id();
    let mut is_mounted = use_signal(|| false);
    let should_reduce_motion = use_prefers_reduced_motion();
    let reduce = should_reduce_motion();
    let row_motion = height_presence_of(reduce);
    let popup_motion = popup_motion_of(reduce);
    let mut comments = use_signal(first_comments);
    let mut body = use_signal(String::new);
    let mut query = use_signal(|| None::<MentionQuery>);
    let mut active_index = use_signal(|| 0usize);
    // The list keeps the people it showed last while it closes.
    let mut kept_people = use_hook(|| CopyValue::new(Vec::<Person>::new()));
    let suggestions = suggestions_of(query.read().as_ref());
    let shows_suggestions = !suggestions.is_empty();
    if shows_suggestions {
        kept_people.set(suggestions.clone());
    }
    let shown_people = kept_people.peek().clone();
    let highlighted = highlighted_of(active_index(), suggestions.len());
    let can_send = !body.read().trim().is_empty();
    let active_option_id = shows_suggestions.then(|| option_id_of(&list_id, highlighted));
    let field_mark_shown = is_mounted().then(|| field_mark.clone());
    // The server leaves the empty field without a value, as React does; once
    // mounted, the field's value follows the text.
    let text = body();
    let shown_value = is_mounted().then_some(text);
    let list = use_presence_list(
        &comments.read(),
        |comment: &CommentItem| comment.id.clone(),
        PresenceMode::Sync,
    );
    let rows = list.rows();
    let popup = use_presence(shows_suggestions, popup_motion);
    let mut read_query = move |text: &str, caret: usize| {
        query.set(mention_query_before(text, caret));
        active_index.set(0);
    };
    let mut apply = move |edit: TextEdit, mark: String| {
        body.set(edit.value.clone());
        read_query(&edit.value, edit.caret);
        place_caret(mark, edit.caret);
    };
    let pick_mark = field_mark.clone();
    let pick = move |person: Person| {
        let Some(current) = query.peek().clone() else {
            return;
        };
        let mark = pick_mark.clone();
        spawn(async move {
            let mention = format!("{MENTION_TRIGGER}{} ", person.name);
            let text = body.peek().clone();
            let caret = caret_of(mark.clone(), text.clone()).await;
            let edit = inserted_at(&text, current.start, caret, &mention);
            apply(edit, mark);
        });
    };
    let start_mark = field_mark.clone();
    let start_mention = move |_| {
        let mark = start_mark.clone();
        spawn(async move {
            let text = body.peek().clone();
            let caret = caret_of(mark.clone(), text.clone()).await;
            let trigger = trigger_for(&text, caret);
            let edit = inserted_at(&text, caret, caret, &trigger);
            apply(edit, mark);
        });
    };
    let mut send = move || {
        if !can_send {
            return;
        }
        let trimmed = body.peek().trim().to_string();
        let comment = draft_comment_of(&trimmed);
        comments.write().push(comment);
        body.set(String::new());
        query.set(None);
    };
    let pick_highlighted = pick.clone();
    let mut handle_suggestion_key = move |event: &KeyboardEvent| -> bool {
        let count = suggestions.len();
        let current = highlighted as isize;
        let key = event.key();
        if key == Key::ArrowDown {
            event.prevent_default();
            active_index.set(wrapped_index(current + 1, count));
            return true;
        }
        if key == Key::ArrowUp {
            event.prevent_default();
            active_index.set(wrapped_index(current - 1, count));
            return true;
        }
        let is_pick_key = key == Key::Enter || key == Key::Tab;
        if is_pick_key {
            event.prevent_default();
            if let Some(person) = suggestions.get(highlighted) {
                pick_highlighted(*person);
            }
            return true;
        }
        if key == Key::Escape {
            event.prevent_default();
            event.stop_propagation();
            query.set(None);
            return true;
        }
        false
    };
    let handle_key_down = move |event: KeyboardEvent| {
        if shows_suggestions {
            let is_handled = handle_suggestion_key(&event);
            if is_handled {
                return;
            }
        }
        let modifiers = event.modifiers();
        let is_command = modifiers.meta() || modifiers.ctrl();
        let is_send_key = is_command && event.key() == Key::Enter;
        if is_send_key {
            event.prevent_default();
            send();
        }
    };
    let input_mark = field_mark.clone();
    let handle_input = move |event: FormEvent| {
        let text = event.value();
        body.set(text.clone());
        let mark = input_mark.clone();
        spawn(async move {
            let caret = caret_of(mark, text.clone()).await;
            read_query(&text, caret);
        });
    };
    let select_mark = field_mark.clone();
    let handle_select = move |_| {
        let mark = select_mark.clone();
        spawn(async move {
            let text = body.peek().clone();
            let caret = caret_of(mark, text.clone()).await;
            query.set(mention_query_before(&text, caret));
        });
    };
    let scroll_mark = field_mark.clone();
    let field_classes = cn(&[
        FIELD_BOX,
        FIELD_TEXT,
        "placeholder:text-muted-foreground/75 relative resize-none bg-transparent outline-none",
    ]);
    rsx! {
        section { aria_label: "Comments", class: "w-full max-w-md",
            ul {
                for row in rows {
                    PostedComment {
                        key: "{row.key}",
                        comment: row.item,
                        presence: row.presence,
                        motion: row_motion,
                    }
                }
            }
            form {
                onsubmit: move |event: FormEvent| {
                    event.prevent_default();
                    send();
                },
                class: FORM,
                div { class: "grid",
                    MentionLayer { text: body() }
                    textarea {
                        value: shown_value,
                        oninput: handle_input,
                        onselect: handle_select,
                        onkeydown: handle_key_down,
                        onscroll: move |_| sync_layer(scroll_mark.clone()),
                        onblur: move |_| query.set(None),
                        onmounted: move |_| is_mounted.set(true),
                        rows: "2",
                        aria_label: "Comment, type @ to mention someone",
                        aria_autocomplete: "list",
                        aria_controls: "{list_id}",
                        aria_activedescendant: active_option_id,
                        placeholder: "Comment or type @ to mention someone",
                        "data-ndekoui-mention-field": field_mark_shown,
                        class: field_classes,
                    }
                }
                div { class: "flex items-center justify-between px-1.5 pb-1.5",
                    Button {
                        r#type: "button",
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::IconSm,
                        aria_label: "Mention someone",
                        onclick: start_mention,
                        class: "text-muted-foreground",
                        AtSignIcon {}
                    }
                    Button {
                        r#type: "submit",
                        size: ButtonSize::Sm,
                        disabled: !can_send,
                        "Comment"
                    }
                }
                if popup.is_mounted() {
                    div {
                        id: "{list_id}",
                        role: "listbox",
                        aria_label: "People to mention",
                        class: POPUP,
                        style: popup.style(),
                        "data-ndekoui-presence": popup.mark(),
                        onmounted: move |mounted| popup.on_mounted(mounted),
                        for (index, person) in shown_people.into_iter().enumerate() {
                            SuggestionOption {
                                key: "{person.id}",
                                person,
                                index,
                                list_id: list_id.clone(),
                                is_active: index == highlighted,
                                on_pick: pick.clone(),
                                on_highlight: move |index: usize| active_index.set(index),
                            }
                        }
                    }
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
