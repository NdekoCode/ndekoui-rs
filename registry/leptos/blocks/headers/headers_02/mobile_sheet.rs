use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::MenuIcon;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::selected_mark::SelectedMark;
use crate::components::ui::sheet::{
    Sheet, SheetContent, SheetDescription, SheetFooter, SheetHeader, SheetSide, SheetTitle,
    SheetTrigger,
};

use super::brand_mark::FernpostMark;
use super::data::NavLink;

const LINK: &str = "text-foreground hover:bg-foreground/5 aria-[current=page]:bg-foreground/5 focus-visible:ring-ring/25 flex h-11 items-center justify-between rounded-md px-3 text-base font-medium transition-colors outline-none focus-visible:ring-[3px]";

fn current_attribute_of(is_current: bool) -> Option<&'static str> {
    if is_current {
        return Some("page");
    }
    None
}

/// The menu on phones: a sheet from the right with the same links, the
/// current one ticked, and the two actions at its foot. Following a link
/// closes it.
#[component]
pub fn MobileSheet(
    links: &'static [NavLink],
    current_id: Signal<&'static str>,
    #[prop(into)] on_navigate: Callback<&'static str>,
) -> impl IntoView {
    let is_open = RwSignal::new(false);
    let open = Signal::derive(move || is_open.get());
    let trigger_variant = button_variants(ButtonVariant::Ghost, ButtonSize::Icon);
    let trigger_class = cn(&[&trigger_variant, "md:hidden"]);
    let link_of = move |link: &'static NavLink| {
        let id = link.id;
        let is_current = move || current_id.get() == id;
        let navigate = move |_| {
            on_navigate.run(id);
            is_open.set(false);
        };
        view! {
            <li>
                <a
                    href=link.href
                    aria-current=move || current_attribute_of(is_current())
                    on:click=navigate
                    class=LINK
                >
                    {link.label}
                    <Show when=is_current>
                        <SelectedMark />
                    </Show>
                </a>
            </li>
        }
    };
    // Built inside the sheet, so the rows see its context.
    let items = move || {
        let rows = links.iter().map(link_of);
        rows.collect_view()
    };
    view! {
        <Sheet open=open on_open_change=move |value: bool| is_open.set(value)>
            <SheetTrigger class=trigger_class attr:aria-label="Open menu">
                <MenuIcon />
            </SheetTrigger>
            <SheetContent side=SheetSide::Right>
                <SheetHeader>
                    <SheetTitle class="flex items-center gap-2">
                        <FernpostMark />
                        "Fernpost"
                    </SheetTitle>
                    <SheetDescription>"Newsletters for people who write every week"</SheetDescription>
                </SheetHeader>
                <nav aria-label="Main">
                    <ul class="flex flex-col gap-0.5">{items}</ul>
                </nav>
                <SheetFooter>
                    <Button variant=ButtonVariant::Outline size=ButtonSize::Lg href="#">
                        "Sign in"
                    </Button>
                    <Button size=ButtonSize::Lg href="#">
                        "Start writing"
                    </Button>
                </SheetFooter>
            </SheetContent>
        </Sheet>
    }
}
