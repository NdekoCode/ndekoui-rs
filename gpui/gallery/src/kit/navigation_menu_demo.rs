use gpui::Role;
use ndekoui_gpui::prelude::*;

use crate::components::ui::navigation_menu::{
    NavigationMenu, NavigationMenuContent, NavigationMenuItem, NavigationMenuLink,
    NavigationMenuList, NavigationMenuTrigger, navigation_menu_trigger_style,
};

#[derive(Clone)]
struct ProductLink {
    href: &'static str,
    label: &'static str,
    description: &'static str,
}

const PRODUCT_LINKS: [ProductLink; 3] = [
    ProductLink {
        href: "#nav-boards",
        label: "Boards",
        description: "Plan work in columns you drag cards across.",
    },
    ProductLink {
        href: "#nav-docs",
        label: "Docs",
        description: "Specs and notes next to the tasks they explain.",
    },
    ProductLink {
        href: "#nav-automations",
        label: "Automations",
        description: "Rules that move, assign and remind for you.",
    },
];

const RESOURCE_LINKS: [(&str, &str); 3] = [
    ("#nav-guides", "Guides"),
    ("#nav-changelog", "Changelog"),
    ("#nav-status", "Status"),
];

fn top_link() -> Look {
    cn([
        navigation_menu_trigger_style(),
        Look::new()
            .flex_row()
            .py_0()
            .when_data("active", |look| look.bg(transparent_black())),
    ])
}

pub struct NavigationMenuDemo {
    key: Key,
}

component!(NavigationMenuDemo);
ndekoui_gpui::default_new!(NavigationMenuDemo);

#[allow(dead_code)]
impl NavigationMenuDemo {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for NavigationMenuDemo {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        NavigationMenu::new().aria_label("Product").child(
            NavigationMenuList::new()
                .child(
                    NavigationMenuItem::new()
                        .child(NavigationMenuTrigger::new().child("Product"))
                        .child(
                            NavigationMenuContent::new()
                                .look(Look::new().sm(|look| look.min_w_80()))
                                .child(
                                    div()
                                        .look(Look::new().flex().flex_col())
                                        .role(Role::List)
                                        .children(PRODUCT_LINKS.iter().map(|link| {
                                            div().id(link.href).child(
                                                NavigationMenuLink::new()
                                                    .href(link.href)
                                                    .close_on_click(true)
                                                    .child(
                                                        div()
                                                            .look(
                                                                Look::new().font_weight(
                                                                    FontWeight::MEDIUM,
                                                                ),
                                                            )
                                                            .child(link.label),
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
                                                            .child(link.description),
                                                    ),
                                            )
                                        })),
                                ),
                        ),
                )
                .child(
                    NavigationMenuItem::new()
                        .child(NavigationMenuTrigger::new().child("Resources"))
                        .child(
                            NavigationMenuContent::new()
                                .look(Look::new().sm(|look| look.min_w_48()))
                                .child(
                                    div()
                                        .look(Look::new().flex().flex_col())
                                        .role(Role::List)
                                        .children(RESOURCE_LINKS.iter().map(|(href, label)| {
                                            div().id(*href).child(
                                                NavigationMenuLink::new()
                                                    .look(Look::new().py_2())
                                                    .href((*href).to_string())
                                                    .close_on_click(true)
                                                    .child(*label),
                                            )
                                        })),
                                ),
                        ),
                )
                .child(
                    NavigationMenuItem::new().child(
                        NavigationMenuLink::new()
                            .look(top_link())
                            .href("#nav-pricing")
                            .child("Pricing"),
                    ),
                ),
        )
    }
}
