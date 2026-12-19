use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{IconProps, MenuIcon, XIcon};
use ndekoui_dioxus::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};
use ndekoui_dioxus::use_prefers_reduced_motion;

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

const ROW: &str = "flex h-10 items-center gap-3 rounded-md px-2 text-sm text-foreground outline-none transition-colors hover:bg-foreground/5 focus-visible:ring-[3px] focus-visible:ring-ring/25";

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

fn toggle_glyph_icon(key: &str) -> Element {
    match key {
        "close" => rsx! {
            XIcon {
            }
        },
        _ => rsx! {
            MenuIcon {
            }
        },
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

#[component]
pub fn MobileMenuTrigger(is_open: bool) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let icon_variants = icon_variants_of(should_reduce_motion());
    let glyph = toggle_glyph_of(is_open);
    let swap = use_swap(&glyph, |glyph: &&'static str| *glyph);
    let swap_rows = swap.rows();
    let class = cn(&[
        &button_variants(ButtonVariant::Ghost, ButtonSize::Icon),
        "md:hidden",
    ]);
    let aria_label = toggle_label_of(is_open);
    rsx! {
        CollapsibleTrigger { class, aria_label: "{aria_label}",
            for row in swap_rows {
                SwapRow {
                    key: "{row.key}",
                    glyph: row.item,
                    presence: row.presence,
                    motion: icon_variants,
                }
            }
        }
    }
}

#[component]
fn MobileIconLinks(links: &'static [MenuLink], on_navigate: EventHandler<()>) -> Element {
    let row_class = cn(&[ROW, "aria-[current=page]:bg-foreground/5"]);
    rsx! {
        ul { class: "flex flex-col",
            for link in links.iter() {
                li { key: "{link.title}",
                    a {
                        href: "{link.href}",
                        aria_current: current_attribute_of(link.is_current),
                        class: "{row_class}",
                        onclick: move |_| on_navigate.call(()),
                        span { class: "keycap-3d text-muted-foreground flex size-7 shrink-0 items-center justify-center rounded-lg",
                            {
                                (link
                                    .icon)(IconProps {
                                    class: Some("size-3.5".to_string()),
                                    ..Default::default()
                                })
                            }
                        }
                        "{link.title}"
                        if link.is_current {
                            SelectedMark { class: "ms-auto" }
                        }
                    }
                }
            }
        }
    }
}

#[component]
pub fn MobileMenuPanel(on_navigate: EventHandler<()>) -> Element {
    let default_value = vec!["resources".to_string()];
    rsx! {
        CollapsibleContent { class: "md:hidden",
            nav { aria_label: "Main", class: "flex flex-col gap-4 pt-2 pb-5",
                Accordion { default_value,
                    AccordionItem { value: "product", class: "border-b-0",
                        AccordionTrigger { class: "px-2 text-sm", "Product" }
                        AccordionContent {
                            MobileIconLinks {
                                links: PRODUCT_LINKS,
                                on_navigate: move |_| on_navigate.call(()),
                            }
                        }
                    }
                    AccordionItem { value: "solutions", class: "border-b-0",
                        AccordionTrigger { class: "px-2 text-sm", "Solutions" }
                        AccordionContent { class: "flex flex-col gap-3",
                            for group in SOLUTION_GROUPS.iter() {
                                div {
                                    key: "{group.label}",
                                    class: "flex flex-col gap-0.5",
                                    p { class: "text-muted-foreground px-2 py-1 text-xs font-medium",
                                        "{group.label}"
                                    }
                                    ul { class: "flex flex-col",
                                        for link in group.links.iter() {
                                            li { key: "{link.title}",
                                                a {
                                                    href: "{link.href}",
                                                    class: ROW,
                                                    onclick: move |_| on_navigate.call(()),
                                                    "{link.title}"
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                    AccordionItem { value: "resources", class: "border-b-0",
                        AccordionTrigger { class: "px-2 text-sm", "Resources" }
                        AccordionContent {
                            MobileIconLinks {
                                links: RESOURCE_LINKS,
                                on_navigate: move |_| on_navigate.call(()),
                            }
                        }
                    }
                }
                a {
                    href: "#",
                    class: ROW,
                    onclick: move |_| on_navigate.call(()),
                    "Pricing"
                }
                div { class: "flex flex-col gap-2 px-2",
                    Button {
                        variant: ButtonVariant::Outline,
                        size: ButtonSize::Lg,
                        href: "#",
                        "Sign in"
                    }
                    Button { size: ButtonSize::Lg, href: "#", "Start free" }
                }
            }
        }
    }
}

/// One value of the swap, entering and leaving its place.
#[component]
fn SwapRow(glyph: &'static str, presence: PresenceRow, motion: PresenceMotion) -> Element {
    let presence = use_row_presence(presence, motion);
    rsx! {
        span {
            class: "flex",
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            {toggle_glyph_icon(glyph)}
        }
    }
}
