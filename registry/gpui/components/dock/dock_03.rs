use gpui::{ClickEvent, KeyDownEvent, Role};
use ndekoui_gpui::control::stop_propagation;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{
    HouseIcon, Icon, InboxIcon, ListChecksIcon, MailIcon, PlusIcon, ShoppingBagIcon, UserRoundIcon,
};
use ndekoui_gpui::prelude::*;

use crate::components::ui::page_moves::focus_on;

fn phone_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .relative()
        .flex()
        .h(rems(30.0))
        .w_full()
        .min_w_0()
        .max_w_80()
        .flex_col()
        .overflow_hidden()
        .rounded(theme().radius_2xl)
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
}

fn bar_look() -> Look {
    Look::new()
        .surface_raised()
        .absolute()
        .left_3()
        .right_3()
        .bottom_3()
        .z(20)
        .grid()
        .h(rems(3.5))
        .grid_cols(5)
        .items_center()
        .rounded_full()
        .px_1()
}

fn tab_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .relative()
        .mx_auto()
        .flex()
        .size_11()
        .cursor_pointer()
        .items_center()
        .justify_center()
        .rounded_full()
        .transition(Moves::COLORS | Moves::MOVE, 150, Curve::Default)
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.4)))
        .active(|look| look.scale(0.9))
        .when_data("aria-current=page", |look| {
            look.text_color(theme().primary_ink)
        })
        .motion_reduce(|look| look.transition_moves(Moves::COLORS))
        .svg_look(|look| look.size_5())
}

fn mark_look() -> Look {
    Look::new()
        .bg(theme().primary)
        .absolute()
        .bottom_1()
        .h_1()
        .w_4()
        .rounded_full()
        .transition(Moves::OPACITY | Moves::MOVE, 200, Curve::Default)
        .starting(|look| look.scale_x(0.0).opacity(0.0))
}

fn count_look() -> Look {
    Look::new()
        .bg(theme().primary)
        .text_color(theme().primary_foreground)
        .absolute()
        .top_0p5()
        .right_0()
        .flex()
        .h_4()
        .min_w_4()
        .items_center()
        .justify_center()
        .rounded_full()
        .px_1()
        .text_size(px(10.0))
        .font_weight(FontWeight::SEMIBOLD)
        .tabular()
}

fn create_look() -> Look {
    Look::new()
        .bg(theme().primary)
        .text_color(theme().primary_foreground)
        .mx_auto()
        .flex()
        .size_11()
        .cursor_pointer()
        .items_center()
        .justify_center()
        .rounded_full()
        .transition(Moves::MOVE, 200, Curve::OutStrong)
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.4)))
        .active(|look| look.scale(0.9))
        .when_data("aria-expanded", |look| look.rotate(45.0))
        .motion_reduce(|look| look.no_transition())
        .svg_look(|look| look.size_5())
}

fn veil_look() -> Look {
    Look::new()
        .bg(theme().background.opacity(0.7))
        .absolute()
        .inset_0()
        .z(10)
        .transition(Moves::OPACITY, 200, Curve::Default)
        .starting(|look| look.opacity(0.0))
}

fn choice_look() -> Look {
    Look::new()
        .surface_raised()
        .flex()
        .h_11()
        .w(rems(13.0))
        .cursor_pointer()
        .items_center()
        .gap_3()
        .rounded_full()
        .px_4()
        .text_size(px(13.0))
        .font_weight(FontWeight::MEDIUM)
        .transition(Moves::OPACITY | Moves::MOVE, 200, Curve::OutStrong)
        .hover(|look| look.bg(theme().foreground.opacity(0.03)))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.4)))
        .motion_reduce(|look| look.transition_moves(Moves::OPACITY))
        .starting(|look| look.translate_y(rems(1.5)).opacity(0.0))
        .svg_look(|look| look.size_4())
}

struct Place {
    name: &'static str,
    icon: Icon,
    lines: &'static [&'static str],
}

const PLACES: [Place; 4] = [
    Place {
        name: "Today",
        icon: HouseIcon,
        lines: &["Bake the rye order", "Call the mill", "Close at six"],
    },
    Place {
        name: "Orders",
        icon: ShoppingBagIcon,
        lines: &["Harbor Row, 40 loaves", "Pinecrest, 12 loaves"],
    },
    Place {
        name: "Inbox",
        icon: InboxIcon,
        lines: &[
            "Milo asks about Thursday",
            "The mill sent a price",
            "A thank you note",
        ],
    },
    Place {
        name: "Profile",
        icon: UserRoundIcon,
        lines: &["Ines Varga", "Morning shift"],
    },
];

struct Creation {
    name: &'static str,
    icon: Icon,
    place: usize,
}

const CREATIONS: [Creation; 3] = [
    Creation {
        name: "New order",
        icon: ShoppingBagIcon,
        place: 1,
    },
    Creation {
        name: "New message",
        icon: MailIcon,
        place: 2,
    },
    Creation {
        name: "New task",
        icon: ListChecksIcon,
        place: 0,
    },
];

const INBOX: usize = 2;

#[derive(Clone, Debug, PartialEq)]
struct Phone {
    place: usize,
    unread: usize,
    is_creating: bool,
    added: Vec<(usize, &'static str)>,
}

impl Phone {
    fn new() -> Self {
        Self {
            place: 0,
            unread: 3,
            is_creating: false,
            added: Vec::new(),
        }
    }

    fn visit(&mut self, place: usize) {
        self.place = place;
        self.is_creating = false;
        if place == INBOX {
            self.unread = 0;
        }
    }

    fn create(&mut self, index: usize) {
        let creation = &CREATIONS[index];
        self.added.push((creation.place, creation.name));
        self.visit(creation.place);
    }

    fn lines(&self) -> Vec<(usize, &'static str)> {
        let own = PLACES[self.place].lines.iter().copied();
        let added = self.added.iter().filter(|(place, _)| *place == self.place);
        let added = added.map(|(_, name)| *name);
        own.chain(added).enumerate().collect()
    }

    fn badge_of(&self, place: usize) -> usize {
        if place == INBOX {
            return self.unread;
        }
        0
    }
}

fn current_of(is_current: bool) -> Option<&'static str> {
    is_current.then_some("page")
}

fn tab_label_of(place: usize, unread: usize) -> String {
    let name = PLACES[place].name;
    if unread == 0 {
        return name.to_string();
    }
    format!("{name}, {unread} unread")
}

fn create_label_of(is_open: bool) -> &'static str {
    if is_open {
        return "Close the menu";
    }
    "Create"
}

fn delay_style_of(index: usize) -> Look {
    let steps_from_button = CREATIONS.len() - 1 - index;
    let delay = steps_from_button * 40;
    Look::new().transition_delay(delay as u64)
}

struct PlaceTab {
    key: Key,
    index: usize,
    phone: Signal<Phone>,
}

component!(PlaceTab);

impl PlaceTab {
    #[track_caller]
    pub fn new(phone: Signal<Phone>) -> Self {
        Self {
            key: Key::here(),
            index: 0,
            phone,
        }
    }

    pub fn index(mut self, index: usize) -> Self {
        self.index = index;
        self
    }
}

impl RenderOnce for PlaceTab {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { index, phone, .. } = self;

        html::button()
            .look(tab_look())
            .aria_label(tab_label_of(index, phone.read().badge_of(index)))
            .when_some(current_of(phone.read().place == index), |parent, text| {
                parent.aria_current(text)
            })
            .on_click({
                let index = index.clone();
                let phone = phone.clone();
                move |_| phone.write().visit(index)
            })
            .child((PLACES[index].icon).draw().into_any_element())
            .when(phone.read().place == index, |parent| {
                parent.child(div().look(mark_look()).data("aria-hidden", true))
            })
            .when(phone.read().badge_of(index) > 0, |parent| {
                parent.child(
                    div()
                        .look(count_look())
                        .data("aria-hidden", true)
                        .child(phone.read().badge_of(index).to_string()),
                )
            })
    }
}

pub struct Dock03 {
    key: Key,
}

component!(Dock03);
ndekoui_gpui::default_new!(Dock03);

#[allow(dead_code)]
impl Dock03 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Dock03 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let phone = use_signal(window, cx, Phone::new);
        let id = use_id(window, cx);
        let create_id = use_signal(window, cx, || id);
        let press_key = {
            let create_id = create_id.clone();
            let phone = phone.clone();
            move |event: KeyDownEvent| {
                let is_closing =
                    html::key_of(&event).to_string() == "Escape" && phone.peek().is_creating;
                if is_closing {
                    stop_propagation();
                    phone.write().is_creating = false;
                    focus_on(&create_id.peek());
                }
            }
        };
        let toggle = {
            let phone = phone.clone();
            move |_: ClickEvent| {
                let is_creating = phone.peek().is_creating;
                phone.write().is_creating = !is_creating;
            }
        };
        html::tag()
            .look(phone_look())
            .role(Role::Group)
            .aria_label("Phone app with a tab dock")
            .on_key_down(press_key)
            .children([phone.read().place].into_iter().map(|place| {
                div()
                    .id(place)
                    .look(
                        Look::new()
                            .flex()
                            .flex_1()
                            .flex_col()
                            .gap_3()
                            .p_5()
                            .transition(Moves::OPACITY, 200, Curve::Default)
                            .starting(|look| look.opacity(0.0)),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_xl()
                                    .line_height(rems(1.75))
                                    .font_weight(FontWeight::SEMIBOLD),
                            )
                            .child(PLACES[place].name),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().flex_col())
                            .role(Role::List)
                            .children(phone.read().lines().into_iter().map(|line| {
                                div()
                                    .id(line.0)
                                    .look(
                                        Look::new()
                                            .hairline_b()
                                            .border_color(theme().border)
                                            .flex()
                                            .h_11()
                                            .items_center()
                                            .text_size(px(13.0))
                                            .transition(Moves::COLORS, 150, Curve::Default)
                                            .last(|look| look.border_b_0()),
                                    )
                                    .child(line.1)
                            })),
                    )
            }))
            .when(phone.read().is_creating, |parent| {
                parent
                    .child(html::tag().look(veil_look()).on_click({
                        let phone = phone.clone();
                        move |_| phone.write().is_creating = false
                    }))
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .absolute()
                                    .left_0()
                                    .right_0()
                                    .bottom_20()
                                    .z(20)
                                    .flex()
                                    .flex_col()
                                    .items_center()
                                    .gap_2(),
                            )
                            .role(Role::Group)
                            .aria_label("Create")
                            .children((0..CREATIONS.len()).map(|index| {
                                html::button()
                                    .key(index)
                                    .look(cn([choice_look(), delay_style_of(index)]))
                                    .on_click({
                                        let index = index.clone();
                                        let phone = phone.clone();
                                        move |_| phone.write().create(index)
                                    })
                                    .child((CREATIONS[index].icon).draw().into_any_element())
                                    .child(CREATIONS[index].name)
                            })),
                    )
            })
            .child(
                div()
                    .look(bar_look())
                    .role(Role::Navigation)
                    .aria_label("Main")
                    .child(PlaceTab::new(phone).index(0))
                    .child(PlaceTab::new(phone).index(1))
                    .child(
                        html::button()
                            .look(create_look())
                            .id(create_id.peek().clone())
                            .aria_label(create_label_of(phone.read().is_creating))
                            .aria_expanded(phone.read().is_creating)
                            .on_click(toggle)
                            .child(PlusIcon::new()),
                    )
                    .child(PlaceTab::new(phone).index(2))
                    .child(PlaceTab::new(phone).index(3)),
            )
    }
}
