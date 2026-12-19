use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::{CheckIcon, XIcon};
use ndekoui_leptos::{cn, use_id};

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

fn found_tools_view() -> impl IntoView {
    let items = FOUND_TOOLS.iter();
    let items = items.map(|tool| view! { <li class=FOUND_TOOL>{tool.name}</li> });
    items.collect_view()
}

fn test_result_of(test: TestStatus, failure: Option<&'static str>) -> Option<AnyView> {
    match test {
        TestStatus::Testing => Some(
            view! {
                <p class="text-muted-foreground flex items-center gap-2 text-[13px]">
                    <Spinner label="Testing the connection" />
                    "Testing the connection"
                </p>
            }
            .into_any(),
        ),
        TestStatus::Failed => Some(
            view! {
                <div class="bg-destructive/10 flex items-start gap-2.5 rounded-lg p-3">
                    <XIcon class="text-destructive-ink mt-0.5 size-4 shrink-0" />
                    <div class="flex min-w-0 flex-col gap-0.5">
                        <p class="text-destructive-ink text-[13px] font-medium">"Failed"</p>
                        <p class="text-[13px] leading-relaxed">{failure.unwrap_or_default()}</p>
                    </div>
                </div>
            }
            .into_any(),
        ),
        TestStatus::Connected => Some(
            view! {
                <div class="bg-success/10 flex items-start gap-2.5 rounded-lg p-3">
                    <CheckIcon class="text-success-foreground mt-0.5 size-4 shrink-0" />
                    <div class="flex min-w-0 flex-col gap-2">
                        <p class="text-success-foreground text-[13px] font-medium">
                            {found_line()}
                        </p>
                        <ul class="flex flex-wrap gap-1">{found_tools_view()}</ul>
                    </div>
                </div>
            }
            .into_any(),
        ),
        TestStatus::Idle => None,
    }
}

/// Drawn inside the block, so the demonstration never opens a layer over
/// the rest of the page.
#[component]
pub fn AddServerDialog(
    #[prop(into)] dialog: Signal<DialogState>,
    #[prop(into)] pressed: Signal<Option<&'static str>>,
    on_action: Callback<McpAction>,
    on_test: Callback<()>,
    on_add: Callback<()>,
    on_close: Callback<()>,
) -> impl IntoView {
    let title_id = use_id();
    let labelled_by = title_id.clone();
    let name_id = use_id();
    let name_for = name_id.clone();
    let address_id = use_id();
    let address_for = address_id.clone();
    let is_open = Signal::derive(move || dialog.with(|dialog| dialog.is_open));
    let test = Memo::new(move |_| dialog.with(|dialog| dialog.test));
    let failure = Memo::new(move |_| dialog.with(|dialog| dialog.failure));
    let transport = Memo::new(move |_| dialog.with(|dialog| dialog.transport));
    let name = Signal::derive(move || dialog.with(|dialog| dialog.name.clone()));
    let address = Signal::derive(move || dialog.with(|dialog| dialog.address.clone()));
    let is_testing = Signal::derive(move || test.get() == TestStatus::Testing);
    let can_add = Signal::derive(move || test.get() == TestStatus::Connected);
    let cannot_add = Signal::derive(move || !can_add.get());
    let is_invalid = move || {
        let has_failed = test.get() == TestStatus::Failed;
        has_failed.to_string()
    };
    let address_label = Signal::derive(move || address_label_of(transport.get()).to_string());
    let address_hint = move || address_hint_of(transport.get());
    let transport_value = Signal::derive(move || transport.get().value().to_string());
    let test_state = Signal::derive(move || test_state_of(test.get()));
    let test_class = Signal::derive(move || {
        let is_test_pressed = pressed.get() == Some("test");
        cn(&["@sm:me-auto", pressed_quiet_of(is_test_pressed)])
    });
    let add_class = Signal::derive(move || {
        let is_confirm_pressed = pressed.get() == Some("confirm");
        pressed_solid_of(is_confirm_pressed).to_string()
    });
    let result = move || test_result_of(test.get(), failure.get());
    let type_name = Callback::new(move |text: String| on_action.run(McpAction::Named(text)));
    let type_address = Callback::new(move |text: String| {
        on_action.run(McpAction::Addressed(text));
    });
    let pick_transport = Callback::new(move |value: String| {
        let picked = transport_of(&value);
        on_action.run(McpAction::Transport(picked));
    });
    let submit = move |event: ev::SubmitEvent| {
        event.prevent_default();
        if can_add.get_untracked() {
            on_add.run(());
        }
    };

    view! {
        <InlineSheet
            labelled_by=labelled_by
            close_label="Close the dialog"
            side=InlineSheetSide::Center
            closer=InlineSheetCloser::None
            is_open=is_open
            panel_class="text-card-foreground p-6"
            on_close=on_close
        >
            <form novalidate=true on:submit=submit>
                <AnimatedSize content_class="flex flex-col gap-4">
                    <div class="flex flex-col gap-1.5 pe-8">
                        <h2 id=title_id class="text-lg leading-tight font-semibold">
                            "Add a server"
                        </h2>
                        <p class="text-muted-foreground text-[13px]">
                            "Test the connection first. The agent only gets the tools the server lists."
                        </p>
                    </div>

                    <div class="flex flex-col gap-1.5">
                        <Label attr:r#for=name_for>"Name"</Label>
                        <Input
                            id=name_id
                            attr:data-dialog-first="true"
                            attr:autocomplete="off"
                            attr:placeholder=DEMO_NAME
                            value=name
                            disabled=is_testing
                            on_value_change=type_name
                        />
                    </div>

                    <div class="flex flex-col gap-1.5">
                        <span class="text-[13px] leading-none font-medium">"Transport"</span>
                        <Segments
                            value=transport_value
                            segments=transport_segments()
                            on_value_change=pick_transport
                            label="Transport"
                            class="w-44"
                        />
                    </div>

                    <div class="flex flex-col gap-1.5">
                        <Label attr:r#for=address_for>
                            <Swap swap_key=address_label>{move || address_label.get()}</Swap>
                        </Label>
                        <Input
                            id=address_id
                            attr:autocomplete="off"
                            attr:autocapitalize="off"
                            attr:spellcheck="false"
                            attr:placeholder=address_hint
                            attr:aria-invalid=is_invalid
                            value=address
                            disabled=is_testing
                            on_value_change=type_address
                            class="font-mono"
                        />
                    </div>

                    <div aria-live="polite" class="empty:hidden">
                        {result}
                    </div>

                    <div class=BUTTONS>
                        <MorphButton
                            r#type="button"
                            variant=ButtonVariant::Outline
                            state=test_state
                            labels=test_labels()
                            on_click=move |_| on_test.run(())
                            class=test_class
                        />
                        <Button
                            r#type="button"
                            variant=ButtonVariant::Ghost
                            on_click=move |_| on_close.run(())
                        >
                            "Cancel"
                        </Button>
                        <Button r#type="submit" disabled=cannot_add class=add_class>
                            "Add server"
                        </Button>
                    </div>
                </AnimatedSize>
            </form>
            <Button
                r#type="button"
                variant=ButtonVariant::Ghost
                size=ButtonSize::IconSm
                attr:aria-label="Close"
                on_click=move |_| on_close.run(())
                class="text-muted-foreground absolute top-3 right-3"
            >
                <XIcon />
            </Button>
        </InlineSheet>
    }
}
