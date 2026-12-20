use leptos::html::Div;
use leptos::prelude::*;
use ndekoui_leptos::dismiss::{DismissOptions, use_dismiss};
use ndekoui_leptos::icons::{FolderIcon, MessageCircleIcon, UserIcon, WalletIcon};
use ndekoui_leptos::motion::{
    MeasuredSize, PresenceMotion, SizeAxis, Target, Transition, size_style, use_measured_size,
    use_presence,
};
use ndekoui_leptos::{cn, use_prefers_reduced_motion};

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

/// A toolbar whose tools open a panel above it. The panel follows the
/// height of the chosen tool's content, and closes on a second click or on
/// a press outside.
#[component]
pub fn ToolbarExpandable() -> impl IntoView {
    let active = RwSignal::new(None::<Tool>);
    let is_open = Signal::derive(move || active.get().is_some());
    let container = NodeRef::<Div>::new();
    let should_reduce_motion = use_prefers_reduced_motion();
    let content = use_measured_size();
    let menu = use_measured_size();
    // The panel keeps the menu's first width.
    let panel_width = Memo::new(move |first: Option<&f64>| {
        let known = first.copied().unwrap_or_default();
        if known > 0.0 {
            return known;
        }
        let size = menu.size();
        size.map(|size| size.width).unwrap_or_default()
    });
    let popup = Signal::derive_local(move || {
        let element = container.get()?;
        Some(element.into())
    });
    use_dismiss(DismissOptions {
        open: is_open,
        popup,
        escape_key: Signal::stored(false),
        on_dismiss: Some(Callback::new(move |_| active.set(None))),
        ..DismissOptions::new()
    });
    let stay = Signal::derive(move || panel_stay_of(should_reduce_motion.get()));
    let presence = use_presence(is_open, stay);
    let panel_style = move || {
        let height = panel_height_of(is_open.get(), content.size());
        let transition = height_transition_of(should_reduce_motion.get());
        panel_style_of(height, panel_width.get(), &transition)
    };
    let choose = move |tool: Tool| {
        let is_active = active.get_untracked() == Some(tool);
        let next = (!is_active).then_some(tool);
        active.set(next);
    };
    let tool_buttons = TOOLS.map(|tool| {
        let class = move || {
            let is_active = active.get() == Some(tool);
            cn(&[TOOL_BUTTON, tool_state_of(is_active)])
        };
        view! {
            <button
                aria-label=tool.label()
                class=class
                type="button"
                on:click=move |_| choose(tool)
            >
                {tool_icon(tool)}
            </button>
        }
    });
    let panels = move || {
        TOOLS.map(|tool| {
            let is_selected = move || active.get() == Some(tool);
            let style = move || {
                // The first look is drawn before the content is measured.
                let has_entered = content.size().is_some();
                let is_shown = is_selected() && has_entered;
                let opacity = panel_opacity_of(is_shown);
                let timing = TRANSITION.css_timing();
                let transition = timing.transition("opacity");
                format!("opacity:{opacity};transition:{transition}")
            };
            let class = move || {
                let display = panel_display_of(is_selected());
                cn(&["px-2 pt-2 text-[13px]", display])
            };
            view! {
                <div style=style>
                    <div class=class>{tool_panel(tool)}</div>
                </div>
            }
        })
    };

    view! {
        <div class="absolute bottom-8" node_ref=container>
            <div class="bg-card hairline-ring ring-border h-full w-full rounded-xl shadow-[0_1px_2px_rgb(0_0_0/0.04)]">
                <div class="overflow-hidden">
                    <Show when=move || presence.is_mounted()>
                        <div style=panel_style>
                            <div node_ref=content.node() class="p-2">
                                {panels()}
                            </div>
                        </div>
                    </Show>
                </div>
                <div class="flex space-x-2 p-2" node_ref=menu.node()>
                    {tool_buttons}
                </div>
            </div>
        </div>
    }
}

fn tool_icon(tool: Tool) -> AnyView {
    match tool {
        Tool::User => view! { <UserIcon class="size-5" /> }.into_any(),
        Tool::Messages => view! { <MessageCircleIcon class="size-5" /> }.into_any(),
        Tool::Documents => view! { <FolderIcon class="size-5" /> }.into_any(),
        Tool::Wallet => view! { <WalletIcon class="size-5" /> }.into_any(),
    }
}

fn tool_panel(tool: Tool) -> AnyView {
    match tool {
        Tool::User => view! { <UserPanel /> }.into_any(),
        Tool::Messages => view! { <MessagesPanel /> }.into_any(),
        Tool::Documents => view! { <DocumentsPanel /> }.into_any(),
        Tool::Wallet => view! { <WalletPanel /> }.into_any(),
    }
}

/// The account and its edit button.
#[component]
fn UserPanel() -> impl IntoView {
    view! {
        <div class="flex flex-col space-y-4">
            <div class="text-foreground flex flex-col space-y-1">
                <div class="bg-primary/15 text-primary-ink flex h-8 w-8 items-center justify-center rounded-full text-xs font-medium">
                    "NC"
                </div>
                <span>"ndekocode"</span>
            </div>
            <button class=PANEL_BUTTON type="button">
                "Edit profile"
            </button>
        </div>
    }
}

/// How many messages wait.
#[component]
fn MessagesPanel() -> impl IntoView {
    view! {
        <div class="flex flex-col space-y-4">
            <div class="text-foreground">"You have 3 new messages."</div>
            <button class=PANEL_BUTTON type="button">
                "View more"
            </button>
        </div>
    }
}

/// The latest documents.
#[component]
fn DocumentsPanel() -> impl IntoView {
    view! {
        <div class="flex flex-col space-y-4">
            <div class="text-foreground flex flex-col">
                <div class="space-y-1">
                    <div>"Project_Proposal.pdf"</div>
                    <div>"Meeting_Notes.docx"</div>
                    <div>"Financial_Report.xls"</div>
                </div>
            </div>
            <button class=PANEL_BUTTON type="button">
                "Manage documents"
            </button>
        </div>
    }
}

/// The balance.
#[component]
fn WalletPanel() -> impl IntoView {
    view! {
        <div class="flex flex-col space-y-4">
            <div class="text-foreground flex flex-col">
                <span class="text-muted-foreground">"Current balance"</span>
                <span class="tabular-nums">"$1,250.32"</span>
            </div>
            <button class=PANEL_BUTTON type="button">
                "View transactions"
            </button>
        </div>
    }
}
