use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::ChevronDownIcon;
use ndekoui_leptos::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};
use ndekoui_leptos::position::Align;
use ndekoui_leptos::use_prefers_reduced_motion;

use crate::components::ui::animated_size::{AnimatedSize, AnimatedSizeAs, SizeAxis};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuRadioGroup, DropdownMenuRadioItem,
    DropdownMenuTrigger,
};

const MERGE_METHODS: [MergeMethod; 3] =
    [MergeMethod::Merge, MergeMethod::Squash, MergeMethod::Rebase];

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum MergeMethod {
    Merge,
    Squash,
    Rebase,
}

struct MergeOption {
    label: &'static str,
    description: &'static str,
}

fn merge_option_of(merge_method: MergeMethod) -> &'static MergeOption {
    match merge_method {
        MergeMethod::Merge => &MergeOption {
            label: "Merge pull request",
            description: "All commits from this branch will be added to the base branch via a merge commit.",
        },
        MergeMethod::Squash => &MergeOption {
            label: "Squash and merge",
            description: "The 6 commits from this branch will be combined into one commit in the base branch.",
        },
        MergeMethod::Rebase => &MergeOption {
            label: "Rebase and merge",
            description: "The 6 commits from this branch will be rebased and added to the base branch.",
        },
    }
}

const SEGMENT: &str = "rounded-none first:rounded-s-full last:rounded-e-full focus-visible:z-10";

const SWAP_TRANSITION: Transition = Transition::tween(0.15, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

const LABEL_VARIANTS: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        blur: Some(2.0),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        blur: Some(0.0),
        ..Target::NONE
    },
    exit: Target {
        opacity: Some(0.0),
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

fn label_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    LABEL_VARIANTS
}

fn merge_method_text(merge_method: MergeMethod) -> &'static str {
    match merge_method {
        MergeMethod::Merge => "merge",
        MergeMethod::Squash => "squash",
        MergeMethod::Rebase => "rebase",
    }
}

fn merge_method_from_text(text: &str) -> Option<MergeMethod> {
    match text {
        "merge" => Some(MergeMethod::Merge),
        "squash" => Some(MergeMethod::Squash),
        "rebase" => Some(MergeMethod::Rebase),
        _ => None,
    }
}

fn value_of(value: MergeMethod) -> impl IntoView + use<> {
    let option = merge_option_of(value);
    let value_2 = merge_method_text(value);
    let text = option.label;
    let text_2 = option.description;
    view! {
        <DropdownMenuRadioItem value=value_2 close_on_click=true class="h-auto items-start py-2">
            <span class="flex flex-col gap-1">
                <span class="font-medium">{text}</span>
                <span class="text-muted-foreground text-xs">{text_2}</span>
            </span>
        </DropdownMenuRadioItem>
    }
}

/// A merge button whose menu picks the method, and the label resizes to the
/// choice.
#[component]
pub fn Button40() -> impl IntoView {
    let method: RwSignal<MergeMethod> = RwSignal::new(MergeMethod::Merge);
    let should_reduce_motion = use_prefers_reduced_motion();
    let label_variants = move || label_variants_of(should_reduce_motion.get());
    let swap = use_swap(
        Signal::derive(move || method.get()),
        |method: &MergeMethod| *method,
    );
    let swap_motion = Signal::derive(label_variants);
    let merge_methods = move || {
        let merge_methods = MERGE_METHODS.iter().copied().map(value_of);
        merge_methods.collect_view()
    };
    let class = cn(&[
        &button_variants(ButtonVariant::Default, ButtonSize::Icon),
        SEGMENT,
    ]);
    let value = Signal::derive(move || merge_method_text(method.get()).to_string());
    let select_method = move |next_method: MergeMethod| method.set(next_method);
    view! {
        <div class="inline-flex -space-x-px">
            <Button class=SEGMENT>
                <AnimatedSize
                    axis=SizeAxis::Width
                    r#as=AnimatedSizeAs::Span
                    content_class="relative flex"
                >
                    <For each=move || swap.rows() key=|row| row.key let:row>
                        <SwapRow method=row.item presence=row.presence motion=swap_motion />
                    </For>
                </AnimatedSize>
            </Button>
            <DropdownMenu>
                <DropdownMenuTrigger class=class attr:aria-label="Merge options">
                    <ChevronDownIcon />
                </DropdownMenuTrigger>
                <DropdownMenuContent align=Align::End side_offset=4.0 class="max-w-64 md:max-w-xs">
                    <DropdownMenuRadioGroup
                        value=value
                        on_value_change=move |value: String| if let Some(next_method) = merge_method_from_text(&value) { select_method(next_method) }
                    >
                        {merge_methods}
                    </DropdownMenuRadioGroup>
                </DropdownMenuContent>
            </DropdownMenu>
        </div>
    }
}

/// One value of the swap, entering and leaving its place.
#[component]
fn SwapRow(
    method: MergeMethod,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    let selected_label = merge_option_of(method).label;
    view! {
        <span class="flex" style=move || presence.style() node_ref=presence.node()>
            {selected_label}
        </span>
    }
}
