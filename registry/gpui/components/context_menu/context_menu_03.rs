use gpui::Role;
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::icons::{
    HeartIcon, PinIcon, PinOffIcon, QuoteIcon, ThumbsUpIcon, Trash2Icon, XIcon,
};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;
use ndekoui_gpui::{control, html};

use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::context_menu::{
    ContextMenu, ContextMenuContent, ContextMenuItem, ContextMenuItemVariant, ContextMenuSeparator,
    ContextMenuTrigger,
};
use crate::components::ui::input::Input;

fn card_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .flex()
        .w_full()
        .min_w_0()
        .max_w(rems(28.0))
        .flex_col()
        .gap_3()
        .rounded(theme().radius_xl)
        .p_4()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
}

fn bubble_look() -> Look {
    Look::new()
        .w_fit()
        .max_w_full()
        .rounded(theme().radius_xl)
        .px_3()
        .py_2()
        .text_size(px(13.0))
        .transition(Moves::COLORS, 150, Curve::Default)
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .when_data("popup-open", |look| {
            look.bg(theme().foreground.opacity(0.08))
        })
}

fn mine_look() -> Look {
    Look::new().bg(theme().primary.opacity(0.1))
}

fn theirs_look() -> Look {
    Look::new().bg(theme().foreground.opacity(0.05))
}

fn reaction_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.06))
        .flex()
        .h_5()
        .items_center()
        .gap_1()
        .rounded(theme().radius_sm)
        .px_1p5()
        .text_xs()
        .line_height(rems(1.0))
        .tabular()
        .transition(Moves::MOVE | Moves::OPACITY, 150, Curve::OutStrong)
        .motion_reduce(|look| look.no_transition())
        .starting(|look| look.scale(0.75).opacity(0.0))
}

const ME: &str = "You";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Reaction {
    Like,
    Love,
}

#[derive(Clone, Debug, PartialEq)]
struct Message {
    id: u32,
    author: &'static str,
    text: String,
    quote: Option<String>,
    reaction: Option<Reaction>,
    is_pinned: bool,
}

fn message_of(id: u32, author: &'static str, text: &str) -> Message {
    Message {
        id,
        author,
        text: text.to_string(),
        quote: None,
        reaction: None,
        is_pinned: false,
    }
}

fn first_messages() -> Vec<Message> {
    vec![
        message_of(
            1,
            "Imani Sorel",
            "The venue confirmed the terrace for Thursday.",
        ),
        message_of(2, ME, "Great, I will send the guest count tonight."),
        message_of(
            3,
            "Oskar Lindt",
            "They need it before 6 pm, with the two vegan menus.",
        ),
    ]
}

fn next_id_of(messages: &[Message]) -> u32 {
    let highest = messages.iter().map(|message| message.id).max();
    highest.unwrap_or_default() + 1
}

fn toggled_of(current: Option<Reaction>, picked: Reaction) -> Option<Reaction> {
    if current == Some(picked) {
        return None;
    }
    Some(picked)
}

fn side_of(author: &str) -> Look {
    if author == ME {
        return Look::new().flex_row_reverse();
    }
    Look::new().flex_row()
}

fn tone_of(author: &str) -> Look {
    if author == ME {
        return mine_look();
    }
    theirs_look()
}

fn pin_label_of(is_pinned: bool) -> &'static str {
    if is_pinned {
        return "Unpin";
    }
    "Pin to the top"
}

fn reaction_icon_of(reaction: Reaction) -> AnyElement {
    match reaction {
        Reaction::Like => ThumbsUpIcon::new()
            .look(Look::new().size_3())
            .into_any_element(),
        Reaction::Love => HeartIcon::new()
            .look(Look::new().size_3())
            .into_any_element(),
    }
}

struct MessageRow {
    key: Key,
    message: Message,
    on_react: EventHandler<Reaction>,
    on_quote: EventHandler<()>,
    on_pin: EventHandler<()>,
    on_delete: EventHandler<()>,
}

component!(MessageRow);

impl MessageRow {
    #[track_caller]
    pub fn new(message: Message) -> Self {
        Self {
            key: Key::here(),
            message,
            on_react: Callback::new(|_| {}),
            on_quote: Callback::new(|_| {}),
            on_pin: Callback::new(|_| {}),
            on_delete: Callback::new(|_| {}),
        }
    }

    pub fn on_react(mut self, on_react: impl Fn(Reaction) + 'static) -> Self {
        self.on_react = Callback::new(on_react);
        self
    }

    pub fn on_quote(mut self, on_quote: impl Fn(()) + 'static) -> Self {
        self.on_quote = Callback::new(on_quote);
        self
    }

    pub fn on_pin(mut self, on_pin: impl Fn(()) + 'static) -> Self {
        self.on_pin = Callback::new(on_pin);
        self
    }

    pub fn on_delete(mut self, on_delete: impl Fn(()) + 'static) -> Self {
        self.on_delete = Callback::new(on_delete);
        self
    }
}

impl RenderOnce for MessageRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            message,
            on_react,
            on_quote,
            on_pin,
            on_delete,
            ..
        } = self;

        let is_mine = message.author == ME;
        let pin_label = pin_label_of(message.is_pinned);
        div()
            .look(cn([
                Look::new().flex().items_end().gap_2(),
                side_of(message.author),
            ]))
            .child(
                Avatar::new()
                    .look(Look::new().size_6().flex_shrink_0())
                    .seed(message.author),
            )
            .child(
                ContextMenu::new()
                    .child(
                        ContextMenuTrigger::new()
                            .look(Look::new().flex().max_w_4_5().min_w_0().flex_col().gap_1())
                            .child(
                                html::tag()
                                    .look(cn([bubble_look(), tone_of(message.author)]))
                                    .tabindex(0)
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .flex()
                                                    .items_center()
                                                    .gap_1()
                                                    .text_xs()
                                                    .line_height(rems(1.0)),
                                            )
                                            .child(message.author)
                                            .when(message.is_pinned, |parent| {
                                                parent
                                                    .child(
                                                        PinIcon::new().look(Look::new().size_3()),
                                                    )
                                                    .child(
                                                        div()
                                                            .look(Look::new().sr_only())
                                                            .child("Pinned"),
                                                    )
                                            }),
                                    )
                                    .when_some(message.quote.clone(), |parent, quote| {
                                        parent.child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .border_color(
                                                            theme().foreground.opacity(0.2),
                                                        )
                                                        .text_color(theme().muted_foreground)
                                                        .my_1()
                                                        .truncate()
                                                        .border_l_2()
                                                        .pl_2()
                                                        .text_xs()
                                                        .line_height(rems(1.0)),
                                                )
                                                .child(quote),
                                        )
                                    })
                                    .child(div().look(Look::new()).child(message.text.clone())),
                            )
                            .when_some(message.reaction, |parent, reaction| {
                                parent.child(
                                    div()
                                        .look(cn([reaction_look(), Look::new().w_fit()]))
                                        .child(reaction_icon_of(reaction))
                                        .child("1")
                                        .child(
                                            div()
                                                .look(Look::new().sr_only())
                                                .child("reaction from you"),
                                        ),
                                )
                            }),
                    )
                    .child(
                        ContextMenuContent::new()
                            .label("Message actions")
                            .child(
                                ContextMenuItem::new()
                                    .on_click({
                                        let on_react = on_react.clone();
                                        move |_| on_react.call(Reaction::Like)
                                    })
                                    .child(ThumbsUpIcon::new())
                                    .child("Like"),
                            )
                            .child(
                                ContextMenuItem::new()
                                    .on_click(move |_| on_react.call(Reaction::Love))
                                    .child(HeartIcon::new())
                                    .child("Love"),
                            )
                            .child(ContextMenuSeparator::new())
                            .child(
                                ContextMenuItem::new()
                                    .on_click(move |_| on_quote.call(()))
                                    .child(QuoteIcon::new())
                                    .child("Quote in reply"),
                            )
                            .child(
                                ContextMenuItem::new()
                                    .on_click(move |_| on_pin.call(()))
                                    .map(|parent| {
                                        if message.is_pinned {
                                            return parent.child(PinOffIcon::new());
                                        }
                                        parent.child(PinIcon::new())
                                    })
                                    .child(pin_label),
                            )
                            .when(is_mine, |parent| {
                                parent.child(ContextMenuSeparator::new()).child(
                                    ContextMenuItem::new()
                                        .variant(ContextMenuItemVariant::Destructive)
                                        .on_click(move |_| on_delete.call(()))
                                        .child(Trash2Icon::new())
                                        .child("Delete for everyone"),
                                )
                            }),
                    ),
            )
    }
}

pub struct ContextMenu03 {
    key: Key,
}

component!(ContextMenu03);
ndekoui_gpui::default_new!(ContextMenu03);

#[allow(dead_code)]
impl ContextMenu03 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for ContextMenu03 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let messages = use_signal(window, cx, first_messages);
        let quote = use_signal(window, cx, || None::<String>);
        let draft = use_signal(window, cx, String::new);
        let update = {
            let messages = messages.clone();
            move |id: u32, change: fn(&mut Message)| {
                let mut listed = messages.write();
                let found = listed.iter_mut().find(|message| message.id == id);
                if let Some(message) = found {
                    change(message);
                }
            }
        };
        let react = {
            let messages = messages.clone();
            move |id: u32, reaction: Reaction| {
                let mut listed = messages.write();
                let found = listed.iter_mut().find(|message| message.id == id);
                if let Some(message) = found {
                    message.reaction = toggled_of(message.reaction, reaction);
                }
            }
        };
        let send = {
            let draft = draft.clone();
            let messages = messages.clone();
            let quote = quote.clone();
            move |_: FormEvent| {
                prevent_default();
                let text = draft.read().trim().to_string();
                if text.is_empty() {
                    return;
                }
                let id = next_id_of(&messages.read());
                let mut message = message_of(id, ME, &text);
                message.quote = quote.cloned();
                messages.write().push(message);
                draft.set(String::new());
                quote.set(None);
            }
        };
        let is_blank = draft.read().trim().is_empty();
        div()
            .look(card_look())
            .role(Role::Region)
            .aria_label("Conversation")
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_3())
                    .role(Role::List)
                    .children(messages.cloned().into_iter().map(|message| {
                        MessageRow::new(message.clone())
                            .key(message.id.to_string())
                            .on_react({
                                let message = message.clone();
                                let react = react.clone();
                                move |reaction: Reaction| react(message.id, reaction)
                            })
                            .on_quote({
                                let text = message.text.clone();
                                {
                                    let quote = quote.clone();
                                    move |_: ()| quote.set(Some(text.clone()))
                                }
                            })
                            .on_pin({
                                let message = message.clone();
                                let update = update.clone();
                                move |_| {
                                    update(message.id, |message| {
                                        message.is_pinned = !message.is_pinned
                                    })
                                }
                            })
                            .on_delete({
                                let messages = messages.clone();
                                move |_| messages.write().retain(|listed| listed.id != message.id)
                            })
                    })),
            )
            .child(control::form(
                send,
                div()
                    .look(Look::new().flex().flex_col().gap_2())
                    .when_some(quote(), |parent, text| {
                        parent.child(
                            div()
                                .look(
                                    Look::new()
                                        .bg(theme().foreground.opacity(0.04))
                                        .flex()
                                        .items_center()
                                        .gap_2()
                                        .rounded(theme().radius_md)
                                        .py_1()
                                        .pl_2p5()
                                        .pr_1()
                                        .transition(Moves::OPACITY, 150, Curve::Default)
                                        .starting(|look| look.opacity(0.0)),
                                )
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_color(theme().muted_foreground)
                                                .min_w_0()
                                                .flex_1()
                                                .truncate()
                                                .text_xs()
                                                .line_height(rems(1.0)),
                                        )
                                        .child(text),
                                )
                                .child(
                                    Button::new()
                                        .r#type("button")
                                        .variant(ButtonVariant::Ghost)
                                        .size(ButtonSize::IconSm)
                                        .aria_label("Remove the quote")
                                        .on_click(move |_| quote.set(None))
                                        .child(XIcon::new()),
                                ),
                        )
                    })
                    .child(
                        div()
                            .look(Look::new().flex().gap_2())
                            .child(
                                Input::new()
                                    .look(Look::new().flex_1())
                                    .aria_label("Reply")
                                    .placeholder("Write a reply")
                                    .value(draft())
                                    .on_value_change(move |next: String| draft.set(next)),
                            )
                            .child(
                                Button::new()
                                    .r#type("submit")
                                    .disabled(is_blank)
                                    .child("Send reply"),
                            ),
                    ),
            ))
    }
}
