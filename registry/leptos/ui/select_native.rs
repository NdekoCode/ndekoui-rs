use leptos::attribute_interceptor::AttributeInterceptor;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::ChevronDownIcon;

use crate::components::lib::recipes::CONTROL_RECIPE;

const SELECT: &str = "peer cursor-pointer appearance-none";

const MULTIPLE_SELECT: &str = "[&_option:checked]:bg-foreground/5 py-1 *:px-2.5 *:py-1";

const SINGLE_SELECT: &str = "h-8 ps-2.5 pe-8";

const CHEVRON: &str = "text-muted-foreground peer-aria-invalid:text-destructive-ink pointer-events-none absolute inset-y-0 end-0 flex h-full w-8 items-center justify-center peer-disabled:opacity-50";

/// The classes that depend on whether the list shows every option.
fn layout_classes(multiple: bool) -> &'static str {
    if multiple {
        return MULTIPLE_SELECT;
    }
    SINGLE_SELECT
}

/// The browser's `<select>` on the shared control recipe, with a chevron
/// when it shows one option at a time. Its `<option>` children come as
/// they are; mark the starting one with `selected`. Its other attributes,
/// such as `id` and `name`, reach the `<select>` through `attr:`, and its
/// events through `on:`.
#[component]
pub fn SelectNative(
    #[prop(into, optional)] class: MaybeProp<String>,
    /// Shows every option as a list, without the chevron.
    #[prop(into, optional)]
    multiple: Signal<bool>,
    children: ChildrenFn,
) -> impl IntoView {
    let classes = Signal::derive(move || {
        let is_multiple = multiple.get();
        let layout = layout_classes(is_multiple);
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&[CONTROL_RECIPE, SELECT, layout, &caller_classes])
    });
    let shows_chevron = move || !multiple.get();
    let children = StoredValue::new(children);

    view! {
        <AttributeInterceptor let:attrs>
            <div class="relative flex">
                <select
                    data-slot="select-native"
                    multiple=multiple
                    class={classes}
                    {..attrs}
                >
                    {children.with_value(|children| children())}
                </select>
                <Show when=shows_chevron>
                    <span class=CHEVRON>
                        <ChevronDownIcon class="size-4" />
                    </span>
                </Show>
            </div>
        </AttributeInterceptor>
    }
}
