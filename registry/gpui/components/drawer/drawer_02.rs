use gpui::Role;
use ndekoui_gpui::icons::{ArrowLeftIcon, MapPinIcon};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::{html, paint};

use crate::components::lib::words::count_of;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::drawer::{
    Drawer, DrawerBody, DrawerContent, DrawerDescription, DrawerHeader, DrawerTitle, DrawerTrigger,
};

fn frame_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .relative()
        .flex()
        .h_80()
        .w_full()
        .min_w_0()
        .max_w(rems(28.0))
        .flex_col()
        .justify_end()
        .overflow_hidden()
        .rounded(theme().radius_xl)
        .p_3()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
}

fn streets_look() -> Look {
    Look::new().absolute().inset_0().h_full().w_full()
}

fn pin_look() -> Look {
    Look::new()
        .bg(theme().card)
        .text_color(theme().foreground)
        .surface_raised()
        .absolute()
        .flex()
        .h_7()
        .translate(relative(-0.5), relative(-0.5))
        .cursor_pointer()
        .items_center()
        .gap_1()
        .rounded_full()
        .px_2()
        .text_xs()
        .line_height(rems(1.0))
        .font_weight(FontWeight::MEDIUM)
        .tabular()
        .transition(Moves::MOVE, 150, Curve::Default)
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.4)))
        .active(|look| look.scale(0.97))
}

fn pin_on_look() -> Look {
    Look::new()
        .bg(theme().primary)
        .text_color(theme().primary_foreground)
}

fn row_look() -> Look {
    Look::new()
        .flex()
        .w_full()
        .cursor_pointer()
        .items_center()
        .gap_3()
        .rounded(theme().radius_lg)
        .px_2()
        .py_2()
        .text_left()
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| look.bg(theme().foreground.opacity(0.04)))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

const SNAPS: [f64; 3] = [0.34, 0.6, 0.92];

const STREET_PATHS: [&str; 5] = [
    "M-10 70 L420 40",
    "M-10 190 L420 230",
    "M90 -10 L130 340",
    "M250 -10 L230 340",
    "M340 -10 L380 340",
];

#[derive(Clone, Copy, Debug)]
struct Dock {
    name: &'static str,
    street: &'static str,
    minutes: u32,
    bikes: u32,
    places: u32,
    pin: fn() -> Look,
}

const DOCKS: [Dock; 5] = [
    Dock {
        name: "Mill Bridge",
        street: "Weir Lane 4",
        minutes: 2,
        bikes: 7,
        places: 12,
        pin: || Look::new().left(relative(0.28)).top(relative(0.24)),
    },
    Dock {
        name: "Old Tannery",
        street: "Tanner Row 18",
        minutes: 4,
        bikes: 0,
        places: 10,
        pin: || Look::new().left(relative(0.62)).top(relative(0.18)),
    },
    Dock {
        name: "Harbour Steps",
        street: "Quay 2",
        minutes: 5,
        bikes: 3,
        places: 16,
        pin: || Look::new().left(relative(0.78)).top(relative(0.46)),
    },
    Dock {
        name: "Linden Square",
        street: "Linden Square 1",
        minutes: 7,
        bikes: 11,
        places: 14,
        pin: || Look::new().left_2_5().top(relative(0.52)),
    },
    Dock {
        name: "North Baths",
        street: "Pool Street 33",
        minutes: 9,
        bikes: 1,
        places: 8,
        pin: || Look::new().left(relative(0.16)).top(relative(0.64)),
    },
];

fn dock_of(name: Option<&'static str>) -> Option<Dock> {
    let name = name?;
    DOCKS.into_iter().find(|dock| dock.name == name)
}

fn bikes_text_of(dock: Dock) -> String {
    if dock.bikes == 0 {
        return "No bike now".to_string();
    }
    count_of(dock.bikes as usize, "bike", None)
}

fn tone_of(dock: Dock) -> BadgeVariant {
    match dock.bikes {
        0 => BadgeVariant::Secondary,
        1 | 2 => BadgeVariant::Warning,
        _ => BadgeVariant::Success,
    }
}

fn pin_look_of(is_picked: bool) -> Look {
    if is_picked {
        return pin_on_look();
    }
    Look::new()
}

fn reserve_label_of(is_held: bool) -> &'static str {
    if is_held {
        return "Release the bike";
    }
    "Hold a bike for 10 minutes"
}

fn detail_text_of(dock: Dock, is_held: bool) -> String {
    if is_held {
        return format!("One bike is held for you at {}.", dock.name);
    }
    let free = dock.places - dock.bikes;
    let places = count_of(free as usize, "free place", None);
    format!("{}, {places} to leave a bike.", bikes_text_of(dock))
}

pub struct Drawer02 {
    key: Key,
}

component!(Drawer02);
ndekoui_gpui::default_new!(Drawer02);

#[allow(dead_code)]
impl Drawer02 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Drawer02 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let is_open = use_signal(window, cx, || false);
        let picked = use_signal(window, cx, || None::<&'static str>);
        let held = use_signal(window, cx, || None::<&'static str>);
        let open_dock = {
            let is_open = is_open.clone();
            let picked = picked.clone();
            move |name: &'static str| {
                picked.set(Some(name));
                is_open.set(true);
            }
        };
        let hold = {
            let held = held.clone();
            move |name: &'static str| {
                let is_held = held() == Some(name);
                if is_held {
                    held.set(None);
                    return;
                }
                held.set(Some(name));
            }
        };
        let detail = dock_of(picked());
        div()
            .look(frame_look())
            .child(
                paint::vector(400.0, 320.0)
                    .look(streets_look())
                    .data("aria-hidden", true)
                    .stretched()
                    .shapes(
                        STREET_PATHS
                            .into_iter()
                            .map(|path| {
                                paint::path(path)
                                    .look(
                                        cn([
                                            Look::new().stroke_width(px(14.0)),
                                            Look::new().stroke(theme().foreground),
                                        ]),
                                    )
                                    .attribute("fill", "none")
                                    .attribute("stroke-opacity", "0.08")
                            }),
                    ),
            )
            .children(
                DOCKS
                    .into_iter()
                    .map(|dock| {
                        html::button()
                            .key(dock.name)
                            .look(
                                cn([
                                    cn([pin_look(), pin_look_of(held() == Some(dock.name))]),
                                    (dock.pin)(),
                                ]),
                            )
                            .aria_label(
                                format!("{}, {}", dock.name, bikes_text_of(dock)),
                            )
                            .on_click({
                                let dock = dock.clone();
                                let open_dock = open_dock.clone();
                                move |_| open_dock(dock.name)
                            })
                            .child(MapPinIcon::new().look(Look::new().size_3p5()))
                            .child(dock.bikes.to_string())
                    }),
            )
            .child(
                Drawer::new()
                    .open(is_open())
                    .on_open_change(move |next: bool| is_open.set(next))
                    .child(
                        DrawerTrigger::new()
                            .look(
                                cn([
                                    button_variants(
                                        ButtonVariant::Default,
                                        ButtonSize::Default,
                                    ),
                                    Look::new().relative(),
                                ]),
                            )
                            .child("List the docks nearby"),
                    )
                    .child(
                        DrawerContent::new()
                            .look(Look::new().max_w(rems(28.0)))
                            .snap_points(SNAPS.to_vec())
                            .default_snap(1)
                            .map(|parent| {
                                if let Some(dock) = detail {
                                    return parent
                                        .child(
                                            DrawerHeader::new()
                                                .child(
                                                    Button::new()
                                                        .look(Look::new().ml_neg_2().w_fit())
                                                        .variant(ButtonVariant::Ghost)
                                                        .size(ButtonSize::Sm)
                                                        .on_click(move |_| picked.set(None))
                                                        .child(ArrowLeftIcon::new())
                                                        .child("All docks"),
                                                )
                                                .child(DrawerTitle::new().child(dock.name))
                                                .child(
                                                    DrawerDescription::new()
                                                        .child(
                                                            format!("{}, {} min on foot", dock.street, dock.minutes),
                                                        ),
                                                ),
                                        )
                                        .child(
                                            DrawerBody::new()
                                                .look(Look::new().flex().flex_col().gap_4())
                                                .child(
                                                    div()
                                                        .look(Look::new().text_size(px(13.0)))
                                                        .child(detail_text_of(dock, held() == Some(dock.name))),
                                                )
                                                .child(
                                                    Button::new()
                                                        .disabled(dock.bikes == 0)
                                                        .on_click({
                                                            let dock = dock.clone();
                                                            move |_| hold(dock.name)
                                                        })
                                                        .child(reserve_label_of(held() == Some(dock.name))),
                                                ),
                                        );
                                }
                                parent
                                    .child(
                                        DrawerHeader::new()
                                            .child(DrawerTitle::new().child("Docks nearby"))
                                            .child(
                                                DrawerDescription::new()
                                                    .child("Drag the sheet up to see them all."),
                                            ),
                                    )
                                    .child(
                                        DrawerBody::new()
                                            .look(Look::new().px_3())
                                            .child(
                                                div()
                                                    .look(Look::new())
                                                    .role(Role::List)
                                                    .children(
                                                        DOCKS
                                                            .into_iter()
                                                            .map(|dock| {
                                                                div()
                                                                    .id(dock.name)
                                                                    .child(
                                                                        html::button()
                                                                            .look(row_look())
                                                                            .on_click({
                                                                                let dock = dock.clone();
                                                                                let picked = picked.clone();
                                                                                move |_| picked.set(Some(dock.name))
                                                                            })
                                                                            .child(
                                                                                div()
                                                                                    .look(Look::new().min_w_0().flex_1())
                                                                                    .child(
                                                                                        div()
                                                                                            .look(
                                                                                                Look::new()
                                                                                                    .block()
                                                                                                    .truncate()
                                                                                                    .text_size(px(13.0))
                                                                                                    .font_weight(FontWeight::MEDIUM),
                                                                                            )
                                                                                            .child(dock.name),
                                                                                    )
                                                                                    .child(
                                                                                        div()
                                                                                            .look(
                                                                                                Look::new()
                                                                                                    .text_color(theme().muted_foreground)
                                                                                                    .block()
                                                                                                    .truncate()
                                                                                                    .text_xs()
                                                                                                    .line_height(rems(1.0)),
                                                                                            )
                                                                                            .child(dock.street),
                                                                                    ),
                                                                            )
                                                                            .child(
                                                                                Badge::new()
                                                                                    .variant(tone_of(dock))
                                                                                    .child(bikes_text_of(dock)),
                                                                            )
                                                                            .child(
                                                                                div()
                                                                                    .look(
                                                                                        Look::new()
                                                                                            .text_color(theme().muted_foreground)
                                                                                            .w_10()
                                                                                            .text_right()
                                                                                            .text_xs()
                                                                                            .line_height(rems(1.0))
                                                                                            .tabular(),
                                                                                    )
                                                                                    .child(format!("{} min", dock.minutes)),
                                                                            ),
                                                                    )
                                                            }),
                                                    ),
                                            ),
                                    )
                            }),
                    ),
            )
    }
}
