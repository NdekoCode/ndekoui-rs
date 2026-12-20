use dioxus::prelude::*;
use ndekoui_dioxus::icons::{ArrowLeftToLineIcon, ArrowRightToLineIcon, IconProps, MenuIcon};
use ndekoui_dioxus::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};
use ndekoui_dioxus::position::Side;
use ndekoui_dioxus::{cn, use_prefers_reduced_motion};

use crate::components::ui::breadcrumb::{
    Breadcrumb, BreadcrumbItem, BreadcrumbList, BreadcrumbPage, BreadcrumbSeparator,
};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::tooltip::{Tooltip, TooltipContent, TooltipTrigger};

use super::data::{NavItem, Person};
use super::sidebar_parts::PersonAvatar;

const STACK_LIMIT: usize = 4;

const STACKED_AVATAR: &str = "ring-background -ml-1.5 size-6 text-[10px] ring-2 first:ml-0";

const HIDDEN_COUNT: &str = "bg-muted text-muted-foreground ring-background -ml-1.5 inline-flex size-6 items-center justify-center rounded-full text-[10px] font-medium tabular-nums ring-2";

const PAGE_ICON: &str = "text-muted-foreground size-4 shrink-0";

const TOGGLE: &str = "text-muted-foreground hidden md:inline-flex";

const SWAP_TRANSITION: Transition = Transition::tween(0.15, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

const SWAP_HIDDEN: Target = Target {
    opacity: Some(0.0),
    scale: Some(0.6),
    blur: Some(2.0),
    ..Target::NONE
};

const SWAP_VARIANTS: PresenceMotion = PresenceMotion {
    initial: SWAP_HIDDEN,
    animate: Target {
        opacity: Some(1.0),
        scale: Some(1.0),
        blur: Some(0.0),
        ..Target::NONE
    },
    exit: SWAP_HIDDEN,
    transition: SWAP_TRANSITION,
    delay: 0.0,
    exit_transition: SWAP_TRANSITION,
    exit_delay: 0.0,
};

const FADE_HIDDEN: Target = Target {
    opacity: Some(0.0),
    ..Target::NONE
};

const FADE_VARIANTS: PresenceMotion = PresenceMotion {
    initial: FADE_HIDDEN,
    animate: Target {
        opacity: Some(1.0),
        ..Target::NONE
    },
    exit: FADE_HIDDEN,
    transition: SWAP_TRANSITION,
    delay: 0.0,
    exit_transition: SWAP_TRANSITION,
    exit_delay: 0.0,
};

fn swap_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    SWAP_VARIANTS
}

fn toggle_label_of(is_collapsed: bool) -> &'static str {
    if is_collapsed {
        return "Expand sidebar";
    }
    "Collapse sidebar"
}

fn glyph_key_of(is_collapsed: &bool) -> bool {
    *is_collapsed
}

/// The arrow of the toggle, pointing where the sidebar will go.
#[component]
fn ToggleGlyph(is_collapsed: bool) -> Element {
    if is_collapsed {
        return rsx! {
            ArrowRightToLineIcon {}
        };
    }
    rsx! {
        ArrowLeftToLineIcon {}
    }
}

/// One glyph of the toggle: it pops out where it stood while the next one enters.
#[component]
fn GlyphRow(is_collapsed: bool, presence: PresenceRow, motion: PresenceMotion) -> Element {
    let presence = use_row_presence(presence, motion);
    rsx! {
        span {
            class: "flex",
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            ToggleGlyph { is_collapsed }
        }
    }
}

/// Collapses the sidebar to a rail of icons, or expands it again; its arrow turns with it.
#[component]
fn SidebarToggle(is_collapsed: bool, on_toggle: EventHandler<()>) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = swap_variants_of(should_reduce_motion());
    let label = toggle_label_of(is_collapsed);
    let is_expanded = !is_collapsed;
    let expanded_text = is_expanded.to_string();
    let glyphs = use_swap(&is_collapsed, glyph_key_of);
    let rows = glyphs.rows();
    let look = button_variants(ButtonVariant::Ghost, ButtonSize::IconSm);
    let classes = cn(&[&look, TOGGLE]);
    rsx! {
        Tooltip {
            TooltipTrigger {
                aria_label: label,
                aria_expanded: expanded_text,
                onclick: move |_| on_toggle.call(()),
                class: classes,
                for row in rows {
                    GlyphRow {
                        key: "{row.key}",
                        is_collapsed: row.item,
                        presence: row.presence,
                        motion,
                    }
                }
            }
            TooltipContent { side: Side::Bottom, "{label}" }
        }
    }
}

fn page_icon_of(page: &NavItem) -> Element {
    let props = IconProps {
        class: Some(PAGE_ICON.to_string()),
        ..IconProps::default()
    };
    (page.icon)(props)
}

/// The first faces of the team, then how many more there are.
#[component]
fn AvatarStack(people: &'static [Person]) -> Element {
    let shown_count = people.len().min(STACK_LIMIT);
    let shown = &people[..shown_count];
    let hidden_count = people.len() - shown.len();
    let has_hidden = hidden_count > 0;
    rsx! {
        div {
            role: "group",
            aria_label: "Team members",
            class: "hidden items-center sm:flex",
            for person in shown.iter() {
                PersonAvatar { key: "{person.id}", person, class: STACKED_AVATAR }
            }
            if has_hidden {
                span { class: HIDDEN_COUNT, "+{hidden_count}" }
            }
        }
    }
}

/// The bar above every page: the way to the sidebar and its toggle, where the page sits, and
/// the team.
#[component]
pub fn TopBar(
    page: &'static NavItem,
    ancestor: Option<&'static str>,
    people: &'static [Person],
    is_sidebar_collapsed: bool,
    on_toggle_sidebar: EventHandler<()>,
    on_open_navigation: EventHandler<()>,
) -> Element {
    rsx! {
        header { class: "hairline-b border-border flex h-11 shrink-0 items-center gap-2 px-3 md:px-4",
            Button {
                variant: ButtonVariant::Ghost,
                size: ButtonSize::IconSm,
                aria_label: "Open navigation",
                onclick: move |_| on_open_navigation.call(()),
                class: "text-muted-foreground md:hidden",
                MenuIcon {}
            }
            SidebarToggle {
                is_collapsed: is_sidebar_collapsed,
                on_toggle: on_toggle_sidebar,
            }
            Breadcrumb { class: "min-w-0",
                BreadcrumbList { class: "flex-nowrap",
                    li { "aria-hidden": "true", class: "flex", {page_icon_of(page)} }
                    if let Some(name) = ancestor {
                        BreadcrumbItem { class: "hidden sm:inline-flex", "{name}" }
                        BreadcrumbSeparator { class: "hidden sm:block" }
                    }
                    BreadcrumbItem { class: "min-w-0",
                        BreadcrumbPage { class: "truncate", "{page.label}" }
                    }
                }
            }
            div { class: "ml-auto flex items-center gap-2",
                AvatarStack { people }
            }
        }
    }
}
