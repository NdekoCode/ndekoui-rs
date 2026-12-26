use leptos::context::Provider;
use leptos::html::Div;
use leptos::prelude::*;
use ndekoui_leptos::dismiss::{DismissOptions, use_dismiss};
use ndekoui_leptos::motion::{
    BothNodes, MorphOptions, MorphSwap, PresenceMotion, Target, Transition, use_morph,
    use_morph_group, use_presence, without_moves,
};
use ndekoui_leptos::{cn, use_id, use_prefers_reduced_motion};

const DEFAULT_TRANSITION: Transition = Transition::spring(0.4, 0.1);

const FRAME: &str = "popover-trigger";

const LABEL: &str = "popover-button";

const CONTENT: &str = "surface-raised absolute overflow-hidden rounded-xl p-2";

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MorphingPopoverVariants {
    pub initial: Target,
    pub animate: Target,
    pub exit: Target,
}

impl Default for MorphingPopoverVariants {
    fn default() -> Self {
        Self {
            initial: Target::NONE,
            animate: Target::NONE,
            exit: Target::NONE,
        }
    }
}

#[derive(Clone, Copy)]
struct PopoverContext {
    is_open: Signal<bool>,
    own_open: RwSignal<bool>,
    on_open_change: Option<Callback<bool>>,
    motion: Signal<PresenceMotion>,
    content_id: StoredValue<String>,
}

impl PopoverContext {
    fn set_open(self, open: bool) {
        self.own_open.set(open);
        if let Some(on_open_change) = self.on_open_change {
            on_open_change.run(open);
        }
    }
}

fn content_motion(
    variants: MorphingPopoverVariants,
    transition: Transition,
    should_reduce_motion: bool,
) -> PresenceMotion {
    let motion = PresenceMotion {
        initial: variants.initial,
        animate: variants.animate,
        exit: variants.exit,
        transition,
        delay: 0.0,
        exit_transition: transition,
        exit_delay: 0.0,
    };
    if should_reduce_motion {
        return without_moves(motion);
    }
    motion
}

#[component]
pub fn MorphingPopover(
    #[prop(into, default = Signal::stored(DEFAULT_TRANSITION))] transition: Signal<Transition>,
    #[prop(optional)] default_open: bool,
    #[prop(into, optional)] open: MaybeProp<bool>,
    #[prop(into, optional)] on_open_change: Option<Callback<bool>>,
    #[prop(into, optional)] variants: Signal<MorphingPopoverVariants>,
    #[prop(into, optional)] class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let own_open = RwSignal::new(default_open);
    let is_open = Signal::derive(move || {
        let given = open.get();
        given.unwrap_or_else(|| own_open.get())
    });
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = Signal::derive(move || {
        let reduces_motion = should_reduce_motion.get();
        content_motion(variants.get(), transition.get(), reduces_motion)
    });
    let id = use_id();
    let context = PopoverContext {
        is_open,
        own_open,
        on_open_change,
        motion,
        content_id: StoredValue::new(format!("popover-content-{id}")),
    };
    let group = use_morph_group(is_open, transition, MorphSwap::Crossfade);
    let root_class = move || {
        let caller_class = class.get().unwrap_or_default();
        cn(&["relative flex items-center justify-center", &caller_class])
    };

    view! {
        <div class=root_class>
            <Provider value=context>
                <Provider value=group>{children()}</Provider>
            </Provider>
        </div>
    }
}

#[component]
pub fn MorphingPopoverTrigger(
    #[prop(optional)] as_child: bool,
    #[prop(into, optional)] class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let context = expect_context::<PopoverContext>();
    let frame = use_morph(MorphOptions::source(FRAME));
    let expanded = move || context.is_open.get().to_string();
    let controls = context.content_id.get_value();
    if as_child {
        return view! {
            <button
                type="button"
                node_ref=frame
                class=move || class.get()
                on:click=move |_| context.set_open(true)
                aria-expanded=expanded
                aria-controls=controls
            >
                {children()}
            </button>
        }
        .into_any();
    }
    let label = use_morph(MorphOptions::source(LABEL));

    view! {
        <div node_ref=frame on:click=move |_| context.set_open(true)>
            <button
                node_ref=label
                class=move || class.get()
                aria-expanded=expanded
                aria-controls=controls
            >
                {children()}
            </button>
        </div>
    }
    .into_any()
}

#[component]
pub fn MorphingPopoverContent(
    #[prop(into, optional)] class: MaybeProp<String>,
    children: ChildrenFn,
) -> impl IntoView {
    let context = expect_context::<PopoverContext>();
    let presence = use_presence(context.is_open, context.motion);
    let content = NodeRef::<Div>::new();
    let popup = Signal::derive_local(move || {
        let element = content.get()?;
        Some(element.into())
    });
    use_dismiss(DismissOptions {
        open: context.is_open,
        popup,
        on_dismiss: Some(Callback::new(move |_| context.set_open(false))),
        ..DismissOptions::new()
    });
    let children = StoredValue::new(children);
    let content_class = move || {
        let caller_class = class.get().unwrap_or_default();
        cn(&[CONTENT, &caller_class])
    };

    view! {
        <Show when=move || presence.is_mounted()>
            {
                let frame = use_morph(MorphOptions::layer(FRAME));
                view! {
                    <div
                        node_ref=BothNodes(content, BothNodes(frame, presence.node()))
                        id=context.content_id.get_value()
                        role="dialog"
                        aria-modal="true"
                        class=content_class
                        style=move || presence.style()
                    >
                        {children.with_value(|children| children())}
                    </div>
                }
            }
        </Show>
    }
}
