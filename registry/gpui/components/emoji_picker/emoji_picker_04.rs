use gpui::Role;
use ndekoui_gpui::css::css_color;
use ndekoui_gpui::drawing::Roots;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{
    BookOpenIcon, BoxIcon, CalendarIcon, ChartBarIcon, CompassIcon, FileTextIcon,
    FlipHorizontalIcon, HeartIcon, Icon, LeafIcon, LightbulbIcon, MapPinIcon, MusicIcon,
    PackageIcon, RocketIcon, ShieldIcon, ShuffleIcon, StarIcon, StoreIcon, TargetIcon, Trash2Icon,
    TruckIcon, UsersIcon, WalletIcon, ZapIcon,
};
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::popover::{
    Align, OpenChangeReason, Popover, PopoverContent, PopoverTrigger,
};
use crate::components::ui::segments::{Segment, Segments};

use super::parts::emojis::all_emojis;
use super::parts::picker::{EmojiPicker, use_picker_memory};

const ICONS: [(&str, Icon); 23] = [
    ("Page", FileTextIcon),
    ("Book", BookOpenIcon),
    ("Calendar", CalendarIcon),
    ("Chart", ChartBarIcon),
    ("Compass", CompassIcon),
    ("Box", BoxIcon),
    ("Package", PackageIcon),
    ("Truck", TruckIcon),
    ("Store", StoreIcon),
    ("Wallet", WalletIcon),
    ("Users", UsersIcon),
    ("Target", TargetIcon),
    ("Rocket", RocketIcon),
    ("Idea", LightbulbIcon),
    ("Leaf", LeafIcon),
    ("Heart", HeartIcon),
    ("Star", StarIcon),
    ("Energy", ZapIcon),
    ("Shield", ShieldIcon),
    ("Place", MapPinIcon),
    ("Music", MusicIcon),
    ("Mirror", FlipHorizontalIcon),
    ("Mix", ShuffleIcon),
];

const INKS: [(&str, &str); 6] = [
    ("Plain", "var(--foreground)"),
    ("First", "var(--series-1)"),
    ("Second", "var(--series-2)"),
    ("Third", "var(--series-3)"),
    ("Fourth", "var(--series-4)"),
    ("Fifth", "var(--series-5)"),
];

const RANDOM_STEP: usize = 37;

fn page_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .flex()
        .w_full()
        .min_w_0()
        .max_w(rems(32.0))
        .flex_col()
        .gap_4()
        .rounded(theme().radius_xl)
        .p_6()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
}

fn face_look() -> Look {
    Look::new()
        .ml_neg_2()
        .flex()
        .size_16()
        .cursor_pointer()
        .items_center()
        .justify_center()
        .rounded(theme().radius_xl)
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| look.bg(theme().foreground.opacity(0.05)))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.4)))
        .when_data("popup-open", |look| {
            look.bg(theme().foreground.opacity(0.05))
        })
}

fn glyph_look() -> Look {
    Look::new()
        .flex()
        .items_center()
        .justify_center()
        .text_size(rems(3.0))
        .line_height(relative(1.0))
        .transition(Moves::OPACITY | Moves::MOVE, 200, Curve::OutStrong)
        .starting(|look| look.scale(0.75).opacity(0.0))
        .svg_look(|look| look.size_11())
}

fn icon_cell_look() -> Look {
    Look::new()
        .flex()
        .aspect_square()
        .cursor_pointer()
        .items_center()
        .justify_center()
        .rounded(theme().radius_md)
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| look.bg(theme().foreground.opacity(0.06)))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.4)))
        .when_data("aria-pressed", |look| {
            look.bg(theme().foreground.opacity(0.08))
        })
        .svg_look(|look| look.size_5())
}

fn ink_look() -> Look {
    Look::new()
        .flex()
        .size_6()
        .cursor_pointer()
        .items_center()
        .justify_center()
        .rounded_full()
        .ring(px(2.0), transparent_black())
        .transition(Moves::SHADOW, 150, Curve::Default)
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.4)))
        .when_data("aria-checked", |look| {
            look.ring_color(theme().foreground.opacity(0.6))
        })
}

#[derive(Clone, Debug, PartialEq)]
enum Face {
    None,
    Emoji(String),
    Icon(usize),
}

fn kinds() -> Vec<Segment> {
    vec![
        Segment::new("emoji", "Emoji"),
        Segment::new("icon", "Icons"),
    ]
}

fn emoji_after(step: usize) -> String {
    let count = all_emojis().count();
    let index = step * RANDOM_STEP % count;
    let mut emojis = all_emojis();
    let emoji = emojis.nth(index);
    emoji
        .map(|emoji| emoji.glyph.to_string())
        .unwrap_or_default()
}

fn random_face_of(kind: &str, step: usize) -> Face {
    if kind == "icon" {
        return Face::Icon(step * RANDOM_STEP % ICONS.len());
    }
    Face::Emoji(emoji_after(step))
}

fn trigger_label_of(face: &Face) -> &'static str {
    if *face == Face::None {
        return "Add an icon to the page";
    }
    "Change the icon of the page"
}

fn ink_style_of(ink: usize) -> Look {
    let (_, color) = INKS[ink];
    Look::new().text_color(css_color(color))
}

fn swatch_style_of(color: &str) -> Look {
    Look::new().bg(css_color(color))
}

fn icon_view(index: usize) -> AnyElement {
    let (_, icon) = ICONS[index];
    icon.draw().into_any_element()
}

fn face_view(face: &Face, ink: usize) -> Roots {
    match face {
        Face::None => Roots::new().child(
            div()
                .look(cn([
                    glyph_look(),
                    Look::new().text_color(theme().muted_foreground.opacity(0.5)),
                ]))
                .child(FileTextIcon::new()),
        ),
        Face::Emoji(glyph) => Roots::new().children(
            [glyph.clone()]
                .into_iter()
                .map(|glyph| div().id(glyph.clone()).look(glyph_look()).child(glyph)),
        ),
        Face::Icon(index) => Roots::new().children([*index].into_iter().map(|index| {
            div()
                .id(index)
                .look(cn([glyph_look(), ink_style_of(ink)]))
                .child(icon_view(index))
        })),
    }
}

struct IconShelf {
    key: Key,
    face: Signal<Face>,
    ink: Signal<usize>,
    on_pick: EventHandler<usize>,
}

component!(IconShelf);

impl IconShelf {
    #[track_caller]
    pub fn new(face: Signal<Face>, ink: Signal<usize>) -> Self {
        Self {
            key: Key::here(),
            face,
            ink,
            on_pick: Callback::new(|_| {}),
        }
    }

    pub fn on_pick(mut self, on_pick: impl Fn(usize) + 'static) -> Self {
        self.on_pick = Callback::new(on_pick);
        self
    }
}

impl RenderOnce for IconShelf {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            face, ink, on_pick, ..
        } = self;

        let ink = ink;
        div()
            .look(Look::new().flex().flex_col().gap_3().p_3())
            .child(
                div()
                    .look(Look::new().flex().items_center().justify_between())
                    .role(Role::RadioGroup)
                    .aria_label("Colour")
                    .children(INKS.into_iter().enumerate().map(|(index, (label, color))| {
                        html::button()
                            .key(label)
                            .look(ink_look())
                            .role(Role::RadioButton)
                            .aria_label(format!("{label} colour"))
                            .aria_checked(ink() == index)
                            .on_click({
                                let ink = ink.clone();
                                move |_| ink.set(index)
                            })
                            .child(div().look(cn([
                                Look::new().size_4().rounded_full(),
                                swatch_style_of(color),
                            ])))
                    })),
            )
            .child(
                div()
                    .look(cn([
                        Look::new().grid().grid_cols(7).gap_1(),
                        ink_style_of(ink()),
                    ]))
                    .children(ICONS.into_iter().enumerate().map(|(index, (label, _))| {
                        html::button()
                            .key(label)
                            .look(icon_cell_look())
                            .aria_label(label)
                            .aria_pressed(face() == Face::Icon(index))
                            .on_click({
                                let index = index.clone();
                                let on_pick = on_pick.clone();
                                move |_| on_pick.call(index)
                            })
                            .child(icon_view(index))
                    })),
            )
    }
}

pub struct EmojiPicker04 {
    key: Key,
}

component!(EmojiPicker04);
ndekoui_gpui::default_new!(EmojiPicker04);

#[allow(dead_code)]
impl EmojiPicker04 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for EmojiPicker04 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let memory = use_picker_memory(window, cx);
        let face = use_signal(window, cx, || Face::Emoji("🌱".to_string()));
        let kind = use_signal(window, cx, || "emoji".to_string());
        let ink = use_signal(window, cx, || 1_usize);
        let step = use_signal(window, cx, || 1_usize);
        let is_open = use_signal(window, cx, || false);
        let shows_icons = kind() == "icon";
        let has_face = face() != Face::None;
        let wear = {
            let face = face.clone();
            let is_open = is_open.clone();
            move |next: Face| {
                face.set(next);
                is_open.set(false);
            }
        };
        let shuffle = {
            let face = face.clone();
            let kind = kind.clone();
            move |_| {
                let next = random_face_of(&kind.peek(), step());
                face.set(next);
                *step.write() += 1;
            }
        };
        div()
            .look(page_look())
            .child(
                Popover::new()
                    .open(is_open())
                    .on_open_change(move |(open, _): (bool, OpenChangeReason)| {
                        is_open.set(open)
                    })
                    .child(
                        PopoverTrigger::new()
                            .look(face_look())
                            .aria_label(trigger_label_of(&face.read()))
                            .children(face_view(&face.read(), ink())),
                    )
                    .child(
                        PopoverContent::new()
                            .look(
                                Look::new()
                                    .w(rems(19.0))
                                    .max_w(vw(100.0) + px(-32.0))
                                    .overflow_hidden()
                                    .p_0(),
                            )
                            .align(Align::Start)
                            .child(
                                div()
                                    .look(
                                        Look::new().flex().items_center().gap_1().p_2().pb_0(),
                                    )
                                    .child(
                                        Segments::new()
                                            .label("Kind of icon")
                                            .value(kind())
                                            .segments(kinds())
                                            .on_value_change(move |next| kind.set(next)),
                                    )
                                    .child(
                                        Button::new()
                                            .look(Look::new().ml_auto())
                                            .variant(ButtonVariant::Ghost)
                                            .size(ButtonSize::IconSm)
                                            .aria_label("Pick one at random")
                                            .on_click(shuffle)
                                            .child(ShuffleIcon::new()),
                                    )
                                    .child(
                                        Button::new()
                                            .variant(ButtonVariant::Ghost)
                                            .size(ButtonSize::IconSm)
                                            .aria_label("Remove the icon")
                                            .disabled(!has_face)
                                            .on_click({
                                                let wear = wear.clone();
                                                move |_| wear(Face::None)
                                            })
                                            .child(Trash2Icon::new()),
                                    ),
                            )
                            .map(|parent| {
                                if shows_icons {
                                    return parent
                                        .child(
                                            IconShelf::new(face, ink)
                                                .on_pick(move |index| wear(Face::Icon(index))),
                                        );
                                }
                                parent
                                    .child(
                                        EmojiPicker::new(memory)
                                            .on_pick(move |glyph| wear(Face::Emoji(glyph))),
                                    )
                            }),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_1p5())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_2xl()
                                    .line_height(rems(2.0))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .balance(),
                            )
                            .child("Garden plan for spring"),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_size(px(13.0)),
                            )
                            .child(
                                "What goes in the ground, bed by bed, and who waters it. The icon above follows the page into the sidebar and the links to it.",
                            ),
                    ),
            )
    }
}
