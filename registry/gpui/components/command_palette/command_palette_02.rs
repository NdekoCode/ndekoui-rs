use gpui::{KeyDownEvent, Role};
use ndekoui_gpui::command::CommandRoot;
use ndekoui_gpui::control::{prevent_default, stop_propagation};
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{
    ArrowLeftIcon, CalendarIcon, CheckIcon, ChevronRightIcon, CircleDashedIcon, Icon, PackageIcon,
    UserRoundIcon,
};
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::command::{CommandEmpty, CommandInput, CommandItem, CommandList};
use crate::components::ui::kbd::Kbd;

use super::parts::looks::{foot_look, hint_look, inner_look, palette_look};

const PEOPLE: [&str; 4] = ["Ines Varga", "Milo Brandt", "Suri Okafor", "Tove Lindahl"];

const STAGES: [&str; 4] = ["Waiting", "In the oven", "Packed", "Handed over"];

const DAYS: [&str; 4] = ["Today", "Tomorrow", "Friday", "Next week"];

fn crumb_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.06))
        .flex()
        .h_6()
        .items_center()
        .rounded(theme().radius_md)
        .px_2()
        .text_xs()
        .line_height(rems(1.0))
        .font_weight(FontWeight::MEDIUM)
        .transition(Moves::OPACITY | Moves::MOVE, 200, Curve::OutStrong)
        .motion_reduce(|look| look.transition_moves(Moves::OPACITY))
        .starting(|look| look.translate_x(rems(-0.25)).opacity(0.0))
}

fn fact_look() -> Look {
    Look::new()
        .flex()
        .items_center()
        .justify_between()
        .gap_3()
        .text_size(px(13.0))
}

fn value_look() -> Look {
    Look::new()
        .font_weight(FontWeight::MEDIUM)
        .transition(Moves::OPACITY, 200, Curve::Default)
        .starting(|look| look.opacity(0.0))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Page {
    Home,
    Baker,
    Stage,
    Day,
}

impl Page {
    fn title(self) -> &'static str {
        match self {
            Page::Home => "Order 1042",
            Page::Baker => "Give to",
            Page::Stage => "Change the stage",
            Page::Day => "Move to",
        }
    }

    fn prompt(self) -> &'static str {
        match self {
            Page::Home => "What should change?",
            Page::Baker => "Find a baker",
            Page::Stage => "Pick a stage",
            Page::Day => "Pick a day",
        }
    }

    fn icon(self) -> Icon {
        match self {
            Page::Home => PackageIcon,
            Page::Baker => UserRoundIcon,
            Page::Stage => CircleDashedIcon,
            Page::Day => CalendarIcon,
        }
    }

    fn choices(self) -> &'static [&'static str] {
        match self {
            Page::Home => &[],
            Page::Baker => &PEOPLE,
            Page::Stage => &STAGES,
            Page::Day => &DAYS,
        }
    }
}

const PAGES: [Page; 3] = [Page::Baker, Page::Stage, Page::Day];

#[derive(Clone, Debug, PartialEq)]
struct Order {
    page: Page,
    query: String,
    baker: usize,
    stage: usize,
    day: usize,
}

impl Order {
    fn new() -> Self {
        Self {
            page: Page::Home,
            query: String::new(),
            baker: 1,
            stage: 0,
            day: 2,
        }
    }

    fn open(&mut self, page: Page) {
        self.page = page;
        self.query = String::new();
    }

    fn chosen_in(&self, page: Page) -> usize {
        match page {
            Page::Home => 0,
            Page::Baker => self.baker,
            Page::Stage => self.stage,
            Page::Day => self.day,
        }
    }

    fn value_of(&self, page: Page) -> &'static str {
        let index = self.chosen_in(page);
        page.choices().get(index).copied().unwrap_or_default()
    }

    fn crumbs(&self) -> Vec<Page> {
        let pages = PAGES.into_iter();
        pages.filter(|page| *page == self.page).collect()
    }

    fn numbered_choices(&self) -> Vec<(usize, &'static str)> {
        let choices = self.page.choices().iter().copied();
        choices.enumerate().collect()
    }

    fn choose(&mut self, index: usize) {
        match self.page {
            Page::Home => {}
            Page::Baker => self.baker = index,
            Page::Stage => self.stage = index,
            Page::Day => self.day = index,
        }
        self.open(Page::Home);
    }

    fn go_back(&mut self) -> bool {
        if self.page == Page::Home {
            return false;
        }
        self.open(Page::Home);
        true
    }
}

pub struct CommandPalette02 {
    key: Key,
}

component!(CommandPalette02);
ndekoui_gpui::default_new!(CommandPalette02);

#[allow(dead_code)]
impl CommandPalette02 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for CommandPalette02 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let order = use_signal(window, cx, Order::new);
        let press_key = {
            let order = order.clone();
            move |event: KeyDownEvent| {
                let key = html::key_of(&event).to_string();
                let is_empty = order.peek().query.is_empty();
                let is_erasing_nothing = key == "Backspace" && is_empty;
                let goes_back = key == "Escape" || is_erasing_nothing;
                if !goes_back {
                    return;
                }
                let has_moved = order.write().go_back();
                if has_moved {
                    prevent_default();
                    stop_propagation();
                }
            }
        };
        div()
            .look(
                Look::new()
                    .flex()
                    .w_full()
                    .max_w(rems(28.0))
                    .flex_col()
                    .gap_3(),
            )
            .role(Role::Region)
            .aria_label("Order with a palette")
            .child(
                div()
                    .look(
                        Look::new()
                            .bg(theme().card)
                            .ring(theme().hairline, theme().border)
                            .flex()
                            .flex_col()
                            .gap_2()
                            .rounded(theme().radius_xl)
                            .p_4()
                            .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04))
                                .blur_radius(px(2.0))]),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_sm()
                                    .line_height(rems(1.25))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child("Order 1042, 40 rye loaves"),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().gap_1p5())
                            .children(PAGES.into_iter().map(|page| {
                                div()
                                    .id(format!("{page:?}"))
                                    .look(fact_look())
                                    .child(
                                        div()
                                            .look(Look::new().text_color(theme().muted_foreground))
                                            .child(page.title()),
                                    )
                                    .child(div().children(
                                        [order.read().value_of(page)].into_iter().map(|value| {
                                            div().id(value).look(value_look()).child(value)
                                        }),
                                    ))
                            })),
                    ),
            )
            .child(
                html::tag()
                    .look(palette_look())
                    .on_key_down(press_key)
                    .child(
                        CommandRoot::new()
                            .look(inner_look())
                            .label("Change the order")
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .flex()
                                            .h_9()
                                            .items_center()
                                            .gap_1()
                                            .px_2()
                                            .pt_2(),
                                    )
                                    .when(order.read().page != Page::Home, |parent| {
                                        parent.child(
                                            Button::new()
                                                .variant(ButtonVariant::Ghost)
                                                .size(ButtonSize::IconSm)
                                                .aria_label("Back to the order")
                                                .on_click({
                                                    let order = order.clone();
                                                    move |_| order.write().open(Page::Home)
                                                })
                                                .child(ArrowLeftIcon::new()),
                                        )
                                    })
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .px_1()
                                                    .text_xs()
                                                    .line_height(rems(1.0)),
                                            )
                                            .child("Order 1042"),
                                    )
                                    .children(order.read().crumbs().into_iter().map(|page| {
                                        div()
                                            .id(format!("{page:?}"))
                                            .look(crumb_look())
                                            .child(page.title())
                                    })),
                            )
                            .child(
                                CommandInput::new()
                                    .placeholder(order.read().page.prompt().to_string())
                                    .aria_label("Search a change")
                                    .value(order.read().query.clone())
                                    .on_value_change({
                                        let order = order.clone();
                                        move |next: String| order.write().query = next
                                    }),
                            )
                            .child(
                                CommandList::new()
                                    .look(Look::new().h(rems(11.0)))
                                    .child(CommandEmpty::new().child("Nothing here has that name"))
                                    .when(order.read().page == Page::Home, |parent| {
                                        parent.children(PAGES.into_iter().map(|page| {
                                            CommandItem::new()
                                                .key(format!("{page:?}"))
                                                .value(page.title())
                                                .on_select({
                                                    let order = order.clone();
                                                    let page = page.clone();
                                                    move |_: String| order.write().open(page)
                                                })
                                                .child((page.icon()).draw().into_any_element())
                                                .child(
                                                    div()
                                                        .look(Look::new().flex_1().truncate())
                                                        .child(page.title()),
                                                )
                                                .child(
                                                    div()
                                                        .look(
                                                            Look::new()
                                                                .text_color(
                                                                    theme().muted_foreground,
                                                                )
                                                                .text_xs()
                                                                .line_height(rems(1.0)),
                                                        )
                                                        .child(order.read().value_of(page)),
                                                )
                                                .child(ChevronRightIcon::new())
                                        }))
                                    })
                                    .children(order.read().numbered_choices().into_iter().map(
                                        |choice| {
                                            CommandItem::new()
                                                .key(choice.1)
                                                .value(choice.1)
                                                .on_select({
                                                    let choice = choice.clone();
                                                    let order = order.clone();
                                                    move |_: String| order.write().choose(choice.0)
                                                })
                                                .child(
                                                    div()
                                                        .look(Look::new().flex_1().truncate())
                                                        .child(choice.1),
                                                )
                                                .when(
                                                    order.read().chosen_in(order.read().page)
                                                        == choice.0,
                                                    |parent| {
                                                        parent.child(
                                                            CheckIcon::new().look(
                                                                Look::new().text_color(
                                                                    theme().primary_ink,
                                                                ),
                                                            ),
                                                        )
                                                    },
                                                )
                                        },
                                    )),
                            )
                            .child(
                                div()
                                    .look(foot_look())
                                    .child(
                                        div()
                                            .look(hint_look())
                                            .child(Kbd::new().child("Enter"))
                                            .child("choose"),
                                    )
                                    .child(
                                        div()
                                            .look(hint_look())
                                            .child(Kbd::new().child("Backspace"))
                                            .child("go back"),
                                    ),
                            ),
                    ),
            )
    }
}
