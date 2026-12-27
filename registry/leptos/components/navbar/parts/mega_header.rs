use leptos::ev;
use leptos::html::{Button as ButtonElement, Div};
use leptos::prelude::*;
use ndekoui_leptos::icons::{MenuIcon, XIcon};
use ndekoui_leptos::motion::use_scroll;
use ndekoui_leptos::{cn, use_id};

use crate::components::ui::button::{Button, ButtonVariant};

use super::mega_drawer::MegaDrawer;
use super::mega_menu::MegaMenu;
use super::mega_model::{HeaderActions, MegaMenuEntry, NavLink};

const SCROLLED_AFTER_PX: f64 = 50.0;

const BAR: &str = "mx-auto mt-2 max-w-7xl px-6 transition-[max-width,padding,background-color,border-color,border-radius,box-shadow,backdrop-filter] duration-300 lg:px-12";

const SCROLLED_BAR: &str = "bg-background/50 hairline-ring ring-border max-w-5xl rounded-2xl border border-transparent backdrop-blur-lg lg:px-5";

const GLASS_BAR: &str = "bg-background/85 hairline-ring mt-4 max-w-6xl rounded-2xl shadow-[0_1px_2px_rgb(0_0_0/0.04),0_16px_40px_-20px_rgb(0_0_0/0.16)] ring-white/50 backdrop-blur-lg lg:px-5 dark:ring-white/10";

const DRAWER: &str = "mb-6 hidden w-full items-center justify-end space-y-8 border border-transparent lg:mb-0 lg:flex lg:w-fit lg:gap-6 lg:space-y-0";

const DRAWER_SHEET: &str = "max-lg:bg-background max-lg:hairline-ring max-lg:ring-border max-lg:max-h-[calc(var(--navbar-window,100dvh)-7rem)] max-lg:overflow-y-auto max-lg:overscroll-contain max-lg:rounded-[22px] max-lg:p-6 max-lg:shadow-[0_1px_2px_rgb(0_0_0/0.04),0_16px_40px_-20px_rgb(0_0_0/0.16)] dark:max-lg:shadow-none";

const ACTION: &str = "border border-transparent px-2.5 text-sm max-lg:h-11";

fn menu_button_label_of(is_open: bool) -> &'static str {
    if is_open {
        return "Close menu";
    }
    "Open menu"
}

fn class_when(is_on: bool, class: &'static str) -> &'static str {
    if is_on {
        return class;
    }
    ""
}

#[component]
pub fn MegaHeader(
    #[prop(into)] logo: ViewFn,
    menus: &'static [MegaMenuEntry],
    links: &'static [NavLink],
    actions: HeaderActions,
    #[prop(optional)] glass: bool,
    #[prop(optional)] scroller_ref: Option<NodeRef<Div>>,
) -> impl IntoView {
    let is_open = RwSignal::new(false);
    let scroll_top = use_scroll(scroller_ref).y();
    let is_scrolled = Memo::new(move |_| scroll_top.get() > SCROLLED_AFTER_PX);
    let drawer_id = use_id();
    let controlled_id = drawer_id.clone();
    let menu_button = NodeRef::<ButtonElement>::new();
    let bar = NodeRef::<Div>::new();

    // NOTE: the focused link disappears with the drawer, and the browser would restart the keyboard
    // from the top of the page.
    Effect::new(move |_| {
        let is_shown = is_open.get();
        if !is_shown {
            return;
        }
        let listener = window_event_listener(ev::keydown, move |event| {
            let is_escape = event.key() == "Escape";
            if !is_escape {
                return;
            }
            is_open.set(false);
            let Some(button) = menu_button.get_untracked() else {
                return;
            };
            let _ = button.focus();
        });
        on_cleanup(move || listener.remove());
    });

    let close_drawer = Callback::new(move |()| is_open.set(false));
    let follow_action = Callback::new(move |_: ev::MouseEvent| is_open.set(false));
    let toggle_drawer = move |_| {
        let next = !is_open.get_untracked();
        is_open.set(next);
    };
    let frame_class = cn(&["fixed top-0 z-20 w-full px-2", class_when(glass, "px-4")]);
    let bar_class = move || {
        let has_scrolled = is_scrolled.get();
        let is_glass = glass && !has_scrolled;
        let scrolled = class_when(has_scrolled, SCROLLED_BAR);
        let ground = class_when(is_glass, GLASS_BAR);
        cn(&[BAR, scrolled, ground])
    };
    let menu_icon_class = Signal::derive(move || {
        let gone = class_when(is_open.get(), "scale-0 rotate-180 opacity-0");
        cn(&["size-6 duration-200", gone])
    });
    let close_icon_class = Signal::derive(move || {
        let gone = class_when(!is_open.get(), "scale-0 -rotate-180 opacity-0");
        cn(&["absolute inset-0 m-auto size-6 duration-200", gone])
    });
    let drawer_class = move || {
        let shown = class_when(is_open.get(), "block");
        cn(&[DRAWER, DRAWER_SHEET, shown])
    };
    let first_action_class = Signal::derive(move || {
        let gone = class_when(is_scrolled.get(), "lg:hidden");
        cn(&[ACTION, gone])
    });
    let scrolled_action_class = Signal::derive(move || {
        let shown = class_when(is_scrolled.get(), "lg:inline-flex");
        cn(&[ACTION, "hidden", shown])
    });

    view! {
        <header>
            <div class=frame_class>
                <div node_ref=bar class=bar_class>
                    <div class="relative flex flex-wrap items-center justify-between gap-6 py-3 lg:gap-0 lg:py-4">
                        <div class="flex w-full items-center justify-between lg:w-auto">
                            {logo.run()}
                            <button
                                node_ref=menu_button
                                type="button"
                                on:click=toggle_drawer
                                aria-label=move || menu_button_label_of(is_open.get())
                                aria-expanded=move || is_open.get().to_string()
                                aria-controls=controlled_id
                                class="relative z-20 -m-2.5 -mr-4 flex size-11 cursor-pointer items-center justify-center rounded-lg lg:hidden"
                            >
                                <MenuIcon stroke_width=1.5 class=menu_icon_class />
                                <XIcon stroke_width=1.5 class=close_icon_class />
                            </button>
                        </div>

                        <div class="hidden lg:block">
                            <MegaMenu menus=menus links=links anchor_ref=bar />
                        </div>

                        <div id=drawer_id class=drawer_class>
                            <MegaDrawer menus=menus links=links on_follow=close_drawer />
                            <div class="flex w-full flex-col space-y-3 sm:flex-row sm:gap-3 sm:space-y-0 md:w-fit">
                                <Button
                                    variant=ButtonVariant::Outline
                                    href=actions.secondary.href
                                    on_click=follow_action
                                    class=first_action_class
                                >
                                    {actions.secondary.label}
                                </Button>
                                <Button
                                    href=actions.primary.href
                                    on_click=follow_action
                                    class=first_action_class
                                >
                                    {actions.primary.label}
                                </Button>
                                <Button href=actions.scrolled.href class=scrolled_action_class>
                                    {actions.scrolled.label}
                                </Button>
                            </div>
                        </div>
                    </div>
                </div>
            </div>
        </header>
    }
}
