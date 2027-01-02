use gpui::Role;
use ndekoui_gpui::prelude::*;

use crate::components::core::motion_number::MotionNumber;
use crate::components::ui::avatar::Avatar;

#[derive(Clone, Debug, PartialEq)]
pub struct WaitlistPerson {
    pub id: String,
    pub name: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct StackEntry {
    pub id: String,
    pub name: String,
    pub is_arrival: bool,
    pub label: Option<String>,
}

impl StackEntry {
    pub fn of(person: &WaitlistPerson) -> Self {
        Self {
            id: person.id.clone(),
            name: person.name.clone(),
            is_arrival: false,
            label: None,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
struct StackItem {
    entry: StackEntry,
    slot: i32,
    is_hidden: bool,
}

pub const VISIBLE_AVATARS: usize = 4;

const LEAVER_SLOT: i32 = -1;

const FRONT_LAYER: i32 = 20;

fn avatar_look() -> Look {
    Look::new()
        .ring(px(2.0), theme().card)
        .absolute()
        .top_0()
        .left_0()
        .size_8()
        .using(|look, vars| look.translate_x(vars.px("at")))
        .transition(Moves::MOVE | Moves::OPACITY, 500, Curve::OutStrong)
        .when_data("hidden=true", |look| look.opacity(0.0))
}

fn arrival_look() -> Look {
    Look::new().starting(|look| {
        look.using(|look, vars| look.translate_x(vars.px("born")))
            .opacity(0.0)
    })
}

fn counter_look() -> Look {
    Look::new()
        .bg(theme().muted)
        .text_color(theme().muted_foreground)
        .ring(px(2.0), theme().card)
        .relative()
        .z(30)
        .using(|look, vars| look.ml(vars.px("step") * vars.number("visible")))
        .flex()
        .h_8()
        .min_w_8()
        .items_center()
        .justify_center()
        .rounded_full()
        .px_2p5()
        .text_xs()
        .line_height(rems(1.0))
        .font_weight(FontWeight::MEDIUM)
        .transition(Moves::SIZE, 500, Curve::OutStrong)
}

fn stack_style_of(visible: usize) -> Look {
    Look::new().var("step", rems(1.5)).var("visible", visible)
}

fn items_of(entries: &[StackEntry], leaver: Option<&WaitlistPerson>) -> Vec<StackItem> {
    let shown = entries.iter().take(VISIBLE_AVATARS + 1);
    let mut items: Vec<StackItem> = shown
        .zip(0..)
        .map(|(entry, slot)| StackItem {
            entry: entry.clone(),
            slot,
            is_hidden: slot >= VISIBLE_AVATARS as i32,
        })
        .collect();
    if let Some(leaver) = leaver {
        let gone = StackItem {
            entry: StackEntry::of(leaver),
            slot: LEAVER_SLOT,
            is_hidden: true,
        };
        items.push(gone);
    }
    items
}

fn slot_style_of(slot: i32) -> Look {
    let layer = FRONT_LAYER - slot;
    Look::new()
        .using(move |look, vars| {
            look.var("at", vars.px("step") * slot as f32)
                .var("born", vars.px("step") * LEAVER_SLOT as f32)
        })
        .z(layer as i32)
}

fn arrival_look_of(entry: &StackEntry) -> Look {
    if entry.is_arrival {
        return arrival_look();
    }
    Look::new()
}

fn unseen_if(is_hidden: bool) -> Option<&'static str> {
    if is_hidden {
        return Some("true");
    }
    None
}

fn label_of(entry: &StackEntry) -> String {
    let label = entry.label.clone();
    label.unwrap_or_else(|| entry.name.clone())
}

struct StackAvatar {
    key: Key,
    item: StackItem,
}

component!(StackAvatar);

impl StackAvatar {
    #[track_caller]
    pub fn new(item: StackItem) -> Self {
        Self {
            key: Key::here(),
            item,
        }
    }
}

impl RenderOnce for StackAvatar {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { item, .. } = self;

        let label = label_of(&item.entry);
        let look = cn([avatar_look(), arrival_look_of(&item.entry)]);
        let is_hidden = item.is_hidden;
        Avatar::new()
            .look(cn([slot_style_of(item.slot), look]))
            .seed(item.entry.name.clone())
            .role(Role::Image)
            .aria_label(label)
            .data("aria-hidden", unseen_if(is_hidden).is_some())
            .data("hidden", is_hidden)
            .data("hidden=true", is_hidden)
    }
}

pub struct WaitlistStack {
    key: Key,
    entries: Vec<StackEntry>,
    leaver: Option<WaitlistPerson>,
    count: f64,
    caption: &'static str,
}

component!(WaitlistStack);

#[allow(dead_code)]
impl WaitlistStack {
    #[track_caller]
    pub fn new(entries: Vec<StackEntry>) -> Self {
        Self {
            key: Key::here(),
            entries,
            leaver: None,
            count: 0.0,
            caption: "",
        }
    }

    pub fn leaver(mut self, leaver: WaitlistPerson) -> Self {
        self.leaver = Some(leaver);
        self
    }

    pub fn count(mut self, count: f64) -> Self {
        self.count = count;
        self
    }

    pub fn caption(mut self, caption: &'static str) -> Self {
        self.caption = caption;
        self
    }
}

impl RenderOnce for WaitlistStack {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            entries,
            leaver,
            count,
            caption,
            ..
        } = self;

        let items = items_of(&entries, leaver.as_ref());
        let visible = entries.len().min(VISIBLE_AVATARS);
        let shown = visible as f64;
        let hidden = count - shown;
        let others = hidden.max(0.0);
        div()
            .look(
                Look::new()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap_x_3()
                    .gap_y_1(),
            )
            .child(
                div()
                    .look(cn([
                        stack_style_of(visible),
                        Look::new().relative().flex().h_8().items_center(),
                    ]))
                    .role(Role::Group)
                    .aria_label("People on the waitlist")
                    .children(
                        items
                            .into_iter()
                            .map(|item| StackAvatar::new(item.clone()).key(item.entry.id.clone())),
                    )
                    .child(
                        div()
                            .look(counter_look())
                            .child(MotionNumber::new().value(others).prefix("+"))
                            .child(div().look(Look::new().sr_only()).child(" others")),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child(caption),
            )
    }
}
