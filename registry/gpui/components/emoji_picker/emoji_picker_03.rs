use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::SmileIcon;
use ndekoui_gpui::prelude::*;

use crate::components::ui::avatar::Avatar;
use crate::components::ui::popover::{
    Align, OpenChangeReason, Popover, PopoverContent, PopoverTrigger, Side,
};

use super::parts::emojis::{name_of, without_tone};
use super::parts::picker::{EmojiPicker, PickerMemory, use_picker_memory};

const YOU: &str = "You";

fn card_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .flex()
        .w_full()
        .min_w_0()
        .max_w(rems(32.0))
        .flex_col()
        .gap_1()
        .rounded(theme().radius_xl)
        .p_2()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
}

fn message_look() -> Look {
    Look::new()
        .group("message")
        .relative()
        .flex()
        .gap_3()
        .rounded(theme().radius_lg)
        .p_2()
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| look.bg(theme().foreground.opacity(0.025)))
}

fn tools_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .surface_raised()
        .absolute()
        .top_neg_2()
        .right_2()
        .flex()
        .size_7()
        .cursor_pointer()
        .items_center()
        .justify_center()
        .rounded_full()
        .opacity(0.0)
        .transition(Moves::OPACITY, 150, Curve::Default)
        .group_focus_within("message", |look| look.opacity(1.0))
        .group_hover("message", |look| look.opacity(1.0))
        .hover(|look| look.text_color(theme().foreground))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.4)))
        .when_data("popup-open", |look| look.opacity(1.0))
        .svg_look(|look| look.size_4())
}

fn chip_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.05))
        .flex()
        .h_7()
        .cursor_pointer()
        .items_center()
        .gap_1p5()
        .rounded_full()
        .px_2()
        .text_xs()
        .line_height(rems(1.0))
        .tabular()
        .transition(
            Moves::COLORS | Moves::OPACITY | Moves::MOVE,
            200,
            Curve::OutStrong,
        )
        .hover(|look| look.bg(theme().foreground.opacity(0.08)))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.4)))
        .active(|look| look.scale(0.95))
        .when_data("aria-pressed", |look| {
            look.bg(theme().primary.opacity(0.12))
                .text_color(theme().primary_ink)
        })
        .motion_reduce(|look| look.transition_moves(Moves::COLORS))
        .starting(|look| look.scale(0.8).opacity(0.0))
}

fn who_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .h_7()
        .cursor_pointer()
        .rounded(theme().radius_md)
        .px_1p5()
        .text_xs()
        .line_height(rems(1.0))
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| look.text_color(theme().foreground))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.4)))
}

#[derive(Clone, Debug, PartialEq)]
struct Reaction {
    glyph: String,
    people: Vec<&'static str>,
}

#[derive(Clone, Debug, PartialEq)]
struct Message {
    author: &'static str,
    time: &'static str,
    text: &'static str,
    reactions: Vec<Reaction>,
}

fn reaction(glyph: &str, people: &[&'static str]) -> Reaction {
    Reaction {
        glyph: glyph.to_string(),
        people: people.to_vec(),
    }
}

fn first_messages() -> Vec<Message> {
    vec![
        Message {
            author: "Ines Varga",
            time: "09:12",
            text: "The new crates fit the van in one row. We can load twelve orders instead of eight.",
            reactions: vec![
                reaction("🎉", &["Milo Brandt", "Suri Okafor", "Tove Lindahl"]),
                reaction("👀", &["Suri Okafor"]),
            ],
        },
        Message {
            author: "Milo Brandt",
            time: "09:15",
            text: "I will take the first run to the coast on Thursday.",
            reactions: vec![reaction("👍", &["Ines Varga"])],
        },
        Message {
            author: "Suri Okafor",
            time: "09:21",
            text: "Can someone check the straps before then?",
            reactions: Vec::new(),
        },
    ]
}

fn toggle_person(message: &mut Message, glyph: &str) {
    let base = without_tone(glyph);
    let mut known = message.reactions.iter_mut();
    let found = known.find(|reaction| without_tone(&reaction.glyph) == base);
    let Some(found) = found else {
        message.reactions.push(reaction(glyph, &[YOU]));
        return;
    };
    if found.people.contains(&YOU) {
        found.people.retain(|person| *person != YOU);
    } else {
        found.people.push(YOU);
    }
    message
        .reactions
        .retain(|reaction| !reaction.people.is_empty());
}

fn is_yours(reaction: &Reaction) -> bool {
    reaction.people.contains(&YOU)
}

fn chip_label_of(reaction: &Reaction) -> String {
    let name = name_of(&reaction.glyph);
    let people = reaction.people.join(", ");
    format!("{name}: {people}")
}

fn people_in(message: &Message) -> Vec<(&'static str, String)> {
    let mut people: Vec<(&'static str, String)> = Vec::new();
    for reaction in &message.reactions {
        for person in &reaction.people {
            let known = people.iter_mut().find(|(name, _)| name == person);
            match known {
                Some((_, glyphs)) => glyphs.push_str(&reaction.glyph),
                None => people.push((*person, reaction.glyph.clone())),
            }
        }
    }
    people
}

struct AddReaction {
    key: Key,
    memory: PickerMemory,
    author: &'static str,
    on_pick: EventHandler<String>,
}

component!(AddReaction);

impl AddReaction {
    #[track_caller]
    pub fn new(memory: PickerMemory) -> Self {
        Self {
            key: Key::here(),
            memory,
            author: "",
            on_pick: Callback::new(|_| {}),
        }
    }

    pub fn author(mut self, author: &'static str) -> Self {
        self.author = author;
        self
    }

    pub fn on_pick(mut self, on_pick: impl Fn(String) + 'static) -> Self {
        self.on_pick = Callback::new(on_pick);
        self
    }
}

impl RenderOnce for AddReaction {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            memory,
            author,
            on_pick,
            ..
        } = self;

        let is_open = use_signal(window, cx, || false);
        Popover::new()
            .open(is_open())
            .on_open_change({
                let is_open = is_open.clone();
                move |(open, _): (bool, OpenChangeReason)| is_open.set(open)
            })
            .child(
                PopoverTrigger::new()
                    .look(tools_look())
                    .aria_label(format!("React to {author}"))
                    .child(SmileIcon::new()),
            )
            .child(
                PopoverContent::new()
                    .look(Look::new().w_auto().max_w_auto().overflow_hidden().p_0())
                    .side(Side::Top)
                    .align(Align::End)
                    .child(EmojiPicker::new(memory).on_pick(move |glyph: String| {
                        is_open.set(false);
                        on_pick.call(glyph);
                    })),
            )
    }
}

fn who_view(message: &Message) -> AnyElement {
    let people = people_in(message);
    Popover::new()
        .child(PopoverTrigger::new().look(who_look()).child("Who reacted"))
        .child(
            PopoverContent::new()
                .look(Look::new().w_56().p_2())
                .side(Side::Top)
                .align(Align::Start)
                .child(
                    div()
                        .look(Look::new().flex().flex_col())
                        .role(Role::List)
                        .aria_label("People who reacted")
                        .children(people.into_iter().map(|(name, glyphs)| {
                            div()
                                .id(name)
                                .look(
                                    Look::new()
                                        .flex()
                                        .h_8()
                                        .items_center()
                                        .gap_2()
                                        .px_1()
                                        .text_size(px(13.0)),
                                )
                                .child(Avatar::new().look(Look::new().size_5()).seed(name))
                                .child(
                                    div()
                                        .look(Look::new().min_w_0().flex_1().truncate())
                                        .child(name),
                                )
                                .child(
                                    div()
                                        .look(Look::new().text_base().line_height(relative(1.0)))
                                        .child(glyphs),
                                )
                        })),
                ),
        )
        .into_any_element()
}

fn message_view(
    index: usize,
    message: &Message,
    memory: PickerMemory,
    messages: Signal<Vec<Message>>,
) -> AnyElement {
    let has_reactions = !message.reactions.is_empty();
    div()
        .id(index)
        .look(message_look())
        .child(
            Avatar::new()
                .look(Look::new().mt_0p5().size_8().flex_shrink_0())
                .seed(message.author),
        )
        .child(
            div()
                .look(Look::new().flex().min_w_0().flex_1().flex_col().gap_1p5())
                .child(
                    div()
                        .look(Look::new().flex().items_baseline().gap_2())
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .truncate()
                                        .text_size(px(13.0))
                                        .font_weight(FontWeight::MEDIUM),
                                )
                                .child(message.author),
                        )
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .text_xs()
                                        .line_height(rems(1.0))
                                        .tabular(),
                                )
                                .child(message.time),
                        ),
                )
                .child(
                    div()
                        .look(Look::new().text_size(px(13.0)))
                        .child(message.text),
                )
                .when(has_reactions, |parent| {
                    parent.child(
                        div()
                            .look(Look::new().flex().flex_wrap().items_center().gap_1())
                            .children(message.reactions.clone().into_iter().map(|reaction| {
                                html::button()
                                    .key(reaction.glyph.clone())
                                    .look(chip_look())
                                    .aria_pressed(is_yours(&reaction))
                                    .aria_label(chip_label_of(&reaction))
                                    .title(chip_label_of(&reaction))
                                    .on_click({
                                        let glyph = reaction.glyph.clone();
                                        {
                                            let index = index.clone();
                                            let messages = messages.clone();
                                            move |_| {
                                                toggle_person(&mut messages.write()[index], &glyph)
                                            }
                                        }
                                    })
                                    .child(
                                        div()
                                            .look(
                                                Look::new().text_base().line_height(relative(1.0)),
                                            )
                                            .child(reaction.glyph.clone()),
                                    )
                                    .child(reaction.people.len().to_string())
                            }))
                            .child(who_view(message)),
                    )
                }),
        )
        .child(
            AddReaction::new(memory)
                .author(message.author)
                .on_pick(move |glyph: String| toggle_person(&mut messages.write()[index], &glyph)),
        )
        .into_any_element()
}

pub struct EmojiPicker03 {
    key: Key,
}

component!(EmojiPicker03);
ndekoui_gpui::default_new!(EmojiPicker03);

#[allow(dead_code)]
impl EmojiPicker03 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for EmojiPicker03 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let memory = use_picker_memory(window, cx);
        let messages = use_signal(window, cx, first_messages);
        let drawn = messages();
        div()
            .look(card_look())
            .role(Role::List)
            .aria_label("Messages")
            .children(
                drawn
                    .iter()
                    .enumerate()
                    .map(|(index, message)| message_view(index, message, memory, messages)),
            )
    }
}
