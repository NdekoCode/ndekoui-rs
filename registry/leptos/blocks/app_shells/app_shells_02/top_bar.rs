use leptos::ev::MouseEvent;
use leptos::prelude::*;
use ndekoui_leptos::icons::{ArrowLeftToLineIcon, ArrowRightToLineIcon, IconProps, MenuIcon};
use ndekoui_leptos::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};
use ndekoui_leptos::position::Side;
use ndekoui_leptos::{cn, use_prefers_reduced_motion};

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
fn ToggleGlyph(is_collapsed: bool) -> impl IntoView {
    if is_collapsed {
        return view! { <ArrowRightToLineIcon /> }.into_any();
    }
    view! { <ArrowLeftToLineIcon /> }.into_any()
}

/// One glyph of the toggle: it pops out where it stood while the next one enters.
#[component]
fn GlyphRow(
    is_collapsed: bool,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    view! {
        <span class="flex" style=move || presence.style() node_ref=presence.node()>
            <ToggleGlyph is_collapsed=is_collapsed />
        </span>
    }
}

/// Collapses the sidebar to a rail of icons, or expands it again; its arrow turns with it.
#[component]
fn SidebarToggle(is_collapsed: Signal<bool>, on_toggle: Callback<()>) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = Signal::derive(move || swap_variants_of(should_reduce_motion.get()));
    let label = move || toggle_label_of(is_collapsed.get());
    let is_expanded = move || (!is_collapsed.get()).to_string();
    let glyphs = use_swap(is_collapsed, glyph_key_of);
    let look = button_variants(ButtonVariant::Ghost, ButtonSize::IconSm);
    let classes = cn(&[&look, TOGGLE]);
    let toggle = move |_: MouseEvent| on_toggle.run(());
    view! {
        <Tooltip>
            <TooltipTrigger
                attr:aria-label=label
                attr:aria-expanded=is_expanded
                on_click=toggle
                class=classes
            >
                <For each=move || glyphs.rows() key=|row| row.key let:row>
                    <GlyphRow is_collapsed=row.item presence=row.presence motion=motion />
                </For>
            </TooltipTrigger>
            <TooltipContent side=Side::Bottom>{label}</TooltipContent>
        </Tooltip>
    }
}

/// The first faces of the team, then how many more there are.
#[component]
fn AvatarStack(people: &'static [Person]) -> impl IntoView {
    let shown_count = people.len().min(STACK_LIMIT);
    let shown = &people[..shown_count];
    let hidden_count = people.len() - shown.len();
    let has_hidden = hidden_count > 0;
    let avatars = shown
        .iter()
        .map(|person| view! { <PersonAvatar person=person class=STACKED_AVATAR /> });
    let avatars = avatars.collect_view();
    let hidden_text = format!("+{hidden_count}");
    let hidden_badge = has_hidden.then(|| view! { <span class=HIDDEN_COUNT>{hidden_text}</span> });
    view! {
        <div role="group" aria-label="Team members" class="hidden items-center sm:flex">
            {avatars}
            {hidden_badge}
        </div>
    }
}

/// The bar above every page: the way to the sidebar and its toggle, where the page sits, and
/// the team.
#[component]
pub fn TopBar(
    #[prop(into)] page: Signal<&'static NavItem>,
    #[prop(into)] ancestor: Signal<Option<&'static str>>,
    people: &'static [Person],
    #[prop(into)] is_sidebar_collapsed: Signal<bool>,
    on_toggle_sidebar: Callback<()>,
    on_open_navigation: Callback<()>,
) -> impl IntoView {
    let page_icon = move || {
        let current = page.get();
        let props = IconProps::builder().class(PAGE_ICON).build();
        (current.icon)(props)
    };
    let page_label = move || page.get().label;
    let ancestor_crumb = move || {
        let current = ancestor.get();
        current.map(|name| {
            view! {
                <BreadcrumbItem class="hidden sm:inline-flex">{name}</BreadcrumbItem>
                <BreadcrumbSeparator class="hidden sm:block" />
            }
        })
    };
    let open_navigation = move |_: MouseEvent| on_open_navigation.run(());
    view! {
        <header class="hairline-b border-border flex h-11 shrink-0 items-center gap-2 px-3 md:px-4">
            <Button
                variant=ButtonVariant::Ghost
                size=ButtonSize::IconSm
                attr:aria-label="Open navigation"
                on_click=open_navigation
                class="text-muted-foreground md:hidden"
            >
                <MenuIcon />
            </Button>
            <SidebarToggle is_collapsed=is_sidebar_collapsed on_toggle=on_toggle_sidebar />
            <Breadcrumb attr:class="min-w-0">
                <BreadcrumbList class="flex-nowrap">
                    <li aria-hidden="true" class="flex">
                        {page_icon}
                    </li>
                    {ancestor_crumb}
                    <BreadcrumbItem class="min-w-0">
                        <BreadcrumbPage class="truncate">{page_label}</BreadcrumbPage>
                    </BreadcrumbItem>
                </BreadcrumbList>
            </Breadcrumb>
            <div class="ml-auto flex items-center gap-2">
                <AvatarStack people=people />
            </div>
        </header>
    }
}
