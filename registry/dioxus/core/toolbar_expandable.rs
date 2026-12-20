use dioxus::prelude::*;
use ndekoui_dioxus::dismiss::{DismissOptions, use_dismiss};
use ndekoui_dioxus::icons::{FolderIcon, MessageCircleIcon, UserIcon, WalletIcon};
use ndekoui_dioxus::motion::{
    MeasuredSize, PresenceMotion, SizeAxis, Target, Transition, size_style, use_measured_size,
    use_presence,
};
use ndekoui_dioxus::{cn, use_id, use_prefers_reduced_motion};

const TRANSITION: Transition = Transition::spring(0.25, 0.1);

/// Keeps the panel in the page while it closes.
const PANEL_STAY: PresenceMotion = PresenceMotion {
    initial: Target::NONE,
    animate: Target::NONE,
    exit: Target::NONE,
    transition: Transition::Instant,
    delay: 0.0,
    exit_transition: TRANSITION,
    exit_delay: 0.0,
};

const PANEL_BUTTON: &str = "bg-card text-foreground hairline-ring ring-foreground/12 hover:bg-foreground/[0.03] focus-visible:ring-ring relative h-8 w-full scale-100 appearance-none items-center justify-center rounded-full px-3.5 text-[13px] font-medium shadow-[0_1px_2px_rgb(0_0_0/0.05)] transition-[color,background-color,scale] duration-150 ease-(--ease-out-strong) select-none focus-visible:ring-2 active:scale-[0.97] dark:bg-foreground/[0.04] dark:ring-foreground/15";

const TOOL_BUTTON: &str = "text-muted-foreground hover:bg-foreground/5 hover:text-foreground focus-visible:ring-ring relative flex h-9 w-9 shrink-0 scale-100 appearance-none items-center justify-center rounded-lg transition-[color,background-color,scale] duration-150 ease-(--ease-out-strong) select-none focus-visible:ring-2 focus-visible:outline-hidden active:scale-[0.97]";

const ACTIVE_TOOL: &str = "bg-foreground/[0.06] text-foreground";

/// The toolbar's tools, in their order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Tool {
    User,
    Messages,
    Documents,
    Wallet,
}

const TOOLS: [Tool; 4] = [Tool::User, Tool::Messages, Tool::Documents, Tool::Wallet];

impl Tool {
    fn label(self) -> &'static str {
        match self {
            Self::User => "User",
            Self::Messages => "Messages",
            Self::Documents => "Documents",
            Self::Wallet => "Wallet",
        }
    }
}

fn tool_state_of(is_active: bool) -> &'static str {
    if is_active {
        return ACTIVE_TOOL;
    }
    ""
}

fn panel_display_of(is_selected: bool) -> &'static str {
    if is_selected {
        return "block";
    }
    "hidden"
}

fn panel_opacity_of(is_shown: bool) -> &'static str {
    if is_shown {
        return "1";
    }
    "0"
}

fn panel_stay_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return PresenceMotion {
            exit_transition: Transition::Instant,
            ..PANEL_STAY
        };
    }
    PANEL_STAY
}

fn height_transition_of(should_reduce_motion: bool) -> Transition {
    if should_reduce_motion {
        return Transition::Instant;
    }
    TRANSITION
}

/// The height of the open panel's content, or nothing.
fn panel_height_of(is_open: bool, content: Option<MeasuredSize>) -> f64 {
    if !is_open {
        return 0.0;
    }
    content.map(|size| size.height).unwrap_or_default()
}

/// The panel's height, which follows its content, and its fixed width.
fn panel_style_of(height: f64, width: f64, transition: &Transition) -> String {
    let size = MeasuredSize { width, height };
    let moving = size_style(SizeAxis::Height, Some(size), transition);
    format!("{moving};width:{width}px")
}

/// The opacity of a tool's content, which fades as the choice changes.
fn panel_fade_of(is_shown: bool) -> String {
    let opacity = panel_opacity_of(is_shown);
    let timing = TRANSITION.css_timing();
    let transition = timing.transition("opacity");
    format!("opacity:{opacity};transition:{transition}")
}

/// A toolbar whose tools open a panel above it. The panel follows the
/// height of the chosen tool's content, and closes on a second click or on
/// a press outside.
#[component]
pub fn ToolbarExpandable() -> Element {
    let mut active = use_signal(|| None::<Tool>);
    let mut is_mounted = use_signal(|| false);
    let mut content = use_signal(|| None::<MeasuredSize>);
    let menu = use_measured_size();
    let measured = use_measured_size();
    let container_id = use_id();
    let should_reduce_motion = use_prefers_reduced_motion();
    // The panel keeps the menu's first width.
    let mut panel_width = use_signal(|| 0.0);
    use_effect(move || {
        let is_known = *panel_width.peek() > 0.0;
        let size = menu.size();
        let width = size.map(|size| size.width).unwrap_or_default();
        if !is_known {
            panel_width.set(width);
        }
    });
    // A closed panel forgets its content's size, so the next one opens from
    // nothing.
    use_effect(move || content.set(measured.size()));
    let is_open = active().is_some();
    // The script that listens for presses finds the toolbar by its id, which
    // comes once the page has it.
    let popup_id = is_mounted().then_some(container_id);
    use_dismiss(DismissOptions {
        open: is_open,
        popup_id: popup_id.clone(),
        escape_key: false,
        on_dismiss: Some(use_callback(move |_| active.set(None))),
        ..DismissOptions::new()
    });
    let reduces_motion = should_reduce_motion();
    let presence = use_presence(is_open, panel_stay_of(reduces_motion));
    let height = panel_height_of(is_open, content());
    let transition = height_transition_of(reduces_motion);
    let panel_style = panel_style_of(height, panel_width(), &transition);
    let has_entered = content().is_some();
    let mut choose = move |tool: Tool| {
        let is_active = *active.peek() == Some(tool);
        let next = (!is_active).then_some(tool);
        active.set(next);
    };

    rsx! {
        div {
            id: popup_id,
            class: "absolute bottom-8",
            onmounted: move |_| is_mounted.set(true),
            div { class: "bg-card hairline-ring ring-border h-full w-full rounded-xl shadow-[0_1px_2px_rgb(0_0_0/0.04)]",
                div { class: "overflow-hidden",
                    if presence.is_mounted() {
                        div { style: panel_style,
                            div {
                                class: "p-2",
                                onresize: move |event| measured.measure(event),
                                for tool in TOOLS {
                                    ToolRow {
                                        key: "{tool.label()}",
                                        tool,
                                        is_active: active() == Some(tool),
                                        has_entered,
                                    }
                                }
                            }
                        }
                    }
                }
                div {
                    class: "flex space-x-2 p-2",
                    onresize: move |event| menu.measure(event),
                    for tool in TOOLS {
                        ToolToggle {
                            key: "{tool.label()}",
                            tool,
                            is_active: active() == Some(tool),
                            onclick: move |_| choose(tool),
                        }
                    }
                }
            }
        }
    }
}

/// The panel of a tool, drawn only while the tool is the chosen one.
#[component]
fn ToolRow(tool: Tool, is_active: bool, has_entered: bool) -> Element {
    let is_shown = is_active && has_entered;
    let display = panel_display_of(is_active);

    rsx! {
        div { style: panel_fade_of(is_shown),
            div { class: cn(&["px-2 pt-2 text-[13px]", display]), {tool_panel(tool)} }
        }
    }
}

/// The button that opens and closes the panel of a tool.
#[component]
fn ToolToggle(tool: Tool, is_active: bool, onclick: EventHandler<MouseEvent>) -> Element {
    let state = tool_state_of(is_active);

    rsx! {
        button {
            aria_label: tool.label(),
            class: cn(&[TOOL_BUTTON, state]),
            r#type: "button",
            onclick,
            {tool_icon(tool)}
        }
    }
}

fn tool_icon(tool: Tool) -> Element {
    match tool {
        Tool::User => rsx! {
            UserIcon { class: "size-5" }
        },
        Tool::Messages => rsx! {
            MessageCircleIcon { class: "size-5" }
        },
        Tool::Documents => rsx! {
            FolderIcon { class: "size-5" }
        },
        Tool::Wallet => rsx! {
            WalletIcon { class: "size-5" }
        },
    }
}

fn tool_panel(tool: Tool) -> Element {
    match tool {
        Tool::User => rsx! {
            UserPanel {}
        },
        Tool::Messages => rsx! {
            MessagesPanel {}
        },
        Tool::Documents => rsx! {
            DocumentsPanel {}
        },
        Tool::Wallet => rsx! {
            WalletPanel {}
        },
    }
}

/// The account and its edit button.
#[component]
fn UserPanel() -> Element {
    rsx! {
        div { class: "flex flex-col space-y-4",
            div { class: "text-foreground flex flex-col space-y-1",
                div { class: "bg-primary/15 text-primary-ink flex h-8 w-8 items-center justify-center rounded-full text-xs font-medium",
                    "NC"
                }
                span { "ndekocode" }
            }
            button { class: PANEL_BUTTON, r#type: "button", "Edit profile" }
        }
    }
}

/// How many messages wait.
#[component]
fn MessagesPanel() -> Element {
    rsx! {
        div { class: "flex flex-col space-y-4",
            div { class: "text-foreground", "You have 3 new messages." }
            button { class: PANEL_BUTTON, r#type: "button", "View more" }
        }
    }
}

/// The latest documents.
#[component]
fn DocumentsPanel() -> Element {
    rsx! {
        div { class: "flex flex-col space-y-4",
            div { class: "text-foreground flex flex-col",
                div { class: "space-y-1",
                    div { "Project_Proposal.pdf" }
                    div { "Meeting_Notes.docx" }
                    div { "Financial_Report.xls" }
                }
            }
            button { class: PANEL_BUTTON, r#type: "button", "Manage documents" }
        }
    }
}

/// The balance.
#[component]
fn WalletPanel() -> Element {
    rsx! {
        div { class: "flex flex-col space-y-4",
            div { class: "text-foreground flex flex-col",
                span { class: "text-muted-foreground", "Current balance" }
                span { class: "tabular-nums", "$1,250.32" }
            }
            button { class: PANEL_BUTTON, r#type: "button", "View transactions" }
        }
    }
}
