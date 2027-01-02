use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{MenuIcon, XIcon};
use ndekoui_gpui::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};
use ndekoui_gpui::prelude::*;

use crate::components::ui::accordion::{
    Accordion, AccordionContent, AccordionItem, AccordionTrigger,
};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::collapsible::{CollapsibleContent, CollapsibleTrigger};
use crate::components::ui::selected_mark::SelectedMark;

use super::data::{MenuLink, PRODUCT_LINKS, RESOURCE_LINKS, SOLUTION_GROUPS};

const SWAP_TRANSITION: Transition = Transition::tween(0.15, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

const ICON_VARIANTS: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        scale: Some(0.6),
        blur: Some(2.0),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        scale: Some(1.0),
        blur: Some(0.0),
        ..Target::NONE
    },
    exit: Target {
        opacity: Some(0.0),
        scale: Some(0.6),
        blur: Some(2.0),
        ..Target::NONE
    },
    transition: SWAP_TRANSITION,
    delay: 0.0,
    exit_transition: SWAP_TRANSITION,
    exit_delay: 0.0,
};

const FADE_VARIANTS: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        ..Target::NONE
    },
    exit: Target {
        opacity: Some(0.0),
        ..Target::NONE
    },
    transition: SWAP_TRANSITION,
    delay: 0.0,
    exit_transition: SWAP_TRANSITION,
    exit_delay: 0.0,
};

fn row_look() -> Look {
    Look::new()
        .flex()
        .h_10()
        .items_center()
        .gap_3()
        .rounded(theme().radius_md)
        .px_2()
        .text_sm()
        .line_height(rems(1.25))
        .text_color(theme().foreground)
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| look.bg(theme().foreground.opacity(0.05)))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

fn icon_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    ICON_VARIANTS
}

fn toggle_glyph_of(is_open: bool) -> &'static str {
    if is_open {
        return "close";
    }
    "open"
}

fn toggle_glyph_icon(key: &str) -> AnyElement {
    match key {
        "close" => XIcon::new().into_any_element(),
        _ => MenuIcon::new().into_any_element(),
    }
}

fn toggle_label_of(is_open: bool) -> &'static str {
    if is_open {
        return "Close menu";
    }
    "Open menu"
}

fn current_attribute_of(is_current: bool) -> Option<&'static str> {
    if is_current {
        return Some("page");
    }
    None
}

pub struct MobileMenuTrigger {
    key: Key,
    is_open: bool,
}

component!(MobileMenuTrigger);
ndekoui_gpui::default_new!(MobileMenuTrigger);

#[allow(dead_code)]
impl MobileMenuTrigger {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            is_open: false,
        }
    }

    pub fn is_open(mut self, is_open: bool) -> Self {
        self.is_open = is_open;
        self
    }
}

impl RenderOnce for MobileMenuTrigger {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { is_open, .. } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let icon_variants = icon_variants_of(should_reduce_motion());
        let glyph = toggle_glyph_of(is_open);
        let swap = use_swap(window, cx, &glyph, |glyph: &&'static str| *glyph);
        let swap_rows = swap.rows();
        let look = cn([
            button_variants(ButtonVariant::Ghost, ButtonSize::Icon),
            Look::new().md(|look| look.hidden()),
        ]);
        let aria_label = toggle_label_of(is_open);
        CollapsibleTrigger::new()
            .look(look)
            .aria_label(aria_label)
            .children(swap_rows.into_iter().map(|row| {
                SwapRow::new(row.presence, icon_variants)
                    .key(row.key)
                    .glyph(row.item)
            }))
    }
}

struct MobileIconLinks {
    key: Key,
    links: &'static [MenuLink],
    on_navigate: EventHandler<()>,
}

component!(MobileIconLinks);

impl MobileIconLinks {
    #[track_caller]
    pub fn new(links: &'static [MenuLink]) -> Self {
        Self {
            key: Key::here(),
            links,
            on_navigate: Callback::new(|_| {}),
        }
    }

    pub fn on_navigate(mut self, on_navigate: impl Fn(()) + 'static) -> Self {
        self.on_navigate = Callback::new(on_navigate);
        self
    }
}

impl RenderOnce for MobileIconLinks {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            links, on_navigate, ..
        } = self;

        let own_row_look = cn([
            row_look(),
            Look::new().when_data("aria-current=page", |look| {
                look.bg(theme().foreground.opacity(0.05))
            }),
        ]);
        div()
            .look(Look::new().flex().flex_col())
            .role(Role::List)
            .children(links.iter().map(|link| {
                div().id(link.title).child(
                    html::anchor()
                        .look(own_row_look.clone())
                        .href(link.href)
                        .when_some(current_attribute_of(link.is_current), |parent, text| {
                            parent.aria_current(text)
                        })
                        .on_click({
                            let on_navigate = on_navigate.clone();
                            move |_| on_navigate.call(())
                        })
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .keycap_3d()
                                        .text_color(theme().muted_foreground)
                                        .flex()
                                        .size_7()
                                        .flex_shrink_0()
                                        .items_center()
                                        .justify_center()
                                        .rounded(theme().radius_lg),
                                )
                                .child(
                                    (link.icon)
                                        .draw()
                                        .look(Look::new().size_3p5())
                                        .into_any_element(),
                                ),
                        )
                        .child(link.title)
                        .when(link.is_current, |parent| {
                            parent.child(SelectedMark::new().look(Look::new().ml_auto()))
                        }),
                )
            }))
    }
}

pub struct MobileMenuPanel {
    key: Key,
    on_navigate: EventHandler<()>,
}

component!(MobileMenuPanel);
ndekoui_gpui::default_new!(MobileMenuPanel);

#[allow(dead_code)]
impl MobileMenuPanel {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            on_navigate: Callback::new(|_| {}),
        }
    }

    pub fn on_navigate(mut self, on_navigate: impl Fn(()) + 'static) -> Self {
        self.on_navigate = Callback::new(on_navigate);
        self
    }
}

impl RenderOnce for MobileMenuPanel {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { on_navigate, .. } = self;

        let default_value = vec!["resources".to_string()];
        CollapsibleContent::new()
            .look(Look::new().md(|look| look.hidden()))
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_4().pt_2().pb_5())
                    .role(Role::Navigation)
                    .aria_label("Main")
                    .child(
                        Accordion::new()
                            .default_value(default_value)
                            .child(
                                AccordionItem::new()
                                    .look(Look::new().border_b_0())
                                    .value("product")
                                    .child(
                                        AccordionTrigger::new()
                                            .look(
                                                Look::new()
                                                    .px_2()
                                                    .text_sm()
                                                    .line_height(rems(1.25)),
                                            )
                                            .child("Product"),
                                    )
                                    .child(AccordionContent::new().child(
                                        MobileIconLinks::new(PRODUCT_LINKS).on_navigate({
                                            let on_navigate = on_navigate.clone();
                                            move |_| on_navigate.call(())
                                        }),
                                    )),
                            )
                            .child(
                                AccordionItem::new()
                                    .look(Look::new().border_b_0())
                                    .value("solutions")
                                    .child(
                                        AccordionTrigger::new()
                                            .look(
                                                Look::new()
                                                    .px_2()
                                                    .text_sm()
                                                    .line_height(rems(1.25)),
                                            )
                                            .child("Solutions"),
                                    )
                                    .child(
                                        AccordionContent::new()
                                            .look(Look::new().flex().flex_col().gap_3())
                                            .children(SOLUTION_GROUPS.iter().map(|group| {
                                                div()
                                                    .id(group.label)
                                                    .look(Look::new().flex().flex_col().gap_0p5())
                                                    .child(
                                                        div()
                                                            .look(
                                                                Look::new()
                                                                    .text_color(
                                                                        theme().muted_foreground,
                                                                    )
                                                                    .px_2()
                                                                    .py_1()
                                                                    .text_xs()
                                                                    .line_height(rems(1.0))
                                                                    .font_weight(
                                                                        FontWeight::MEDIUM,
                                                                    ),
                                                            )
                                                            .child(group.label),
                                                    )
                                                    .child(
                                                        div()
                                                            .look(Look::new().flex().flex_col())
                                                            .role(Role::List)
                                                            .children(group.links.iter().map(
                                                                |link| {
                                                                    div().id(link.title).child(
                                                                        html::anchor()
                                                                            .look(row_look())
                                                                            .href(link.href)
                                                                            .on_click({
                                                                                let on_navigate =
                                                                                    on_navigate
                                                                                        .clone();
                                                                                move |_| {
                                                                                    on_navigate
                                                                                        .call(())
                                                                                }
                                                                            })
                                                                            .child(link.title),
                                                                    )
                                                                },
                                                            )),
                                                    )
                                            })),
                                    ),
                            )
                            .child(
                                AccordionItem::new()
                                    .look(Look::new().border_b_0())
                                    .value("resources")
                                    .child(
                                        AccordionTrigger::new()
                                            .look(
                                                Look::new()
                                                    .px_2()
                                                    .text_sm()
                                                    .line_height(rems(1.25)),
                                            )
                                            .child("Resources"),
                                    )
                                    .child(AccordionContent::new().child(
                                        MobileIconLinks::new(RESOURCE_LINKS).on_navigate({
                                            let on_navigate = on_navigate.clone();
                                            move |_| on_navigate.call(())
                                        }),
                                    )),
                            ),
                    )
                    .child(
                        html::anchor()
                            .look(row_look())
                            .href("#")
                            .on_click(move |_| on_navigate.call(()))
                            .child("Pricing"),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().gap_2().px_2())
                            .child(
                                Button::new()
                                    .variant(ButtonVariant::Outline)
                                    .size(ButtonSize::Lg)
                                    .href("#")
                                    .child("Sign in"),
                            )
                            .child(
                                Button::new()
                                    .size(ButtonSize::Lg)
                                    .href("#")
                                    .child("Start free"),
                            ),
                    ),
            )
    }
}

struct SwapRow {
    key: Key,
    glyph: &'static str,
    presence: PresenceRow,
    motion: PresenceMotion,
}

component!(SwapRow);

impl SwapRow {
    #[track_caller]
    pub fn new(presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            glyph: "",
            presence,
            motion,
        }
    }

    pub fn glyph(mut self, glyph: &'static str) -> Self {
        self.glyph = glyph;
        self
    }
}

impl RenderOnce for SwapRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            glyph,
            presence,
            motion,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        div()
            .look(cn([Look::new().flex(), presence.look()]))
            .child(toggle_glyph_icon(glyph))
            .carried(presence)
    }
}
