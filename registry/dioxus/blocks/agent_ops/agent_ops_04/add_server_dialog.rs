use dioxus::prelude::*;
use ndekoui_dioxus::icons::{CheckIcon, XIcon};
use ndekoui_dioxus::{cn, use_id};

use crate::components::lib::demonstration::pressed_solid_of;
use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::inline_sheet::{InlineSheet, InlineSheetCloser, InlineSheetSide};
use crate::components::ui::input::Input;
use crate::components::ui::label::Label;
use crate::components::ui::morph_button::{MorphButton, MorphLabels, MorphState};
use crate::components::ui::segments::{Segment, Segments};
use crate::components::ui::spinner::Spinner;

use super::data::{DEMO_NAME, FOUND_TOOLS, Transport, transport_of};
use super::session::{DialogState, McpAction, TestStatus};

const FOUND_TOOL: &str =
    "bg-card/70 dark:bg-foreground/[0.06] rounded-sm px-1.5 py-0.5 font-mono text-[11px]";

const BUTTONS: &str = "flex flex-col-reverse gap-2 @sm:flex-row @sm:items-center @sm:justify-end";

fn transport_segments() -> Vec<Segment> {
    let remote = Transport::Remote;
    let local = Transport::Local;
    vec![
        Segment::new(remote.value(), remote.word()),
        Segment::new(local.value(), local.word()),
    ]
}

fn address_label_of(transport: Transport) -> &'static str {
    match transport {
        Transport::Remote => "Server URL",
        Transport::Local => "Command",
    }
}

fn address_hint_of(transport: Transport) -> &'static str {
    match transport {
        Transport::Remote => "https://mcp.example.dev/mcp",
        Transport::Local => "node ./mcp/server.js",
    }
}

fn test_state_of(test: TestStatus) -> MorphState {
    match test {
        TestStatus::Idle => MorphState::Idle,
        TestStatus::Testing => MorphState::Busy,
        TestStatus::Connected => MorphState::Done,
        TestStatus::Failed => MorphState::Idle,
    }
}

fn test_labels() -> MorphLabels {
    MorphLabels::new("Test connection", "Testing", "Connected")
}

/// The look of a quiet control the demonstration presses.
fn pressed_quiet_of(is_pressed: bool) -> &'static str {
    if is_pressed {
        return "scale-[0.94] bg-foreground/[0.07]";
    }
    ""
}

fn tools_found_of(count: usize) -> String {
    if count == 1 {
        return String::from("1 tool found");
    }
    format!("{count} tools found")
}

fn found_line() -> String {
    let count = FOUND_TOOLS.len();
    let found = tools_found_of(count);
    format!("Connected, {found}")
}

#[component]
fn TestResult(test: TestStatus, #[props(!optional)] failure: Option<&'static str>) -> Element {
    match test {
        TestStatus::Testing => rsx! {
            p { class: "text-muted-foreground flex items-center gap-2 text-[13px]",
                Spinner { label: "Testing the connection" }
                "Testing the connection"
            }
        },
        TestStatus::Failed => {
            let reason = failure.unwrap_or_default();
            rsx! {
                div { class: "bg-destructive/10 flex items-start gap-2.5 rounded-lg p-3",
                    XIcon { class: "text-destructive-ink mt-0.5 size-4 shrink-0" }
                    div { class: "flex min-w-0 flex-col gap-0.5",
                        p { class: "text-destructive-ink text-[13px] font-medium",
                            "Failed"
                        }
                        p { class: "text-[13px] leading-relaxed", "{reason}" }
                    }
                }
            }
        }
        TestStatus::Connected => {
            let line = found_line();
            rsx! {
                div { class: "bg-success/10 flex items-start gap-2.5 rounded-lg p-3",
                    CheckIcon { class: "text-success-foreground mt-0.5 size-4 shrink-0" }
                    div { class: "flex min-w-0 flex-col gap-2",
                        p { class: "text-success-foreground text-[13px] font-medium",
                            "{line}"
                        }
                        ul { class: "flex flex-wrap gap-1",
                            for tool in FOUND_TOOLS.iter() {
                                li { key: "{tool.name}", class: FOUND_TOOL, "{tool.name}" }
                            }
                        }
                    }
                }
            }
        }
        TestStatus::Idle => rsx! {},
    }
}

/// Drawn inside the block, so the demonstration never opens a layer over
/// the rest of the page.
#[component]
pub fn AddServerDialog(
    dialog: DialogState,
    #[props(!optional)] pressed: Option<&'static str>,
    on_action: EventHandler<McpAction>,
    on_test: EventHandler<()>,
    on_add: EventHandler<()>,
    on_close: EventHandler<()>,
) -> Element {
    let title_id = use_id();
    let labelled_by = title_id.clone();
    let name_id = use_id();
    let name_for = name_id.clone();
    let address_id = use_id();
    let address_for = address_id.clone();
    let is_testing = dialog.test == TestStatus::Testing;
    let can_add = dialog.test == TestStatus::Connected;
    let is_invalid = dialog.test == TestStatus::Failed;
    let address_label = address_label_of(dialog.transport);
    let address_hint = address_hint_of(dialog.transport);
    let transport_value = dialog.transport.value();
    let is_test_pressed = pressed == Some("test");
    let test_class = cn(&["@sm:me-auto", pressed_quiet_of(is_test_pressed)]);
    let is_confirm_pressed = pressed == Some("confirm");
    let add_class = pressed_solid_of(is_confirm_pressed);
    let pick_transport = move |value: String| {
        let picked = transport_of(&value);
        on_action.call(McpAction::Transport(picked));
    };
    let submit = move |event: FormEvent| {
        event.prevent_default();
        if can_add {
            on_add.call(());
        }
    };

    rsx! {
        InlineSheet {
            labelled_by,
            close_label: "Close the dialog",
            side: InlineSheetSide::Center,
            closer: InlineSheetCloser::None,
            is_open: dialog.is_open,
            panel_class: "text-card-foreground p-6",
            on_close,
            form { novalidate: true, onsubmit: submit,
                AnimatedSize { content_class: "flex flex-col gap-4",
                    div { class: "flex flex-col gap-1.5 pe-8",
                        h2 {
                            id: title_id,
                            class: "text-lg leading-tight font-semibold",
                            "Add a server"
                        }
                        p { class: "text-muted-foreground text-[13px]",
                            "Test the connection first. The agent only gets the tools the server lists."
                        }
                    }

                    div { class: "flex flex-col gap-1.5",
                        Label { r#for: name_for, "Name" }
                        Input {
                            id: name_id,
                            "data-dialog-first": "true",
                            autocomplete: "off",
                            placeholder: DEMO_NAME,
                            value: dialog.name.clone(),
                            disabled: is_testing,
                            on_value_change: move |text: String| on_action.call(McpAction::Named(text)),
                        }
                    }

                    div { class: "flex flex-col gap-1.5",
                        span { class: "text-[13px] leading-none font-medium", "Transport" }
                        Segments {
                            value: transport_value,
                            segments: transport_segments(),
                            on_value_change: pick_transport,
                            label: "Transport",
                            class: "w-44",
                        }
                    }

                    div { class: "flex flex-col gap-1.5",
                        Label { r#for: address_for,
                            Swap { swap_key: address_label, "{address_label}" }
                        }
                        Input {
                            id: address_id,
                            autocomplete: "off",
                            autocapitalize: "off",
                            "spellcheck": "false",
                            placeholder: address_hint,
                            aria_invalid: "{is_invalid}",
                            value: dialog.address.clone(),
                            disabled: is_testing,
                            on_value_change: move |text: String| on_action.call(McpAction::Addressed(text)),
                            class: "font-mono",
                        }
                    }

                    div { "aria-live": "polite", class: "empty:hidden",
                        TestResult { test: dialog.test, failure: dialog.failure }
                    }

                    div { class: BUTTONS,
                        MorphButton {
                            r#type: "button",
                            variant: ButtonVariant::Outline,
                            state: test_state_of(dialog.test),
                            labels: test_labels(),
                            onclick: move |_| on_test.call(()),
                            class: test_class,
                        }
                        Button {
                            r#type: "button",
                            variant: ButtonVariant::Ghost,
                            onclick: move |_| on_close.call(()),
                            "Cancel"
                        }
                        Button {
                            r#type: "submit",
                            disabled: !can_add,
                            class: add_class,
                            "Add server"
                        }
                    }
                }
            }
            Button {
                r#type: "button",
                variant: ButtonVariant::Ghost,
                size: ButtonSize::IconSm,
                aria_label: "Close",
                onclick: move |_| on_close.call(()),
                class: "text-muted-foreground absolute top-3 right-3",
                XIcon {}
            }
        }
    }
}
