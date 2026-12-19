use leptos::html::Span;
use leptos::prelude::*;
use ndekoui_leptos::icons::{ChevronLeftIcon, ChevronRightIcon, PauseIcon, PlayIcon};
use ndekoui_leptos::tabs::{
    Tabs as TabsPrimitive, TabsList as TabsListPrimitive, TabsTab as TabsTabPrimitive,
};

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Swap;

use super::data::{SLIDES, Slide};

const TAB: &str = "group/dot focus-visible:ring-ring focus-visible:ring-offset-background flex h-8 cursor-pointer items-center rounded-full px-1 outline-none focus-visible:ring-2 focus-visible:ring-offset-2";

const TRACK: &str = "bg-foreground/15 group-hover/dot:bg-foreground/25 group-data-active/dot:bg-foreground/20 relative h-1 w-6 overflow-hidden rounded-full transition-colors duration-150";

const FILL: &str = "bg-foreground absolute inset-0 origin-left rounded-full";

fn rotation_label_of(is_rotating: bool) -> &'static str {
    if is_rotating {
        return "Pause the quotes";
    }
    "Play the quotes"
}

/// While the quotes turn, the bar of the current one fills from empty; at rest it is full.
fn fill_style_of(is_rotating: bool) -> &'static str {
    if is_rotating {
        return "transform: scaleX(0)";
    }
    "transform: scaleX(1)"
}

fn is_slide_id(value: &str) -> bool {
    SLIDES.iter().any(|slide| slide.id == value)
}

fn tab_label_of(position: usize, slide: &Slide) -> String {
    let count = SLIDES.len();
    format!("Quote {position} of {count}, {}", slide.person.name)
}

fn dot_of(
    (index, slide): (usize, &'static Slide),
    active_id: Signal<&'static str>,
    is_rotating: Signal<bool>,
    fill_ref: NodeRef<Span>,
    tab_id_base: StoredValue<String>,
    panel_id: StoredValue<String>,
) -> impl IntoView {
    let is_active = move || active_id.get() == slide.id;
    let position = index + 1;
    let label = tab_label_of(position, slide);
    let tab_id = tab_id_base.with_value(|base| tab_id_of(base, slide.id));
    view! {
        <TabsTabPrimitive
            value=slide.id
            id=tab_id
            class=TAB
            attr:aria-controls=panel_id.get_value()
            attr:aria-label=label
        >
            <span class=TRACK>
                <Show when=is_active>
                    <span
                        node_ref=fill_ref
                        style=move || fill_style_of(is_rotating.get())
                        class=FILL
                    />
                </Show>
            </span>
        </TabsTabPrimitive>
    }
}

/// Play or Pause, the previous and next quote, and a dot per quote whose bar fills with the time
/// the current one has left.
#[component]
pub fn CarouselControls(
    #[prop(into)] active_id: Signal<&'static str>,
    #[prop(into)] is_rotating: Signal<bool>,
    fill_ref: NodeRef<Span>,
    tab_id_base: String,
    panel_id: String,
    #[prop(into)] on_pick: Callback<String>,
    #[prop(into)] on_previous: Callback<()>,
    #[prop(into)] on_next: Callback<()>,
    #[prop(into)] on_toggle_rotation: Callback<()>,
) -> impl IntoView {
    let tab_id_base = StoredValue::new(tab_id_base);
    let panel_id = StoredValue::new(panel_id);
    let value = Signal::derive(move || active_id.get().to_string());
    let pick_tab = move |value: String| {
        if is_slide_id(&value) {
            on_pick.run(value);
        }
    };
    let swap_key = Signal::derive(move || is_rotating.get().to_string());
    let rotation_label = move || rotation_label_of(is_rotating.get());
    let dots = move || {
        let dots = SLIDES.iter().enumerate().map(|entry| {
            dot_of(
                entry,
                active_id,
                is_rotating,
                fill_ref,
                tab_id_base,
                panel_id,
            )
        });
        dots.collect_view()
    };
    view! {
        <div class="flex items-center gap-1">
            <Button
                r#type="button"
                variant=ButtonVariant::Ghost
                size=ButtonSize::IconSm
                attr:aria-label=rotation_label
                on_click=move |_| on_toggle_rotation.run(())
                class="text-muted-foreground"
            >
                <Swap swap_key=swap_key>
                    <Show when=move || is_rotating.get() fallback=|| view! { <PlayIcon /> }>
                        <PauseIcon />
                    </Show>
                </Swap>
            </Button>
            <Button
                r#type="button"
                variant=ButtonVariant::Outline
                size=ButtonSize::IconSm
                attr:aria-label="Show the previous quote"
                on_click=move |_| on_previous.run(())
            >
                <ChevronLeftIcon />
            </Button>
            <TabsPrimitive value=value on_value_change=pick_tab>
                <TabsListPrimitive
                    activate_on_focus=true
                    attr:aria-label="Choose a quote"
                    class="flex items-center px-1"
                >
                    {dots}
                </TabsListPrimitive>
            </TabsPrimitive>
            <Button
                r#type="button"
                variant=ButtonVariant::Outline
                size=ButtonSize::IconSm
                attr:aria-label="Show the next quote"
                on_click=move |_| on_next.run(())
            >
                <ChevronRightIcon />
            </Button>
        </div>
    }
}

pub fn tab_id_of(base: &str, slide_id: &str) -> String {
    format!("{base}-tab-{slide_id}")
}
