use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{IconProps, MenuIcon, XIcon};
use ndekoui_leptos::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};
use ndekoui_leptos::use_prefers_reduced_motion;

use crate::components::ui::accordion::{
    Accordion, AccordionContent, AccordionItem, AccordionTrigger,
};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::collapsible::{CollapsibleContent, CollapsibleTrigger};
use crate::components::ui::selected_mark::SelectedMark;

use super::data::{LinkGroup, MenuLink, PRODUCT_LINKS, PlainLink, RESOURCE_LINKS, SOLUTION_GROUPS};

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

fn toggle_glyph_icon(key: &str) -> AnyView {
    match key {
        "close" => view! { <XIcon /> }.into_any(),
        _ => view! { <MenuIcon /> }.into_any(),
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

fn link_of(link: &'static MenuLink, on_navigate: Callback<()>) -> impl IntoView + use<> {
    let href = link.href;
    let glyph = (link.icon)(IconProps::builder().class("size-3.5").build());
    let aria_current = current_attribute_of(link.is_current);
    let class = cn(&[ROW, "aria-[current=page]:bg-foreground/5"]);
    let mark = link
        .is_current
        .then(|| view! { <SelectedMark class="ms-auto" /> });
    view! {
        <li>
            <a
                href=href
                aria-current=aria_current
                class=class
                on:click=move |_| on_navigate.run(())
            >
                <span
                    class="keycap-3d text-muted-foreground flex size-7 shrink-0 items-center justify-center rounded-lg"
                >
                    {glyph}
                </span>
                {link.title}
                {mark}
            </a>
        </li>
    }
}

fn link_of_2(link: &'static PlainLink, on_navigate: Callback<()>) -> impl IntoView + use<> {
    let href = link.href;
    view! {
        <li>
            <a href=href class=ROW on:click=move |_| on_navigate.run(())>{link.title}</a>
        </li>
    }
}

fn group_of(group: &'static LinkGroup, on_navigate: Callback<()>) -> impl IntoView + use<> {
    let links = group
        .links
        .iter()
        .map(|entry| link_of_2(entry, on_navigate));
    let links = links.collect_view();
    view! {
        <div class="flex flex-col gap-0.5">
            <p class="text-muted-foreground px-2 py-1 text-xs font-medium">{group.label}</p>
            <ul class="flex flex-col">{links}</ul>
        </div>
    }
}

#[component]
pub fn MobileMenuTrigger(is_open: Signal<bool>) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let icon_variants = move || icon_variants_of(should_reduce_motion.get());
    let glyph = move || toggle_glyph_of(is_open.get());
    let swap = use_swap(Signal::derive(glyph), |glyph: &&'static str| *glyph);
    let swap_motion = Signal::derive(icon_variants);
    let class = cn(&[
        &button_variants(ButtonVariant::Ghost, ButtonSize::Icon),
        "md:hidden",
    ]);
    view! {
        <CollapsibleTrigger class=class attr:aria-label=move || toggle_label_of(is_open.get())>
            <For each=move || swap.rows() key=|row| row.key let:row>
                <SwapRow glyph=row.item presence=row.presence motion=swap_motion />
            </For>
        </CollapsibleTrigger>
    }
}

#[component]
fn MobileIconLinks(
    links: &'static [MenuLink],
    #[prop(into)] on_navigate: Callback<()>,
) -> impl IntoView {
    let links = links.iter().map(|entry| link_of(entry, on_navigate));
    let links = links.collect_view();
    view! { <ul class="flex flex-col">{links}</ul> }
}

#[component]
pub fn MobileMenuPanel(#[prop(into)] on_navigate: Callback<()>) -> impl IntoView {
    let solution_groups = {
        move || {
            let solution_groups = SOLUTION_GROUPS
                .iter()
                .map(|entry| group_of(entry, on_navigate));
            solution_groups.collect_view()
        }
    };
    let default_value = vec!["resources".to_string()];
    view! {
        <CollapsibleContent class="md:hidden">
            <nav aria-label="Main" class="flex flex-col gap-4 pt-2 pb-5">
                <Accordion default_value=default_value.clone()>
                    <AccordionItem value="product" class="border-b-0">
                        <AccordionTrigger class="px-2 text-sm">"Product"</AccordionTrigger>
                        <AccordionContent>
                            <MobileIconLinks
                                links=PRODUCT_LINKS
                                on_navigate=move |_| on_navigate.run(())
                            />
                        </AccordionContent>
                    </AccordionItem>
                    <AccordionItem value="solutions" class="border-b-0">
                        <AccordionTrigger class="px-2 text-sm">"Solutions"</AccordionTrigger>
                        <AccordionContent class="flex flex-col gap-3">
                            {solution_groups}
                        </AccordionContent>
                    </AccordionItem>
                    <AccordionItem value="resources" class="border-b-0">
                        <AccordionTrigger class="px-2 text-sm">"Resources"</AccordionTrigger>
                        <AccordionContent>
                            <MobileIconLinks
                                links=RESOURCE_LINKS
                                on_navigate=move |_| on_navigate.run(())
                            />
                        </AccordionContent>
                    </AccordionItem>
                </Accordion>
                <a href="#" class=ROW on:click=move |_| on_navigate.run(())>"Pricing"</a>
                <div class="flex flex-col gap-2 px-2">
                    <Button variant=ButtonVariant::Outline size=ButtonSize::Lg href="#">
                        "Sign in"
                    </Button>
                    <Button size=ButtonSize::Lg href="#">"Start free"</Button>
                </div>
            </nav>
        </CollapsibleContent>
    }
}

/// One value of the swap, entering and leaving its place.
#[component]
fn SwapRow(
    glyph: &'static str,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    view! {
        <span class="flex" style=move || presence.style() node_ref=presence.node()>
            {toggle_glyph_icon(glyph)}
        </span>
    }
}
