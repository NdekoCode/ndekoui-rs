use gpui::Role;
use ndekoui_gpui::css::css_color;
use ndekoui_gpui::frames::use_box;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{ClockIcon, PinIcon, PinOffIcon};
use ndekoui_gpui::paint;
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::color_picker::{Color, ColorPicker, ColorSwatch};

use super::parts::surface::{card_look, color_of, enter_look, owned};

const MOST_RECENT: usize = 7;

const MOST_SAVED: usize = 7;

fn empty_slot_look() -> Look {
    Look::new()
        .size_6()
        .rounded(theme().radius_md)
        .border_1()
        .border_dashed()
        .border_color(theme().foreground.opacity(0.15))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Part {
    Sky,
    Hill,
    House,
    Roof,
}

impl Part {
    const ALL: [Self; 4] = [Self::Sky, Self::Hill, Self::House, Self::Roof];

    fn label(self) -> &'static str {
        match self {
            Self::Sky => "Sky",
            Self::Hill => "Hill",
            Self::House => "House",
            Self::Roof => "Roof",
        }
    }

    fn path(self) -> &'static str {
        match self {
            Self::Sky => "M0 0H200V110H0Z",
            Self::Hill => "M0 84C40 62 70 64 104 78S170 88 200 70V110H0Z",
            Self::House => "M84 50H128V88H84Z",
            Self::Roof => "M78 52L106 28L134 52Z",
        }
    }
}

const PICTURE_WIDTH: f32 = 200.0;

const PICTURE_HEIGHT: f32 = 110.0;

/// The box of each part, in the units of the picture: left, top, width, height.
fn frame_of(part: Part) -> [f32; 4] {
    match part {
        Part::Sky => [0.0, 0.0, 200.0, 110.0],
        Part::Hill => [0.0, 67.0, 200.0, 43.0],
        Part::House => [84.0, 50.0, 44.0, 38.0],
        Part::Roof => [78.0, 28.0, 56.0, 24.0],
    }
}

/// The two curves of the top of the hill, each one as four points.
const HILL_TOP: [[(f32, f32); 4]; 2] = [
    [(0.0, 84.0), (40.0, 62.0), (70.0, 64.0), (104.0, 78.0)],
    [(104.0, 78.0), (138.0, 92.0), (170.0, 88.0), (200.0, 70.0)],
];

const HILL_STEPS: u8 = 24;

fn curve_at(points: [(f32, f32); 4], share: f32) -> (f32, f32) {
    let rest = 1.0 - share;
    let weights = [
        rest * rest * rest,
        3.0 * rest * rest * share,
        3.0 * rest * share * share,
        share * share * share,
    ];
    let mut place = (0.0, 0.0);
    for (weight, (x, y)) in weights.into_iter().zip(points) {
        place.0 += weight * x;
        place.1 += weight * y;
    }
    place
}

fn hill_top_at(x: f32) -> f32 {
    let mut top = PICTURE_HEIGHT;
    for points in HILL_TOP {
        for step in 0..=HILL_STEPS {
            let share = f32::from(step) / f32::from(HILL_STEPS);
            let (reached, height) = curve_at(points, share);
            top = height;
            if reached >= x {
                return top;
            }
        }
    }
    top
}

fn is_in_roof(x: f32, y: f32) -> bool {
    let is_in_height = (28.0..=52.0).contains(&y);
    let half_width = (y - 28.0) * 28.0 / 24.0;
    let distance = (x - 106.0).abs();
    is_in_height && distance <= half_width
}

fn is_in_house(x: f32, y: f32) -> bool {
    let is_across = (84.0..=128.0).contains(&x);
    let is_down = (50.0..=88.0).contains(&y);
    is_across && is_down
}

/// The part drawn on top at that place of the picture.
fn part_at(x: f32, y: f32) -> usize {
    if is_in_roof(x, y) {
        return 3;
    }
    if is_in_house(x, y) {
        return 2;
    }
    if y >= hill_top_at(x) {
        return 1;
    }
    0
}

fn picture_look() -> Look {
    let mut look = Look::new().w_full();
    look.style().aspect_ratio = Some(PICTURE_WIDTH / PICTURE_HEIGHT);
    look
}

fn part_look(color: &str) -> Look {
    Look::new()
        .fill(css_color(color))
        .transition(Moves::COLORS | Moves::OPACITY, 150, Curve::Default)
        .when_data("hovered", |look| look.opacity(0.85))
        .when_data("focused", |look| {
            look.stroke(theme().ring).stroke_width(px(2.0))
        })
}

/// Where the keyboard finds a part. The pointer reads the picture itself.
fn part_button_look(part: Part) -> Look {
    let [left, top, width, height] = frame_of(part);
    Look::new()
        .pointer_events_none()
        .absolute()
        .left(relative(left / PICTURE_WIDTH))
        .top(relative(top / PICTURE_HEIGHT))
        .w(relative(width / PICTURE_WIDTH))
        .h(relative(height / PICTURE_HEIGHT))
}

type Picture = [Color; 4];

fn first_picture() -> Picture {
    [
        color_of("#BAE6FD"),
        color_of("#4D7C0F"),
        color_of("#FEF3C7"),
        color_of("#B45309"),
    ]
}

fn first_recent() -> Vec<String> {
    owned(&["#B45309", "#FEF3C7", "#4D7C0F", "#BAE6FD"])
}

fn used(recent: &[String], color: Color) -> Vec<String> {
    let hex = color.hex();
    let mut next = vec![hex.clone()];
    let older = recent
        .iter()
        .filter(|kept| !kept.eq_ignore_ascii_case(&hex));
    next.extend(older.cloned());
    next.truncate(MOST_RECENT);
    next
}

fn is_kept(colors: &[String], color: Color) -> bool {
    let hex = color.hex();
    colors.iter().any(|kept| kept.eq_ignore_ascii_case(&hex))
}

fn toggled(colors: &[String], color: Color) -> Vec<String> {
    let hex = color.hex();
    if is_kept(colors, color) {
        let others = colors
            .iter()
            .filter(|kept| !kept.eq_ignore_ascii_case(&hex));
        return others.cloned().collect();
    }
    let mut next = colors.to_vec();
    next.push(hex);
    next
}

struct SwatchRow {
    key: Key,
    label: &'static str,
    colors: Vec<String>,
    value: Color,
    on_pick: EventHandler<Color>,
}

component!(SwatchRow);

impl SwatchRow {
    #[track_caller]
    pub fn new(colors: Vec<String>, value: Color) -> Self {
        Self {
            key: Key::here(),
            label: "",
            colors,
            value,
            on_pick: Callback::new(|_| {}),
        }
    }

    pub fn label(mut self, label: &'static str) -> Self {
        self.label = label;
        self
    }

    pub fn on_pick(mut self, on_pick: impl Fn(Color) + 'static) -> Self {
        self.on_pick = Callback::new(on_pick);
        self
    }
}

impl RenderOnce for SwatchRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            label,
            colors,
            value,
            on_pick,
            ..
        } = self;

        let slots = MOST_RECENT.saturating_sub(colors.len());
        div()
            .look(Look::new().flex().flex_wrap().gap_1p5())
            .role(Role::Group)
            .aria_label(label)
            .children(colors.into_iter().map(|color| {
                div()
                    .id(color.clone())
                    .look(cn([Look::new().flex(), enter_look()]))
                    .child(
                        ColorSwatch::new()
                            .color(color.clone())
                            .is_selected(color.eq_ignore_ascii_case(&value.hex()))
                            .on_pick({
                                let on_pick = on_pick.clone();
                                move |next| on_pick.call(next)
                            }),
                    )
            }))
            .children((0..slots).map(|slot| {
                div()
                    .id(format!("slot-{slot}"))
                    .look(empty_slot_look())
                    .data("aria-hidden", true)
            }))
    }
}

pub struct ColorPicker07 {
    key: Key,
}

component!(ColorPicker07);
ndekoui_gpui::default_new!(ColorPicker07);

#[allow(dead_code)]
impl ColorPicker07 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for ColorPicker07 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let picture = use_signal(window, cx, first_picture);
        let color = use_signal(window, cx, || color_of("#B45309"));
        let recent = use_signal(window, cx, first_recent);
        let saved = use_signal(window, cx, || owned(&["#0369A1"]));
        let is_saved = is_kept(&saved.read(), color());
        let is_full = saved.read().len() >= MOST_SAVED;
        let hovered = use_signal(window, cx, || None::<usize>);
        let focused = use_signal(window, cx, || None::<usize>);
        let picture_box = use_box(window, cx);
        let parts = Part::ALL.into_iter().enumerate();
        let part_under = move |event: &html::PointerEvent| {
            let width = f32::from(picture_box.get()?.size.width);
            let place = event.element_coordinates();
            let unit = PICTURE_WIDTH / width;
            let x = place.x as f32 * unit;
            let y = place.y as f32 * unit;
            Some(part_at(x, y))
        };
        let paint = {
            let color = color.clone();
            let picture = picture.clone();
            let recent = recent.clone();
            move |index: usize| {
                let chosen = *color.peek();
                picture.write()[index] = chosen;
                let next = used(&recent.peek(), chosen);
                recent.set(next);
            }
        };
        div()
            .look(
                cn([
                    card_look(),
                    Look::new()
                        .grid()
                        .w_full()
                        .max_w(rems(42.0))
                        .gap_5()
                        .p_4()
                        .sm(|look| {
                            look.grid_columns(&[Track::Fr(1.0), Track::Rem(15.0)])
                        }),
                ]),
            )
            .role(Role::Region)
            .aria_label("Recent colors")
            .child(
                div()
                    .look(Look::new().flex().min_w_0().flex_col().gap_4())
                    .child(
                        html::tag()
                            .look(
                                Look::new()
                                    .ring(theme().hairline, theme().foreground.opacity(0.1))
                                    .relative()
                                    .w_full()
                                    .cursor_pointer()
                                    .overflow_hidden()
                                    .rounded(theme().radius_lg),
                            )
                            .role(Role::Group)
                            .aria_label("Picture to color")
                            .on_pointer_move(move |event| hovered.set(part_under(&event)))
                            .on_pointer_leave(move |_| hovered.set(None))
                            .on_pointer_up({
                                let paint = paint.clone();
                                move |event| {
                                    let Some(index) = part_under(&event) else {
                                        return;
                                    };
                                    paint(index);
                                }
                            })
                            .child(picture_box.probe())
                            .child(
                                paint::vector(PICTURE_WIDTH, PICTURE_HEIGHT)
                                    .look(picture_look())
                                    .shapes(parts.map(|(index, part)| {
                                        let color = picture.read()[index].hex();
                                        paint::path(part.path())
                                            .look(part_look(&color))
                                            .data("hovered", hovered() == Some(index))
                                            .data("focused", focused() == Some(index))
                                    })),
                            )
                            .children(Part::ALL.into_iter().enumerate().map(|(index, part)| {
                                let paint = paint.clone();
                                html::button()
                                    .key(index)
                                    .look(part_button_look(part))
                                    .aria_label(format!("Paint the {}", part.label()))
                                    .on_focus(move |()| focused.set(Some(index)))
                                    .on_blur(move |()| focused.set(None))
                                    .on_click(move |_| paint(index))
                            })),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(
                                "Choose a color, then press a shape. A color becomes recent once it is used.",
                            ),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().gap_1p5())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .flex()
                                            .items_center()
                                            .gap_1p5()
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child(ClockIcon::new().look(Look::new().size_3p5()))
                                    .child("Recent"),
                            )
                            .child(
                                SwatchRow::new(recent(), color())
                                    .label("Recent colors")
                                    .on_pick({
                                        let color = color.clone();
                                        move |next| color.set(next)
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
                                            .text_color(theme().muted_foreground)
                                            .flex()
                                            .items_center()
                                            .gap_1p5()
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child(PinIcon::new().look(Look::new().size_3p5()))
                                    .child("Kept"),
                            )
                            .child(
                                SwatchRow::new(saved(), color())
                                    .label("Kept colors")
                                    .on_pick({
                                        let color = color.clone();
                                        move |next| color.set(next)
                                    }),
                            ),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_3())
                    .child(
                        ColorPicker::new()
                            .value(color())
                            .show_alpha(false)
                            .on_value_change({
                                let color = color.clone();
                                move |next| color.set(next)
                            }),
                    )
                    .child(
                        Button::new()
                            .variant(ButtonVariant::Outline)
                            .size(ButtonSize::Sm)
                            .disabled(is_full && !is_saved)
                            .on_click({
                                let color = color.clone();
                                move |_| {
                                    let next = toggled(&saved.peek(), *color.peek());
                                    saved.set(next);
                                }
                            })
                            .map(|parent| {
                                if is_saved {
                                    return parent
                                        .child(PinOffIcon::new())
                                        .child(format!("Stop keeping {}", color().hex()));
                                }
                                parent
                                    .child(PinIcon::new())
                                    .child(format!("Keep {}", color().hex()))
                            }),
                    ),
            )
    }
}
