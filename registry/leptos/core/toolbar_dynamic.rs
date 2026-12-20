use leptos::ev;
use leptos::html::{Div, Input};
use leptos::prelude::*;
use ndekoui_leptos::dismiss::{DismissOptions, use_dismiss};
use ndekoui_leptos::icons::{ArrowLeftIcon, SearchIcon, UserIcon};
use ndekoui_leptos::motion::Transition;
use ndekoui_leptos::use_prefers_reduced_motion;

const TRANSITION: Transition = Transition::spring(0.2, 0.1);

const OPEN_WIDTH: &str = "300px";

const CLOSED_WIDTH: &str = "98px";

const BUTTON: &str = "text-muted-foreground hover:bg-foreground/5 hover:text-foreground focus-visible:ring-ring relative flex h-9 w-9 shrink-0 scale-100 appearance-none items-center justify-center rounded-lg transition-[color,background-color,scale] duration-150 ease-(--ease-out-strong) select-none focus-visible:ring-2 focus-visible:outline-hidden active:scale-[0.97] disabled:pointer-events-none disabled:opacity-50";

const FIELD: &str = "hairline-ring ring-border text-foreground placeholder:text-muted-foreground focus-visible:ring-ring/25 h-9 w-full rounded-lg bg-transparent p-2 text-base focus:outline-hidden focus-visible:ring-[3px] md:text-[13px]";

fn toolbar_width_of(is_open: bool) -> &'static str {
    if is_open {
        return OPEN_WIDTH;
    }
    CLOSED_WIDTH
}

/// The toolbar's width, and how it gets there once the page has it.
fn toolbar_style_of(is_open: bool, moves: bool) -> String {
    let width = toolbar_width_of(is_open);
    if !moves {
        return format!("width:{width}");
    }
    let timing = TRANSITION.css_timing();
    let transition = timing.transition("width");
    format!("width:{width};transition:{transition}")
}

/// A toolbar that widens into a search field, and closes on its back button
/// or on a press outside.
#[component]
pub fn ToolbarDynamic() -> impl IntoView {
    let is_open = RwSignal::new(false);
    let is_mounted = RwSignal::new(false);
    let container = NodeRef::<Div>::new();
    let should_reduce_motion = use_prefers_reduced_motion();
    // Effects run after mount, and never on the server.
    Effect::new(move |_| is_mounted.set(true));
    let popup = Signal::derive_local(move || {
        let element = container.get()?;
        Some(element.into())
    });
    use_dismiss(DismissOptions {
        open: is_open.into(),
        popup,
        escape_key: Signal::stored(false),
        on_dismiss: Some(Callback::new(move |_| is_open.set(false))),
        ..DismissOptions::new()
    });
    let style = move || {
        let can_move = !should_reduce_motion.get();
        let moves = is_mounted.get() && can_move;
        toolbar_style_of(is_open.get(), moves)
    };

    view! {
        <div class="absolute bottom-8" node_ref=container>
            <div class="bg-card hairline-ring ring-border h-full w-full rounded-xl shadow-[0_1px_2px_rgb(0_0_0/0.04)]">
                <div style=style>
                    <div class="overflow-hidden p-2">
                        <Show
                            when=move || is_open.get()
                            fallback=move || {
                                view! {
                                    <div class="flex space-x-2">
                                        <ToolButton disabled=true label="User profile">
                                            <UserIcon class="size-5" />
                                        </ToolButton>
                                        <ToolButton
                                            on_click=move |_| is_open.set(true)
                                            label="Search notes"
                                        >
                                            <SearchIcon class="size-5" />
                                        </ToolButton>
                                    </div>
                                }
                            }
                        >
                            <div class="flex space-x-2">
                                <ToolButton on_click=move |_| is_open.set(false) label="Back">
                                    <ArrowLeftIcon class="size-5" />
                                </ToolButton>
                                <SearchField />
                            </div>
                        </Show>
                    </div>
                </div>
            </div>
        </div>
    }
}

/// One of the toolbar's buttons.
#[component]
fn ToolButton(
    #[prop(into, optional)] on_click: Option<Callback<ev::MouseEvent>>,
    #[prop(optional)] disabled: bool,
    label: &'static str,
    children: Children,
) -> impl IntoView {
    let click = move |event: ev::MouseEvent| {
        if let Some(on_click) = on_click {
            on_click.run(event);
        }
    };

    view! {
        <button class=BUTTON type="button" on:click=click disabled=disabled aria-label=label>
            {children()}
        </button>
    }
}

/// The search field, which takes the focus as it comes into the page.
#[component]
fn SearchField() -> impl IntoView {
    let field = NodeRef::<Input>::new();
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        if let Some(field) = field.get() {
            let _ = field.focus();
        }
    });

    view! {
        <div class="relative w-full">
            <input
                class=FIELD
                node_ref=field
                aria-label="Search notes"
                placeholder="Search notes"
            />
            <div class="absolute top-0 right-1 flex h-full items-center justify-center"></div>
        </div>
    }
}
