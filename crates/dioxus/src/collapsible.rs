//! The headless collapsible: Base UI's `Collapsible`, for Dioxus.
//!
//! ```ignore
//! use ndekoui_dioxus::collapsible::{Collapsible, CollapsiblePanel, CollapsibleTrigger};
//!
//! rsx! {
//!     Collapsible {
//!         CollapsibleTrigger { "Show the files" }
//!         CollapsiblePanel { "pricing-copy.docx" }
//!     }
//! }
//! ```
//!
//! The trigger opens and closes the panel. The panel is measured as it
//! opens and closes and writes `--collapsible-panel-height` and
//! `--collapsible-panel-width`, so a CSS transition or animation can move
//! its size from `data-starting-style` and to `data-ending-style`; it leaves
//! the page once its exit animations have finished, unless `keep_mounted`.
//! With `hidden_until_found`, the closed panel stays in the page as
//! `hidden="until-found"`, and the browser's find-in-page opens it at once.
//!
//! A script run by `document::eval` reads the panel's motion and size,
//! holds its styles for a moment as Base UI does, and listens for
//! find-in-page, since Dioxus desktop and mobile run Rust outside the
//! webview. It finds the panel by the transition's `data-ndekoui-transition`
//! mark. Base UI's React-only `Activity` handling has no Dioxus form.

use dioxus::core::Task;
use dioxus::document::{Eval, EvalError};
use dioxus::prelude::*;
use ndekoui_core::collapsible::{
    PANEL_TRANSITION, PANEL_VARIABLES, PanelMotion, PanelMotionStyle, PanelPass, PanelPassInput,
    PanelSize, PartIdState, SizeVariables, drawn_size, is_panel_hidden,
    keeps_hidden_starting_style, panel_motion_of, panel_pass, panel_status, registered_id,
    renders_panel, size_variable, stops_forcing_idle,
};
use ndekoui_core::transition_status::TransitionStatus;
use serde::{Deserialize, Serialize};

use crate::button::{Button as ButtonPrimitive, bool_text, presence};
use crate::id::use_id;
use crate::motion::{TransitionPresence, use_open_change_complete, use_transition_status_with};

const SCRIPT: &str = include_str!("collapsible.js");

/// Where the script takes the panel's transition mark.
const MARK_SLOT: &str = "__MARK__";

/// Answers once the next frame starts, as Base UI's `AnimationFrame`.
const WAIT_FOR_FRAME: &str = r#"
await new Promise((resolve) => requestAnimationFrame(resolve));
return true;
"#;

/// The namespace Dioxus writes an attribute as one inline style property in.
const STYLE_NAMESPACE: &str = "style";

const ANIMATION_NAME: &str = "animation-name";

const NO_ANIMATION: &str = "none";

/// What a root shares with its trigger and panel: a collapsible's root, or
/// an accordion's item.
#[derive(Clone, Copy)]
pub(crate) struct CollapsibleContext {
    /// Whether the panel is open, as the root last drew it.
    pub(crate) open: Signal<bool>,
    /// Opens or closes the panel, as the root decides.
    change_open: Callback<bool>,
    /// Whether the trigger ignores the user.
    pub(crate) disabled: Signal<bool>,
    /// The panel's transition status.
    pub(crate) transition: TransitionPresence,
    generated_id: CopyValue<String>,
    panel_ids: Signal<PartIdState>,
}

/// Starts the state of a root whose panel is open with `is_open`, which
/// `change_open` opens and closes, and shares it with the parts below.
pub(crate) fn use_collapsible_root(
    is_open: bool,
    change_open: Callback<bool>,
    disabled: bool,
) -> CollapsibleContext {
    let transition = use_transition_status_with(is_open, PANEL_TRANSITION);
    let generated_id = use_id();
    let context = use_context_provider(|| CollapsibleContext {
        open: Signal::new(is_open),
        change_open,
        disabled: Signal::new(disabled),
        transition,
        generated_id: CopyValue::new(generated_id),
        panel_ids: Signal::new(PartIdState::Initial),
    });
    keep_current(context.open, is_open);
    keep_current(context.disabled, disabled);
    context
}

impl CollapsibleContext {
    /// Opens or closes the panel, as the root decides.
    pub(crate) fn change_open(self, next: bool) {
        self.change_open.call(next);
    }

    /// Opens a closed panel and closes an open one.
    pub(crate) fn toggle(self) {
        let current = *self.open.peek();
        self.change_open(!current);
    }

    /// The id the trigger's `aria-controls` names.
    pub(crate) fn panel_id(self) -> Option<String> {
        let generated = self.generated_id.read();
        let ids = self.panel_ids.read();
        ids.id_of(&generated)
    }
}

/// Base UI's `Collapsible.Root`: a `<div>` that holds whether its panel is
/// open. `open` holds the state for the caller, and `default_open` gives
/// the first one. Other attributes reach the `<div>` through `attributes`.
#[component]
pub fn Collapsible(
    /// Whether the panel is open, when the caller holds the state.
    open: Option<bool>,
    /// Whether the panel is open at first, when the caller does not hold
    /// the state.
    #[props(default)]
    default_open: bool,
    /// Runs with the new state each time the panel opens or closes.
    on_open_change: Option<EventHandler<bool>>,
    /// Whether the trigger ignores the user.
    #[props(default)]
    disabled: bool,
    /// The classes of the element.
    #[props(into)]
    class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let mut held_open = use_signal(|| default_open);
    let held = *held_open.read();
    let is_open = open.unwrap_or(held);
    // Tells the caller, then opens or closes the panel, unless the caller
    // holds the state.
    let change_open = use_callback(move |next: bool| {
        if let Some(handler) = on_open_change {
            handler.call(next);
        }
        held_open.set(next);
    });
    let context = use_collapsible_root(is_open, change_open, disabled);
    let transition = context.transition;

    rsx! {
        div {
            "data-open": presence(is_open),
            "data-closed": presence(!is_open),
            "data-disabled": presence(disabled),
            "data-starting-style": transition.starting_style(),
            "data-ending-style": transition.ending_style(),
            class,
            ..attributes,
            {children}
        }
    }
}

/// Base UI's `Collapsible.Trigger`: a `<button>` that opens and closes the
/// panel, with `aria-expanded` and, while open, `aria-controls`. Other
/// attributes reach the `<button>` through `attributes`.
#[component]
pub fn CollapsibleTrigger(
    /// Whether the trigger ignores the user, in place of the root's
    /// `disabled`.
    disabled: Option<bool>,
    /// The classes of the element.
    #[props(into)]
    class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let collapsible = use_context::<CollapsibleContext>();
    let transition = collapsible.transition;
    let is_open = *collapsible.open.read();
    let root_disabled = *collapsible.disabled.read();
    let is_disabled = disabled.unwrap_or(root_disabled);
    let panel_id = collapsible.panel_id();
    let controls = controls_of(is_open, panel_id);

    rsx! {
        ButtonPrimitive {
            disabled: is_disabled,
            class,
            onclick: move |_| collapsible.toggle(),
            "aria-expanded": bool_text(is_open),
            "aria-controls": controls,
            "data-panel-open": presence(is_open),
            "data-starting-style": transition.starting_style(),
            "data-ending-style": transition.ending_style(),
            attributes,
            {children}
        }
    }
}

/// What the trigger's `aria-controls` names: the panel while it is open.
fn controls_of(is_open: bool, panel_id: Option<String>) -> Option<String> {
    if !is_open {
        return None;
    }
    panel_id
}

/// What a pass of the panel's layout effect read from the render, waiting
/// for the script's reading of the page.
#[derive(Clone, Copy)]
struct PendingPass {
    is_open: bool,
    is_mounted: bool,
    status: Option<TransitionStatus>,
    prevents_open_animation: bool,
}

/// What the part asks the script.
#[derive(Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
enum PanelRequest {
    /// Read the panel's motion and size, after undoing what the last pass
    /// held, and the zero duration of a find-in-page opening when it
    /// closes.
    Read { number: u64, closing: bool },
    /// Reset the panel's alignment until the next frame, measure it, and
    /// give its transition no duration when it `skips`.
    OpenWithTransition { number: u64, skips: bool },
    /// Hold back the panel's animation for a moment, and give it no
    /// duration when it `skips`.
    OpenWithAnimation { skips: bool },
    /// Start the panel's animation again.
    RestartAnimation,
    /// Write `hidden="until-found"`.
    HiddenUntilFound,
    /// Stop.
    Close,
}

/// What the script tells the part.
#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
enum PanelEvent {
    /// The panel's computed motion and its scroll size.
    Reading {
        number: u64,
        animation_name: String,
        animation_duration: String,
        transition_duration: String,
        height: i32,
        width: i32,
    },
    /// The size of a panel that opens by its transition.
    Measured {
        number: u64,
        height: i32,
        width: i32,
    },
    /// Find-in-page revealed text in the panel.
    Match,
    /// The opening find-in-page asked for did not happen.
    Reverted,
}

/// What the panel keeps between renders, as Base UI's refs and states.
#[derive(Clone, Copy)]
struct PanelMemory {
    /// The size drawn, `None` drawing `auto`.
    measured: Signal<Option<PanelSize>>,
    /// The last size measured, which a keyframe panel that closes after its
    /// measure was cleared starts from.
    last_measured: CopyValue<Option<PanelSize>>,
    /// How the panel moved on the last pass.
    motion: CopyValue<PanelMotion>,
    /// Whether the panel was open from the start and has not closed since.
    prevents_mount_animation: CopyValue<bool>,
    /// Whether find-in-page opened the panel, so its next opening skips its
    /// motion.
    skips_next_open: CopyValue<bool>,
    /// Whether the panel draws its rest look while the collapsible still
    /// enters, after an opening without motion.
    forces_idle: Signal<bool>,
    /// How many times the panel's element has mounted.
    mounts: Signal<u64>,
    /// The script, once the panel first carries its mark.
    script: CopyValue<Option<Eval>>,
    /// The number of the last pass.
    passes: CopyValue<u64>,
    /// The pass waiting for its reading.
    pending: CopyValue<Option<PendingPass>>,
    /// Whether a frame has passed since the panel took its ending look.
    frame_passed: Signal<bool>,
    /// The frame wait under way.
    frame: CopyValue<Option<Task>>,
}

impl PanelMemory {
    fn new(starts_open: bool) -> Self {
        Self {
            measured: Signal::new(None),
            last_measured: CopyValue::new(None),
            motion: CopyValue::new(PanelMotion::None),
            prevents_mount_animation: CopyValue::new(starts_open),
            skips_next_open: CopyValue::new(false),
            forces_idle: Signal::new(false),
            mounts: Signal::new(0),
            script: CopyValue::new(None),
            passes: CopyValue::new(0),
            pending: CopyValue::new(None),
            frame_passed: Signal::new(false),
            frame: CopyValue::new(None),
        }
    }

    /// Draws `size`, and keeps it as the last measure when `keeps` is set.
    fn set_measured(self, size: Option<PanelSize>, keeps: bool) {
        if keeps {
            let mut last_measured = self.last_measured;
            last_measured.set(size);
        }
        let mut measured = self.measured;
        let has_changed = *measured.peek() != size;
        if has_changed {
            measured.set(size);
        }
    }

    fn clear_measured(self) {
        self.set_measured(None, false);
    }

    fn set_forces_idle(self, forces: bool) {
        let mut forces_idle = self.forces_idle;
        let has_changed = *forces_idle.peek() != forces;
        if has_changed {
            forces_idle.set(forces);
        }
    }

    fn set_skips_next_open(self, skips: bool) {
        let mut skips_next_open = self.skips_next_open;
        skips_next_open.set(skips);
    }

    fn is_current(self, number: u64) -> bool {
        let last = *self.passes.peek();
        last == number
    }

    fn send(self, request: PanelRequest) {
        let script = *self.script.peek();
        if let Some(script) = script {
            let _ = script.send(request);
        }
    }

    /// Drops the frame wait under way.
    fn cancel_frame(self) {
        let mut frame = self.frame;
        let started = *frame.peek();
        frame.set(None);
        if let Some(task) = started {
            task.cancel();
        }
    }
}

/// The panel's parts that the script's events reach.
#[derive(Clone, Copy)]
struct PanelParts {
    memory: PanelMemory,
    collapsible: CollapsibleContext,
}

impl PanelParts {
    fn handle(self, event: PanelEvent) {
        match event {
            PanelEvent::Reading {
                number,
                animation_name,
                animation_duration,
                transition_duration,
                height,
                width,
            } => {
                let style = PanelMotionStyle {
                    animation_name: &animation_name,
                    animation_duration: &animation_duration,
                    transition_duration: &transition_duration,
                };
                let size = PanelSize { height, width };
                self.read(number, style, size);
            }
            PanelEvent::Measured {
                number,
                height,
                width,
            } => {
                let is_current = self.memory.is_current(number);
                if is_current {
                    let size = PanelSize { height, width };
                    self.memory.set_measured(Some(size), true);
                }
            }
            PanelEvent::Match => {
                self.memory.set_skips_next_open(true);
                self.collapsible.change_open(true);
            }
            PanelEvent::Reverted => self.memory.set_skips_next_open(false),
        }
    }

    /// Runs the pass the reading answers, if it is still the last one.
    fn read(self, number: u64, style: PanelMotionStyle<'_>, size: PanelSize) {
        let memory = self.memory;
        let is_current = memory.is_current(number);
        if !is_current {
            return;
        }
        let mut pending = memory.pending;
        let waiting = *pending.peek();
        pending.set(None);
        let Some(waiting) = waiting else {
            return;
        };
        let motion = panel_motion_of(style, waiting.prevents_open_animation);
        let mut kept_motion = memory.motion;
        kept_motion.set(motion);
        let input = PanelPassInput {
            is_open: waiting.is_open,
            is_mounted: waiting.is_mounted,
            status: waiting.status,
            motion,
            prevents_mount_animation: *memory.prevents_mount_animation.peek(),
            skips_next_open: *memory.skips_next_open.peek(),
        };
        let pass = panel_pass(input);
        if pass.is_opening() {
            memory.set_skips_next_open(false);
        }
        self.apply(pass, number, motion, size);
    }

    /// Measures, holds back motion or takes the panel out, as the pass says.
    fn apply(self, pass: PanelPass, number: u64, motion: PanelMotion, size: PanelSize) {
        let memory = self.memory;
        let transition = self.collapsible.transition;
        match pass {
            PanelPass::Stays => {}
            PanelPass::KeepsMeasure => {
                let mut last_measured = memory.last_measured;
                last_measured.set(Some(size));
            }
            PanelPass::OpensAtOnce => {
                memory.set_measured(Some(size), true);
                memory.set_forces_idle(true);
            }
            PanelPass::OpensWithTransition { skips_motion } => {
                let request = PanelRequest::OpenWithTransition {
                    number,
                    skips: skips_motion,
                };
                memory.send(request);
                if skips_motion {
                    memory.set_forces_idle(true);
                }
            }
            PanelPass::OpensWithAnimation { skips_motion } => {
                memory.set_measured(Some(size), true);
                let request = PanelRequest::OpenWithAnimation {
                    skips: skips_motion,
                };
                memory.send(request);
                if skips_motion {
                    memory.set_forces_idle(true);
                }
            }
            PanelPass::ClosesAtOnce => {
                memory.clear_measured();
                transition.set_mounted(false);
            }
            PanelPass::MeasuresForClose => memory.set_measured(Some(size), true),
            PanelPass::LeavesAtOnce => transition.set_mounted(false),
            PanelPass::MeasuresEnding => {
                let has_room = size.has_room();
                if !has_room {
                    transition.set_mounted(false);
                    return;
                }
                memory.set_measured(Some(size), true);
                let is_animated = motion == PanelMotion::Animation;
                if is_animated {
                    memory.send(PanelRequest::RestartAnimation);
                }
            }
        }
    }

    /// Starts the script that finds the panel by `mark`, once.
    fn open_script(self, mark: &str) {
        let memory = self.memory;
        let is_open = memory.script.peek().is_some();
        if is_open {
            return;
        }
        let source = SCRIPT.replace(MARK_SLOT, mark);
        let opened = document::eval(&source);
        let mut script = memory.script;
        script.set(Some(opened));
        spawn(listen(opened, self));
    }
}

/// Hands the script's events to the panel for as long as it lives.
async fn listen(script: Eval, parts: PanelParts) {
    let mut script = script;
    loop {
        let received = script.recv::<PanelEvent>().await;
        match received {
            Ok(event) => parts.handle(event),
            Err(EvalError::Finished | EvalError::Unsupported) => return,
            Err(_) => continue,
        }
    }
}

/// Tells the script to stop.
fn close_script(script: CopyValue<Option<Eval>>) {
    let opened = script.try_peek();
    let Ok(opened) = opened else {
        return;
    };
    let Some(opened) = *opened else {
        return;
    };
    let _ = opened.send(PanelRequest::Close);
}

/// Base UI's `Collapsible.Panel`: a `<div>` with the collapsible's content,
/// in the page while open and while it closes, or always with
/// `keep_mounted` or `hidden_until_found`. Other attributes reach the
/// `<div>` through `attributes`.
#[component]
pub fn CollapsiblePanel(
    /// Whether the closed panel stays in the page as
    /// `hidden="until-found"`, so find-in-page reaches its text and opens
    /// it.
    #[props(default)]
    hidden_until_found: bool,
    /// Whether the closed panel stays in the page, hidden.
    #[props(default)]
    keep_mounted: bool,
    /// The panel's `id`, in place of the generated one.
    #[props(into)]
    id: Option<String>,
    /// The classes of the element.
    #[props(into)]
    class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    rsx! {
        PanelElement {
            variables: PANEL_VARIABLES,
            hidden_until_found,
            keep_mounted,
            id,
            class,
            attributes,
            {children}
        }
    }
}

/// The panel of the root around it, which writes its size into
/// `variables`: a collapsible's panel, or an accordion's.
#[component]
pub(crate) fn PanelElement(
    variables: SizeVariables,
    hidden_until_found: bool,
    keep_mounted: bool,
    id: Option<String>,
    class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let collapsible = use_context::<CollapsibleContext>();
    let transition = collapsible.transition;
    let is_open = *collapsible.open.read();
    let is_disabled = *collapsible.disabled.read();
    let is_mounted = transition.is_mounted();
    let root_status = transition.status();
    let memory = use_hook(|| PanelMemory::new(is_open));
    let parts = PanelParts {
        memory,
        collapsible,
    };
    let forces_idle = *memory.forces_idle.read();
    let status = panel_status(forces_idle, root_status);
    let is_hidden = is_panel_hidden(is_open, is_mounted);
    let prevents_mount_animation = *memory.prevents_mount_animation.peek();
    let prevents_open_animation = is_open && prevents_mount_animation;
    let own_id = registered_id(id);
    let renders = renders_panel(keep_mounted, hidden_until_found, is_mounted, is_open);
    let mounts = *memory.mounts.read();
    let mark = transition.mark();
    let is_idle = status == Some(TransitionStatus::Idle);
    let is_ending = status == Some(TransitionStatus::Ending);
    let is_starting = status == Some(TransitionStatus::Starting);

    use_panel_id(collapsible, own_id.clone());
    // Effects run once the page has the render, and never on the server.
    let stop_forcing_idle = use_reactive(
        (&forces_idle, &root_status),
        move |(forces_idle, root_status)| {
            let stops = stops_forcing_idle(forces_idle, root_status);
            if stops {
                memory.set_forces_idle(false);
            }
        },
    );
    use_effect(stop_forcing_idle);
    let pass_inputs = (
        &is_open,
        &is_mounted,
        &root_status,
        &prevents_open_animation,
        &mounts,
        &mark,
        &renders,
    );
    let layout_pass = use_reactive(
        pass_inputs,
        move |(is_open, is_mounted, status, prevents_open_animation, _mounts, mark, renders)| {
            if !is_open {
                let mut prevents = memory.prevents_mount_animation;
                prevents.set(false);
            }
            let Some(mark) = mark else {
                return;
            };
            if !renders {
                return;
            }
            parts.open_script(&mark);
            let last = *memory.passes.peek();
            let number = last + 1;
            let mut passes = memory.passes;
            passes.set(number);
            let waiting = PendingPass {
                is_open,
                is_mounted,
                status,
                prevents_open_animation,
            };
            let mut pending = memory.pending;
            pending.set(Some(waiting));
            let closing = !is_open;
            memory.send(PanelRequest::Read { number, closing });
        },
    );
    use_effect(layout_pass);
    let keep_until_found = use_reactive(
        (&is_hidden, &mark, &renders),
        move |(is_hidden, mark, renders)| {
            let is_shown_hidden = is_hidden && renders;
            let applies = hidden_until_found && is_shown_hidden;
            if !applies {
                return;
            }
            let Some(mark) = mark else {
                return;
            };
            parts.open_script(&mark);
            memory.send(PanelRequest::HiddenUntilFound);
        },
    );
    use_effect(keep_until_found);
    let completes_open = is_open && is_mounted && is_idle;
    use_open_change_complete(transition, true, completes_open, move || {
        let open = *collapsible.open.peek();
        if open {
            memory.clear_measured();
        }
    });
    let watch_close = use_reactive(
        (&is_open, &is_mounted, &is_ending, &renders),
        move |(is_open, is_mounted, is_ending, renders)| {
            memory.cancel_frame();
            let has_passed = *memory.frame_passed.peek();
            if has_passed {
                let mut frame_passed = memory.frame_passed;
                frame_passed.set(false);
            }
            let is_closing = !is_open && is_mounted;
            let waits = is_closing && is_ending;
            if !waits {
                return;
            }
            if !renders {
                transition.set_mounted(false);
                memory.clear_measured();
                return;
            }
            let task = spawn(async move {
                let waiting = document::eval(WAIT_FOR_FRAME);
                let _ = waiting.join::<bool>().await;
                let mut frame = memory.frame;
                frame.set(None);
                let mut frame_passed = memory.frame_passed;
                frame_passed.set(true);
            });
            let mut frame = memory.frame;
            frame.set(Some(task));
        },
    );
    use_effect(watch_close);
    let frame_passed = *memory.frame_passed.read();
    use_open_change_complete(transition, false, frame_passed, move || {
        let open = *collapsible.open.peek();
        if open {
            return;
        }
        transition.set_mounted(false);
        memory.clear_measured();
    });
    use_drop(move || {
        memory.cancel_frame();
        close_script(memory.script);
    });

    let motion = *memory.motion.peek();
    let keeps_starting_style = keeps_hidden_starting_style(hidden_until_found, is_hidden, motion);
    let has_starting_style = is_starting || keeps_starting_style;
    let measured = *memory.measured.read();
    let last_measured = *memory.last_measured.peek();
    let drawn = drawn_size(is_open, is_mounted, motion, measured, last_measured);
    let height = drawn.map(|size| size.height);
    let width = drawn.map(|size| size.width);
    let held_back_animation = prevents_open_animation.then_some(NO_ANIMATION);
    let generated_id = collapsible.generated_id.peek().clone();
    let panel_id = own_id.unwrap_or(generated_id);
    let height_value = size_variable(height);
    let width_value = size_variable(width);
    let mut spread = vec![
        Attribute::new(variables.height, height_value, Some(STYLE_NAMESPACE), false),
        Attribute::new(variables.width, width_value, Some(STYLE_NAMESPACE), false),
    ];
    spread.extend(attributes);
    // Last, so the attributes before it keep their places when it comes
    // and goes between renders.
    if let Some(name) = held_back_animation {
        let held_back = Attribute::new(ANIMATION_NAME, name, Some(STYLE_NAMESPACE), false);
        spread.push(held_back);
    }

    rsx! {
        if renders {
            div {
                id: panel_id,
                hidden: is_hidden,
                "data-open": presence(is_open),
                "data-closed": presence(!is_open),
                "data-disabled": presence(is_disabled),
                "data-starting-style": presence(has_starting_style),
                "data-ending-style": presence(is_ending),
                "data-ndekoui-transition": mark,
                onmounted: move |_| {
                    transition.on_mounted();
                    let mut mounts = memory.mounts;
                    let current = *mounts.peek();
                    let next = current + 1;
                    mounts.set(next);
                },
                class,
                ..spread,
                {children}
            }
        }
    }
}

/// Registers the panel's `id` with the root while the panel part lives,
/// again each time the `id` changes, as Base UI's panel does in a layout
/// effect.
fn use_panel_id(collapsible: CollapsibleContext, own_id: Option<String>) {
    let registered = use_hook(|| CopyValue::new(None::<Option<String>>));
    // Effects run once the page has the render, and never on the server.
    let register = use_reactive((&own_id,), move |(own_id,)| {
        let mut panel_ids = collapsible.panel_ids;
        let mut ids = panel_ids.peek().clone();
        let earlier = registered.peek().clone();
        if let Some(earlier) = earlier {
            ids = ids.left(earlier.as_deref());
        }
        ids = ids.entered(own_id.as_deref());
        let has_changed = *panel_ids.peek() != ids;
        if has_changed {
            panel_ids.set(ids);
        }
        let mut kept = registered;
        kept.set(Some(own_id));
    });
    use_effect(register);
    use_drop(move || {
        let Ok(earlier) = registered.try_peek() else {
            return;
        };
        let Some(earlier) = earlier.clone() else {
            return;
        };
        let mut panel_ids = collapsible.panel_ids;
        let Ok(current) = panel_ids.try_peek() else {
            return;
        };
        let next = current.left(earlier.as_deref());
        drop(current);
        panel_ids.set(next);
    });
}

/// Writes `value` into `signal` when it differs, so a render that keeps the
/// value wakes nothing.
fn keep_current<T: PartialEq + 'static>(signal: Signal<T>, value: T) {
    let has_changed = *signal.peek() != value;
    if has_changed {
        let mut signal = signal;
        signal.set(value);
    }
}
