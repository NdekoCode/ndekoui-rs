use gpui::Role;
use ndekoui_gpui::drawing::{RenderRoots, Roots, roots};
use ndekoui_gpui::icons::{BookOpenIcon, Icon, InfoIcon, LifeBuoyIcon};
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::navigation_menu::{
    NavigationMenu, NavigationMenuContent, NavigationMenuItem, NavigationMenuLink,
    NavigationMenuList, NavigationMenuTrigger, navigation_menu_trigger_style,
};

use super::parts::logo::LogoLink;
use super::parts::mobile_nav::{MobileNav, MobileNavHeading, MobileNavLink, MobileNavSeparator};

#[derive(PartialEq, Clone)]
struct MenuEntry {
    href: &'static str,
    label: &'static str,
}

struct Feature {
    entry: MenuEntry,
    description: &'static str,
}

struct AboutEntry {
    entry: MenuEntry,
    icon: Icon,
}

const FEATURES: [Feature; 3] = [
    Feature {
        entry: MenuEntry {
            href: "#",
            label: "Components",
        },
        description: "Browse all components in the library.",
    },
    Feature {
        entry: MenuEntry {
            href: "#",
            label: "Documentation",
        },
        description: "Learn how to use the library.",
    },
    Feature {
        entry: MenuEntry {
            href: "#",
            label: "Templates",
        },
        description: "Pre-built layouts for common use cases.",
    },
];

const PLANS: [MenuEntry; 4] = [
    MenuEntry {
        href: "#",
        label: "Starter",
    },
    MenuEntry {
        href: "#",
        label: "Team",
    },
    MenuEntry {
        href: "#",
        label: "Business",
    },
    MenuEntry {
        href: "#",
        label: "Enterprise",
    },
];

const ABOUT: [AboutEntry; 3] = [
    AboutEntry {
        entry: MenuEntry {
            href: "#",
            label: "Getting started",
        },
        icon: BookOpenIcon,
    },
    AboutEntry {
        entry: MenuEntry {
            href: "#",
            label: "Tutorials",
        },
        icon: LifeBuoyIcon,
    },
    AboutEntry {
        entry: MenuEntry {
            href: "#",
            label: "About us",
        },
        icon: InfoIcon,
    },
];

fn entry_of_feature(feature: &'static Feature) -> &'static MenuEntry {
    &feature.entry
}

fn entry_of_about(about: &'static AboutEntry) -> &'static MenuEntry {
    &about.entry
}

fn about_icon_of(icon: Icon) -> AnyElement {
    icon.draw()
        .look(Look::new().text_color(theme().muted_foreground).size_4())
        .into_any_element()
}

struct MobileSection {
    key: Key,
    title: &'static str,
    entries: Vec<&'static MenuEntry>,
}

roots!(MobileSection);

impl MobileSection {
    #[track_caller]
    pub fn new(entries: Vec<&'static MenuEntry>) -> Self {
        Self {
            key: Key::here(),
            title: "",
            entries,
        }
    }

    pub fn title(mut self, title: &'static str) -> Self {
        self.title = title;
        self
    }
}

impl RenderRoots for MobileSection {
    fn render_roots(self, _: &mut Window, _: &mut App) -> Roots {
        let Self { title, entries, .. } = self;

        Roots::new()
            .child(MobileNavSeparator::new())
            .child(MobileNavHeading::new().child(title))
            .child(
                div()
                    .look(Look::new().flex().flex_col())
                    .role(Role::List)
                    .children(entries.into_iter().map(|entry| {
                        div()
                            .id(entry.label)
                            .child(MobileNavLink::new().href(entry.href).child(entry.label))
                    })),
            )
    }
}

pub struct Navbar02 {
    key: Key,
}

component!(Navbar02);
ndekoui_gpui::default_new!(Navbar02);

#[allow(dead_code)]
impl Navbar02 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Navbar02 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let top_link = cn([
            navigation_menu_trigger_style(),
            Look::new()
                .flex_row()
                .py_0()
                .when_data("active", |look| look.bg(transparent_black())),
        ]);
        let feature_entries = FEATURES.iter().map(entry_of_feature);
        let feature_entries = feature_entries.collect::<Vec<_>>();
        let plan_entries = PLANS.iter().collect::<Vec<_>>();
        let about_entries = ABOUT.iter().map(entry_of_about);
        let about_entries = about_entries.collect::<Vec<_>>();
        div()
            .look(
                Look::new()
                    .hairline_b()
                    .border_color(theme().border)
                    .px_4()
                    .md(|look| look.px_6()),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .h_16()
                            .items_center()
                            .justify_between()
                            .gap_4(),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().items_center().gap_2())
                            .child(
                                MobileNav::new()
                                    .look(Look::new().w_56())
                                    .child(
                                        div()
                                            .look(Look::new().flex().flex_col())
                                            .role(Role::List)
                                            .child(
                                                div().child(MobileNavLink::new().href("#").child("Home")),
                                            ),
                                    )
                                    .children(
                                        MobileSection::new(feature_entries)
                                            .title("Features")
                                            .roots(window, cx),
                                    )
                                    .children(
                                        MobileSection::new(plan_entries)
                                            .title("Pricing")
                                            .roots(window, cx),
                                    )
                                    .children(
                                        MobileSection::new(about_entries)
                                            .title("About")
                                            .roots(window, cx),
                                    ),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().items_center().gap_6())
                                    .child(LogoLink::new())
                                    .child(
                                        NavigationMenu::new()
                                            .look(Look::new().max_md(|look| look.hidden()))
                                            .aria_label("Main")
                                            .child(
                                                NavigationMenuList::new()
                                                    .child(
                                                        NavigationMenuItem::new()
                                                            .child(
                                                                NavigationMenuLink::new()
                                                                    .look(top_link)
                                                                    .href("#")
                                                                    .child("Home"),
                                                            ),
                                                    )
                                                    .child(
                                                        NavigationMenuItem::new()
                                                            .child(NavigationMenuTrigger::new().child("Features"))
                                                            .child(
                                                                NavigationMenuContent::new()
                                                                    .look(Look::new().sm(|look| look.min_w_72()))
                                                                    .child(
                                                                        div()
                                                                            .look(Look::new().flex().flex_col())
                                                                            .role(Role::List)
                                                                            .children(
                                                                                FEATURES
                                                                                    .iter()
                                                                                    .map(|feature| {
                                                                                        div()
                                                                                            .id(feature.entry.label)
                                                                                            .child(
                                                                                                NavigationMenuLink::new()
                                                                                                    .href(feature.entry.href)
                                                                                                    .close_on_click(true)
                                                                                                    .child(
                                                                                                        div()
                                                                                                            .look(Look::new().font_weight(FontWeight::MEDIUM))
                                                                                                            .child(feature.entry.label),
                                                                                                    )
                                                                                                    .child(
                                                                                                        div()
                                                                                                            .look(
                                                                                                                Look::new()
                                                                                                                    .text_color(theme().muted_foreground)
                                                                                                                    .line_clamp(2)
                                                                                                                    .text_xs()
                                                                                                                    .line_height(rems(1.0)),
                                                                                                            )
                                                                                                            .child(feature.description),
                                                                                                    ),
                                                                                            )
                                                                                    }),
                                                                            ),
                                                                    ),
                                                            ),
                                                    )
                                                    .child(
                                                        NavigationMenuItem::new()
                                                            .child(NavigationMenuTrigger::new().child("Pricing"))
                                                            .child(
                                                                NavigationMenuContent::new()
                                                                    .look(Look::new().sm(|look| look.min_w_48()))
                                                                    .child(
                                                                        div()
                                                                            .look(Look::new().flex().flex_col())
                                                                            .role(Role::List)
                                                                            .children(
                                                                                PLANS
                                                                                    .iter()
                                                                                    .map(|plan| {
                                                                                        div()
                                                                                            .id(plan.label)
                                                                                            .child(
                                                                                                NavigationMenuLink::new()
                                                                                                    .look(Look::new().py_2())
                                                                                                    .href(plan.href)
                                                                                                    .close_on_click(true)
                                                                                                    .child(plan.label),
                                                                                            )
                                                                                    }),
                                                                            ),
                                                                    ),
                                                            ),
                                                    )
                                                    .child(
                                                        NavigationMenuItem::new()
                                                            .child(NavigationMenuTrigger::new().child("About"))
                                                            .child(
                                                                NavigationMenuContent::new()
                                                                    .look(Look::new().sm(|look| look.min_w_48()))
                                                                    .child(
                                                                        div()
                                                                            .look(Look::new().flex().flex_col())
                                                                            .role(Role::List)
                                                                            .children(
                                                                                ABOUT
                                                                                    .iter()
                                                                                    .map(|about| {
                                                                                        div()
                                                                                            .id(about.entry.label)
                                                                                            .child(
                                                                                                NavigationMenuLink::new()
                                                                                                    .look(
                                                                                                        Look::new().flex_row().items_center().gap_2p5().py_2(),
                                                                                                    )
                                                                                                    .href(about.entry.href)
                                                                                                    .close_on_click(true)
                                                                                                    .child(about_icon_of(about.icon))
                                                                                                    .child(about.entry.label),
                                                                                            )
                                                                                    }),
                                                                            ),
                                                                    ),
                                                            ),
                                                    ),
                                            ),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().items_center().gap_2())
                            .child(
                                Button::new()
                                    .variant(ButtonVariant::Ghost)
                                    .href("#")
                                    .child("Sign in"),
                            )
                            .child(Button::new().href("#").child("Get started")),
                    ),
            )
    }
}
