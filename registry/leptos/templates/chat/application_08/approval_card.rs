use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::CircleXIcon;
use ndekoui_leptos::motion::{PresenceRow, use_row_presence, use_swap};
use ndekoui_leptos::use_id;

use crate::components::lib::brand_logos::BrandSlug;
use crate::components::lib::demonstration::pressed_solid_of;
use crate::components::lib::motion_presets::fade_presence;
use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::brand_tile::{BrandTile, BrandTileSize};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::drawn_check::{DrawnCheck, DrawnCheckEntrance, DrawnCheckTone};
use crate::components::ui::kbd::Kbd;
use crate::components::ui::spinner::Spinner;
use crate::components::ui::wash::Wash;

use super::data::{
    DECLINED_LINE, FORWARDER_NAME, FORWARDER_ROLE, REQUEST_ACCESS, REQUEST_FILE, REQUEST_REASON,
};
use super::session::{Decision, RequestView};

const CARD: &str = "bg-card hairline-ring ring-border dark:bg-foreground/[0.04] overflow-hidden rounded-xl shadow-[0_1px_2px_rgb(0_0_0/0.04)] transition-opacity duration-300 outline-none starting:opacity-0";

const BODY: &str = "focus-visible:ring-ring/25 relative isolate flex flex-col gap-3 rounded-xl p-3 outline-none focus-visible:ring-[3px] focus-visible:ring-inset";

/// The request, with its two answers: Enter on the card allows it, and
/// Escape anywhere in it denies it.
#[component]
fn RequestBody(
    #[prop(into)] pressed: Signal<Option<&'static str>>,
    on_decide: Callback<Decision>,
) -> impl IntoView {
    let title_id = use_id();
    let keys_id = use_id();
    let decide_from_keys = move |event: ev::KeyboardEvent| {
        let key = event.key();
        if key == "Escape" {
            event.prevent_default();
            on_decide.run(Decision::Denied);
            return;
        }
        let is_on_card = event.target() == event.current_target();
        let is_enter = key == "Enter";
        let allows = is_enter && is_on_card;
        if allows {
            event.prevent_default();
            on_decide.run(Decision::Approved);
        }
    };
    let allow_class = Signal::derive(move || {
        let is_pressed = pressed.get() == Some("allow");
        pressed_solid_of(is_pressed).to_string()
    });
    let heading_id = title_id.clone();
    let hint_id = keys_id.clone();
    view! {
        <div
            role="group"
            tabindex="0"
            aria-labelledby=title_id
            aria-describedby=keys_id
            on:keydown=decide_from_keys
            class=BODY
        >
            <Wash color="var(--warning)" />
            <div class="flex items-center gap-2.5">
                <BrandTile brand=BrandSlug::GoogleDrive size=BrandTileSize::Lg title="Google Drive" />
                <div class="flex min-w-0 flex-1 flex-col leading-tight">
                    <h2 id=heading_id class="text-sm font-medium">
                        "Read a file shared with you"
                    </h2>
                    <span class="text-muted-foreground truncate text-xs">{REQUEST_FILE}</span>
                </div>
                <Badge variant=BadgeVariant::Warning class="hidden @md:inline-flex">
                    "Waiting on you"
                </Badge>
            </div>
            <dl class="bg-foreground/[0.04] flex flex-col gap-2 rounded-lg p-2.5 text-xs">
                <div class="flex items-center gap-2">
                    <dt class="text-muted-foreground w-14 shrink-0">"Owner"</dt>
                    <dd class="flex min-w-0 items-center gap-1.5">
                        <Avatar seed=FORWARDER_NAME class="size-5" />
                        <span class="min-w-0 truncate">
                            {FORWARDER_NAME}
                            <span class="text-muted-foreground">", " {FORWARDER_ROLE}</span>
                        </span>
                    </dd>
                </div>
                <div class="flex gap-2">
                    <dt class="text-muted-foreground w-14 shrink-0">"Access"</dt>
                    <dd class="min-w-0">{REQUEST_ACCESS}</dd>
                </div>
                <div class="flex gap-2">
                    <dt class="text-muted-foreground w-14 shrink-0">"Why"</dt>
                    <dd class="min-w-0">{REQUEST_REASON}</dd>
                </div>
            </dl>
            <div class="flex flex-wrap items-center gap-2">
                <Button
                    r#type="button"
                    size=ButtonSize::Sm
                    on_click=move |_| on_decide.run(Decision::Approved)
                    class=allow_class
                >
                    "Allow"
                    <Kbd class="ms-0.5">"Enter"</Kbd>
                </Button>
                <Button
                    r#type="button"
                    size=ButtonSize::Sm
                    variant=ButtonVariant::Outline
                    on_click=move |_| on_decide.run(Decision::Denied)
                >
                    "Deny"
                    <Kbd class="ms-0.5">"Esc"</Kbd>
                </Button>
                <span id=hint_id class="sr-only">
                    "Enter allows, Escape denies"
                </span>
            </div>
        </div>
    }
}

fn glyph_of(view: RequestView) -> AnyView {
    if view == RequestView::Reading {
        return view! { <Spinner attr:aria-hidden="true" /> }.into_any();
    }
    if view == RequestView::Read {
        return view! {
            <DrawnCheck tone=DrawnCheckTone::Success entrance=DrawnCheckEntrance::Draw />
        }
        .into_any();
    }
    view! { <CircleXIcon class="text-muted-foreground size-4 shrink-0" /> }.into_any()
}

fn result_line_of(view: RequestView) -> &'static str {
    if view == RequestView::Reading {
        return "Reading the rate sheet";
    }
    if view == RequestView::Read {
        return "Allowed. The rate sheet was read, with two quotes in it";
    }
    if view == RequestView::Denied {
        return DECLINED_LINE;
    }
    "Not answered. The run was stopped before the sheet was read"
}

/// What came of the request. The line mounts again with each view, so it
/// fades in each time.
#[component]
fn ResultLine(#[prop(into)] view: Signal<RequestView>) -> impl IntoView {
    let swap_key = Signal::derive(move || view.get().key().to_string());
    let line = move || {
        let current = view.get();
        view! {
            <p class="min-w-0 transition-opacity duration-300 starting:opacity-0">
                {result_line_of(current)}
            </p>
        }
    };
    view! {
        <div class="flex min-h-11 items-start gap-2.5 p-3 text-[13px] leading-5">
            <Swap swap_key=swap_key class="mt-px">
                {move || glyph_of(view.get())}
            </Swap>
            {line}
        </div>
    }
}

fn view_key_of(is_asking: &bool) -> &'static str {
    if *is_asking {
        return "request";
    }
    "result"
}

/// One face of the card, fading in or out as the other takes its place.
#[component]
fn FaceRow(presence: PresenceRow, children: Children) -> impl IntoView {
    let presence = use_row_presence(presence, fade_presence());
    view! {
        <div style=move || presence.style() node_ref=presence.node()>
            {children()}
        </div>
    }
}

/// The assistant's request to read the forwarder's rate sheet, which
/// gives way to what came of it once a person answers.
#[component]
pub fn ApprovalCard(
    #[prop(into)] view: Signal<RequestView>,
    #[prop(into)] pressed: Signal<Option<&'static str>>,
    on_decide: Callback<Decision>,
) -> impl IntoView {
    let is_asking = Signal::derive(move || view.get() == RequestView::Asking);
    let faces = use_swap(is_asking, view_key_of);
    let content_of = move |is_request: bool| {
        if is_request {
            return view! { <RequestBody pressed=pressed on_decide=on_decide /> }.into_any();
        }
        view! { <ResultLine view=view /> }.into_any()
    };
    view! {
        <section
            data-request="true"
            tabindex="-1"
            aria-label="Request to read the rate sheet"
            class=CARD
        >
            <AnimatedSize>
                <For each=move || faces.rows() key=|row| row.key let:row>
                    <FaceRow presence=row.presence>{content_of(row.item)}</FaceRow>
                </For>
            </AnimatedSize>
        </section>
    }
}
