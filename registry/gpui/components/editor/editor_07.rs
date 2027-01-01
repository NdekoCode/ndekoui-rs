use gpui::{KeyDownEvent, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::html::WebKey;
use ndekoui_gpui::icons::{ExternalLinkIcon, LinkIcon, UnlinkIcon};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;
use ndekoui_gpui::{control, html};

use crate::components::lib::recipes::menu_item;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::copy_button::CopyButton;
use crate::components::ui::input::Input;
use crate::components::ui::kbd::Kbd;
use crate::components::ui::popover::{OpenChangeReason, Popover, PopoverContent, PopoverTrigger};

use super::parts::blocks::{byte_index_of, units_of};
use super::parts::field::{select_range, with_selection};
use super::parts::surface::{card_look, layer_look};

fn mention_look() -> Look {
    Look::new()
        .bg(theme().primary.opacity(0.1))
        .text_color(theme().primary_ink)
        .cursor_pointer()
        .rounded(px(4.0))
        .px_1()
        .font_weight(FontWeight::MEDIUM)
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| look.bg(theme().primary.opacity(0.15)))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.3)))
}

fn link_look() -> Look {
    Look::new()
        .text_color(theme().primary_ink)
        .underline()
        .text_decoration_color(theme().primary.opacity(0.3))
        .cursor_pointer()
        .rounded(px(3.0))
        .text_left()
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| look.text_decoration_color(theme().primary))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.3)))
}

fn field_look() -> Look {
    Look::new()
        .block()
        .max_h_40()
        .min_h_10()
        .w_full()
        .bg(transparent_black())
        .px_3()
        .py_2p5()
        .text_base()
        .line_height(rems(1.5))
        .placeholder(|look| look.text_color(theme().muted_foreground))
        .md(|look| look.text_sm())
}

#[derive(Clone)]
struct Person {
    name: &'static str,
    role: &'static str,
    status: &'static str,
}

static PEOPLE: [Person; 5] = [
    Person {
        name: "Ilan Brandt",
        role: "Workshops",
        status: "Away until Monday",
    },
    Person {
        name: "Mira Solberg",
        role: "Coordination",
        status: "Available",
    },
    Person {
        name: "Noor Haddad",
        role: "Research",
        status: "In a call",
    },
    Person {
        name: "Oskar Lindqvist",
        role: "Print and signs",
        status: "Available",
    },
    Person {
        name: "Tomasa Reyes",
        role: "Kitchen",
        status: "Available",
    },
];

#[derive(Clone, Debug, PartialEq)]
enum Piece {
    Text(String),
    Mention(usize),
    Link { label: String, address: String },
}

fn text_piece(text: &str) -> Piece {
    Piece::Text(text.to_string())
}

fn first_pieces() -> Vec<Piece> {
    vec![
        text_piece("The signs are ready to print. "),
        Piece::Mention(3),
        text_piece(" kept the colors of last year, the file is in the "),
        Piece::Link {
            label: "shared folder".to_string(),
            address: "files.example/signs-2027".to_string(),
        },
        text_piece(". "),
        Piece::Mention(2),
        text_piece(" will read the French version before Friday."),
    ]
}

fn is_address(word: &str) -> bool {
    let is_complete = word.starts_with("https://") || word.starts_with("http://");
    is_complete && word.len() > "https://".len()
}

fn bare_address_of(address: &str) -> String {
    let trimmed = address.trim();
    let without_secure = trimmed.trim_start_matches("https://");
    without_secure.trim_start_matches("http://").to_string()
}

fn person_at_start(text: &str) -> Option<(usize, &str)> {
    let rest = text.strip_prefix('@')?;
    PEOPLE.iter().enumerate().find_map(|(index, person)| {
        let rest = rest.strip_prefix(person.name)?;
        Some((index, rest))
    })
}

fn pieces_of(text: &str) -> Vec<Piece> {
    let mut pieces = Vec::new();
    let mut plain = String::new();
    let mut rest = text;
    while let Some(letter) = rest.chars().next() {
        if let Some((person, after)) = person_at_start(rest) {
            pieces.push(text_piece(&plain));
            pieces.push(Piece::Mention(person));
            plain.clear();
            rest = after;
            continue;
        }
        let word = rest.split_whitespace().next().unwrap_or_default();
        let is_link = is_address(word) && rest.starts_with(word);
        if is_link {
            let address = bare_address_of(word);
            pieces.push(text_piece(&plain));
            pieces.push(Piece::Link {
                label: address.clone(),
                address,
            });
            plain.clear();
            rest = &rest[word.len()..];
            continue;
        }
        plain.push(letter);
        rest = &rest[letter.len_utf8()..];
    }
    pieces.push(text_piece(&plain));
    pieces.retain(|piece| *piece != Piece::Text(String::new()));
    pieces
}

fn unlinked(piece: &Piece) -> Piece {
    match piece {
        Piece::Link { label, .. } => text_piece(label),
        other => other.clone(),
    }
}

#[derive(Clone, Debug, PartialEq)]
struct Query {
    start: usize,
    text: String,
}

fn query_before(text: &str, caret: usize) -> Option<Query> {
    let before = &text[..byte_index_of(text, caret)];
    let at = before.rfind('@')?;
    let previous = before[..at].chars().next_back();
    let starts_word = previous.is_none_or(char::is_whitespace);
    let query = &before[at + 1..];
    let is_short = !query.contains(char::is_whitespace);
    let is_query = starts_word && is_short;
    is_query.then(|| Query {
        start: units_of(&before[..at]),
        text: query.to_lowercase(),
    })
}

fn matches_of(query: Option<&Query>) -> Vec<usize> {
    let Some(query) = query else {
        return Vec::new();
    };
    let people = PEOPLE.iter().enumerate();
    let found = people.filter(|(_, person)| person.name.to_lowercase().contains(&query.text));
    found.map(|(index, _)| index).collect()
}

fn with_mention(text: &str, query: &Query, caret: usize, person: usize) -> (String, usize) {
    let from = byte_index_of(text, query.start);
    let to = byte_index_of(text, caret);
    let mention = ["@", PEOPLE[person].name, " "].concat();
    let next = [&text[..from], mention.as_str(), &text[to..]].concat();
    (next, query.start + units_of(&mention))
}

fn stepped(index: usize, count: usize, is_down: bool) -> usize {
    let most = count.max(1);
    match is_down {
        true => (index + 1) % most,
        false => (index + most - 1) % most,
    }
}

struct MentionPiece {
    key: Key,
    person: usize,
}

component!(MentionPiece);

impl MentionPiece {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            person: 0,
        }
    }

    pub fn person(mut self, person: usize) -> Self {
        self.person = person;
        self
    }
}

impl RenderOnce for MentionPiece {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { person, .. } = self;

        let person = &PEOPLE[person];
        Popover::new()
            .child(
                PopoverTrigger::new()
                    .look(mention_look())
                    .child(format!("@{}", person.name)),
            )
            .child(
                PopoverContent::new()
                    .look(
                        Look::new()
                            .flex()
                            .w(rems(15.0))
                            .items_center()
                            .gap_3()
                            .p_3(),
                    )
                    .child(Avatar::new().look(Look::new().size_10()).seed(person.name))
                    .child(
                        div()
                            .look(Look::new().flex().min_w_0().flex_col())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .truncate()
                                            .text_sm()
                                            .line_height(rems(1.25))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(person.name),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .truncate()
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child(person.role),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .truncate()
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child(person.status),
                            ),
                    ),
            )
    }
}

struct LinkPiece {
    key: Key,
    label: String,
    address: String,
    on_change: EventHandler<Piece>,
}

component!(LinkPiece);

impl LinkPiece {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            label: String::new(),
            address: String::new(),
            on_change: Callback::new(|_| {}),
        }
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }

    pub fn address(mut self, address: impl Into<String>) -> Self {
        self.address = address.into();
        self
    }

    pub fn on_change(mut self, on_change: impl Fn(Piece) + 'static) -> Self {
        self.on_change = Callback::new(on_change);
        self
    }
}

impl RenderOnce for LinkPiece {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            label,
            address,
            on_change,
            ..
        } = self;

        let draft_label = use_signal(window, cx, || label.clone());
        let draft_address = use_signal(window, cx, || address.clone());
        let is_open = use_signal(window, cx, || false);
        let is_incomplete =
            draft_label.read().trim().is_empty() || !draft_address.read().contains('.');
        let current = Piece::Link {
            label: label.clone(),
            address: address.clone(),
        };
        let full_address = format!("https://{address}");
        let reset_label = label.clone();
        let reset_address = address.clone();
        let save = {
            let draft_address = draft_address.clone();
            let draft_label = draft_label.clone();
            let is_open = is_open.clone();
            let on_change = on_change.clone();
            move |_: FormEvent| {
                prevent_default();
                let next = Piece::Link {
                    label: draft_label.peek().trim().to_string(),
                    address: bare_address_of(&draft_address.peek()),
                };
                is_open.set(false);
                on_change.call(next);
            }
        };
        Popover::new()
            .open(is_open())
            .on_open_change({
                let draft_address = draft_address.clone();
                let draft_label = draft_label.clone();
                move |(next, _): (bool, OpenChangeReason)| {
                    draft_label.set(reset_label.clone());
                    draft_address.set(reset_address.clone());
                    is_open.set(next);
                }
            })
            .child(PopoverTrigger::new().look(link_look()).child(label))
            .child(
                PopoverContent::new()
                    .look(Look::new().flex().w_72().flex_col().gap_3().p_3())
                    .child(
                        div()
                            .look(Look::new().flex().items_center().gap_1p5())
                            .child(
                                LinkIcon::new().look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .size_3p5()
                                        .flex_shrink_0(),
                                ),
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
                                    .child(address),
                            )
                            .child(
                                CopyButton::new()
                                    .text(full_address.clone())
                                    .label("Copy the address"),
                            )
                            .child(
                                Button::new()
                                    .look(Look::new().text_color(theme().muted_foreground).size_6())
                                    .variant(ButtonVariant::Ghost)
                                    .size(ButtonSize::IconSm)
                                    .aria_label("Remove the link")
                                    .on_click(move |_| on_change.call(unlinked(&current)))
                                    .child(UnlinkIcon::new().look(Look::new().size_3p5())),
                            ),
                    )
                    .child(control::form(
                        save,
                        div()
                            .look(Look::new().flex().flex_col().gap_2())
                            .child(
                                Input::new()
                                    .aria_label("Text of the link")
                                    .value(draft_label())
                                    .on_value_change(move |next: String| draft_label.set(next)),
                            )
                            .child(
                                Input::new()
                                    .aria_label("Address")
                                    .value(draft_address())
                                    .on_value_change(move |next: String| draft_address.set(next)),
                            )
                            .child(
                                Button::new()
                                    .r#type("submit")
                                    .size(ButtonSize::Sm)
                                    .disabled(is_incomplete)
                                    .child("Save the link"),
                            ),
                    )),
            )
    }
}

pub struct Editor07 {
    key: Key,
}

component!(Editor07);
ndekoui_gpui::default_new!(Editor07);

#[allow(dead_code)]
impl Editor07 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Editor07 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let paragraphs = use_signal(window, cx, || vec![first_pieces()]);
        let draft = use_signal(window, cx, String::new);
        let caret = use_signal(window, cx, || 0_usize);
        let index = use_signal(window, cx, || 0_usize);
        let is_dismissed = use_signal(window, cx, || false);
        let field_id = use_id(window, cx);
        let read_id = use_signal(window, cx, || field_id.clone());
        let query = query_before(&draft.read(), caret());
        let is_searching = query.is_some() && !is_dismissed();
        let people = matches_of(query.as_ref());
        let current = index().min(people.len().saturating_sub(1));
        let is_listed = is_searching && !people.is_empty();
        let cannot_add = draft.read().trim().is_empty();
        let read_caret = {
            let caret = caret.clone();
            let read_id = read_id.clone();
            move || {
                with_selection(&read_id.peek(), {
                    let caret = caret.clone();
                    move |start, _end| {
                        let caret = caret;
                        caret.set(start);
                    }
                });
            }
        };
        let pick = {
            let caret = caret.clone();
            let draft = draft.clone();
            let index = index.clone();
            move |person: usize| {
                let text = draft.peek().clone();
                let Some(query) = query_before(&text, *caret.peek()) else {
                    return;
                };
                let (next, next_caret) = with_mention(&text, &query, *caret.peek(), person);
                draft.set(next);
                caret.set(next_caret);
                index.set(0);
                select_range(&read_id.peek(), next_caret, next_caret);
            }
        };
        let add = {
            let draft = draft.clone();
            let paragraphs = paragraphs.clone();
            move || {
                let text = std::mem::take(&mut *draft.write());
                caret.set(0);
                if text.trim().is_empty() {
                    return;
                }
                paragraphs.write().push(pieces_of(text.trim()));
            }
        };
        let shown_people = people.clone();
        let press_key = {
            let add = add.clone();
            let current = current.clone();
            let index = index.clone();
            let is_dismissed = is_dismissed.clone();
            let is_listed = is_listed.clone();
            let pick = pick.clone();
            move |event: KeyDownEvent| {
                let key = html::key_of(&event);
                let is_send = key == WebKey::Enter && !event.keystroke.modifiers.shift;
                if !is_listed {
                    if is_send {
                        prevent_default();
                        add();
                    }
                    return;
                }
                match key {
                    WebKey::ArrowDown => index.set(stepped(current, shown_people.len(), true)),
                    WebKey::ArrowUp => index.set(stepped(current, shown_people.len(), false)),
                    WebKey::Escape => is_dismissed.set(true),
                    WebKey::Enter | WebKey::Tab => pick(shown_people[current]),
                    _ => return,
                }
                prevent_default();
            }
        };
        div()
            .look(cn([
                card_look(),
                Look::new()
                    .flex()
                    .w_full()
                    .max_w(rems(32.0))
                    .flex_col()
                    .gap_5()
                    .p_5(),
            ]))
            .role(Role::Region)
            .aria_label("Mentions and links")
            .child(div().look(Look::new().flex().flex_col().gap_3()).children(
                paragraphs().into_iter().enumerate().map(|(row, pieces)| {
                    html::sentence()
                        .id(row)
                        .look(Look::new().text_sm().line_height(rems(1.75)))
                        .children(pieces.into_iter().enumerate().map(|(position, piece)| {
                            match piece {
                                Piece::Text(text) => SharedString::from(text).into_any_element(),
                                Piece::Mention(person) => MentionPiece::new()
                                    .key(position)
                                    .person(person)
                                    .into_any_element(),
                                Piece::Link { label, address } => LinkPiece::new()
                                    .key(position)
                                    .label(label)
                                    .address(address)
                                    .on_change({
                                        let paragraphs = paragraphs.clone();
                                        let row = row.clone();
                                        move |next: Piece| paragraphs.write()[row][position] = next
                                    })
                                    .into_any_element(),
                            }
                        }))
                }),
            ))
            .child(control::form(
                move |_| {
                    prevent_default();
                    add();
                },
                div()
                    .look(
                        Look::new()
                            .bg(theme().card)
                            .ring(theme().hairline, theme().foreground.opacity(0.12))
                            .relative()
                            .flex()
                            .flex_col()
                            .rounded(theme().radius_lg)
                            .transition(Moves::SHADOW, 150, Curve::Default)
                            .focus_within(|look| look.ring(px(3.0), theme().ring.opacity(0.25))),
                    )
                    .when(is_searching, |parent| {
                        parent.child(
                            div()
                                .look(cn([
                                    layer_look(),
                                    Look::new()
                                        .bottom_full()
                                        .left_0()
                                        .mb_2()
                                        .w_64()
                                        .max_w_full()
                                        .origin(0.0, 1.0),
                                ]))
                                .when(people.is_empty(), |parent| {
                                    parent.child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .px_2()
                                                    .py_2p5()
                                                    .text_size(px(13.0)),
                                            )
                                            .child("Nobody has this name."),
                                    )
                                })
                                .child(
                                    div()
                                        .look(Look::new())
                                        .role(Role::ListBox)
                                        .aria_label("People")
                                        .children(people.iter().copied().enumerate().map(
                                            |(position, person)| {
                                                html::tag()
                                                    .key(person)
                                                    .look(menu_item())
                                                    .role(Role::ListBoxOption)
                                                    .aria_selected(position == current)
                                                    .data("highlighted", position == current)
                                                    .on_mouse_enter({
                                                        let index = index.clone();
                                                        move |_| index.set(position)
                                                    })
                                                    .on_mouse_down({
                                                        let person = person.clone();
                                                        let pick = pick.clone();
                                                        move |_| {
                                                            prevent_default();
                                                            pick(person);
                                                        }
                                                    })
                                                    .child(
                                                        Avatar::new()
                                                            .look(Look::new().size_5())
                                                            .seed(PEOPLE[person].name),
                                                    )
                                                    .child(
                                                        div()
                                                            .look(
                                                                Look::new()
                                                                    .min_w_0()
                                                                    .flex_1()
                                                                    .truncate(),
                                                            )
                                                            .child(PEOPLE[person].name),
                                                    )
                                                    .child(
                                                        div()
                                                            .look(
                                                                Look::new()
                                                                    .text_color(
                                                                        theme().muted_foreground,
                                                                    )
                                                                    .truncate()
                                                                    .text_xs()
                                                                    .line_height(rems(1.0)),
                                                            )
                                                            .child(PEOPLE[person].role),
                                                    )
                                            },
                                        )),
                                ),
                        )
                    })
                    .child(
                        html::textarea()
                            .look(field_look())
                            .grows_to(140.0)
                            .id(field_id)
                            .rows(1)
                            .role(Role::ComboBox)
                            .aria_label("Add a paragraph")
                            .aria_expanded(is_listed)
                            .placeholder("Write, mention with @, or paste an address")
                            .value(draft())
                            .on_input({
                                let read_caret = read_caret.clone();
                                move |event| {
                                    draft.set(event.value());
                                    is_dismissed.set(false);
                                    read_caret();
                                }
                            })
                            .on_click({
                                let read_caret = read_caret.clone();
                                move |_| read_caret()
                            })
                            .on_key_up(move |_| read_caret())
                            .on_key_down(press_key),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().items_center().gap_1p5().p_2().pl_3())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .flex()
                                            .items_center()
                                            .gap_1p5()
                                            .text_xs()
                                            .line_height(rems(1.0))
                                            .max_sm(|look| look.hidden()),
                                    )
                                    .child(Kbd::new().child("@"))
                                    .child("mentions someone,")
                                    .child(ExternalLinkIcon::new().look(Look::new().size_3p5()))
                                    .child("an address becomes a link"),
                            )
                            .child(
                                Button::new()
                                    .look(Look::new().ml_auto())
                                    .r#type("submit")
                                    .size(ButtonSize::Sm)
                                    .disabled(cannot_add)
                                    .child("Add"),
                            ),
                    ),
            ))
    }
}
