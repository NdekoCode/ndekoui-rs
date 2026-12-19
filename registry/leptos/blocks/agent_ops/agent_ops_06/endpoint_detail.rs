use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{
    ArrowLeftIcon, CheckIcon, CircleCheckIcon, CircleXIcon, EyeIcon, EyeOffIcon, LoaderIcon,
};
use ndekoui_leptos::motion::{
    PresenceList, PresenceMode, PresenceMotion, PresenceRow, use_presence_list, use_row_presence,
};
use ndekoui_leptos::number_format::NumberFormatOptions;
use ndekoui_leptos::use_prefers_reduced_motion;

use crate::components::core::motion_number::MotionNumber;
use crate::components::core::word_roll::WordRoll;
use crate::components::lib::motion_presets::row_presence_of;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::{Fold, Swap};
use crate::components::ui::copy_button::CopyButton;
use crate::components::ui::morph_button::{MorphButton, MorphLabels, MorphState};

use super::data::{Delivery, DeliveryStatus, Endpoint, HOURS, HourBucket};
use super::endpoint_list::{health_dot_of, health_word_of, move_between_rows};
use super::inspector::{Inspector, code_variant_of, code_word_of};
use super::session::{
    DayTotals, InspectorTab, RotateStatus, WebhookAction, WebhookState, deliveries_of, health_of,
    hours_of, totals_of,
};

const RATE_FORMAT: NumberFormatOptions = NumberFormatOptions {
    minimum_fraction_digits: Some(1),
    maximum_fraction_digits: Some(1),
    ..NumberFormatOptions::new()
};

const HEALTH_WORDS: [&str; 3] = ["Healthy", "Retrying", "Failing"];

const SECRET_PREFIX: &str = "whsec_";

const SHOWN_TAIL: usize = 4;

const INSPECTOR_KEY: &str = "inspector";

const CARD: &str = "bg-card hairline-ring ring-border dark:bg-foreground/[0.03] flex flex-col gap-5 rounded-xl p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const DOT: &str = "size-2 shrink-0 rounded-full transition-colors duration-300";

const BAR: &str = "h-full min-w-0 flex-1 origin-bottom rounded-t-[2px] transition-[transform,background-color] duration-300 ease-(--ease-out-strong)";

const DELIVERY_ROW: &str = "focus-visible:ring-ring/25 flex h-10 min-w-0 flex-1 cursor-pointer items-center gap-2.5 rounded-lg px-2 text-start transition-[background-color,scale] duration-150 outline-none focus-visible:ring-[3px] focus-visible:ring-inset";

const SECRET_CODE: &str = "bg-foreground/[0.04] dark:bg-foreground/[0.06] h-8 min-w-0 flex-1 truncate rounded-md px-2.5 font-mono text-xs leading-8";

const SECRET_BOX: &str = "bg-card hairline-ring ring-foreground/12 dark:bg-foreground/[0.04] flex h-8 items-center gap-1 rounded-md ps-2.5 pe-1";

fn health_words() -> Vec<String> {
    let words = HEALTH_WORDS.map(String::from);
    Vec::from(words)
}

fn retry_state_of(status: DeliveryStatus) -> MorphState {
    match status {
        DeliveryStatus::Failed => MorphState::Idle,
        DeliveryStatus::Pending => MorphState::Busy,
        DeliveryStatus::Done => MorphState::Done,
    }
}

fn retry_labels() -> MorphLabels {
    MorphLabels::new("Retry", "Retrying", "Delivered")
}

/// whsec_ and the last four characters stay readable, so two secrets can
/// be told apart.
fn masked_of(secret: &str) -> String {
    let start = secret.len().saturating_sub(SHOWN_TAIL);
    let tail = &secret[start..];
    format!("{SECRET_PREFIX}••••••••••••{tail}")
}

fn shown_secret_of(secret: &str, is_shown: bool) -> String {
    if is_shown {
        return secret.to_string();
    }
    masked_of(secret)
}

fn reveal_label_of(is_shown: bool) -> &'static str {
    if is_shown {
        return "Hide the signing secret";
    }
    "Show the signing secret"
}

fn delivered_word_of(totals: DayTotals) -> String {
    let total = totals.ok + totals.failed;
    if total == 0 {
        return String::from("No delivery in the last 24 hours");
    }
    if totals.failed == 0 {
        return format!("{total} delivered, none failed");
    }
    format!("{total} sent, {} failed", totals.failed)
}

fn max_total_of(hours: &[HourBucket]) -> u32 {
    let mut max: u32 = 1;
    for bucket in hours {
        let total = bucket.ok + bucket.failed;
        max = max.max(total);
    }
    max
}

fn bar_style_at(hours: &[HourBucket], hour: usize) -> String {
    let Some(bucket) = hours.get(hour) else {
        return String::new();
    };
    let max = max_total_of(hours);
    let total = bucket.ok + bucket.failed;
    let ratio = f64::from(total) / f64::from(max);
    let share = ratio.max(0.06);
    format!("transform:scaleY({share})")
}

fn bar_tone_at(hours: &[HourBucket], hour: usize) -> &'static str {
    let has_failed = hours.get(hour).is_some_and(|bucket| bucket.failed > 0);
    if has_failed {
        return "bg-destructive";
    }
    "bg-foreground/25"
}

fn row_tone_of(is_open: bool) -> &'static str {
    if is_open {
        return "bg-foreground/[0.05]";
    }
    "hover:bg-foreground/[0.03]"
}

fn pressed_quiet_of(is_pressed: bool) -> &'static str {
    if is_pressed {
        return "scale-[0.985] bg-foreground/[0.07]";
    }
    ""
}

fn pressed_button_of(is_pressed: bool) -> &'static str {
    if is_pressed {
        return "scale-[0.94] bg-foreground/[0.07]";
    }
    ""
}

/// A delivery shows the retry control while it fails or once it has been
/// sent again.
fn shows_retry(delivery: &Delivery) -> bool {
    let was_sent_again = delivery.attempt > 1;
    let is_settled = delivery.status == DeliveryStatus::Done;
    was_sent_again || !is_settled
}

fn status_key_of(status: DeliveryStatus) -> &'static str {
    match status {
        DeliveryStatus::Done => "done",
        DeliveryStatus::Failed => "failed",
        DeliveryStatus::Pending => "pending",
    }
}

fn mark_icon_of(status: DeliveryStatus) -> AnyView {
    match status {
        DeliveryStatus::Done => {
            view! { <CircleCheckIcon class="text-success-foreground size-4" /> }.into_any()
        }
        DeliveryStatus::Failed => {
            view! { <CircleXIcon class="text-destructive-ink size-4" /> }.into_any()
        }
        DeliveryStatus::Pending => {
            view! { <LoaderIcon class="text-muted-foreground size-4 animate-spin" /> }.into_any()
        }
    }
}

fn eye_icon_of(is_shown: bool) -> AnyView {
    if is_shown {
        return view! { <EyeOffIcon /> }.into_any();
    }
    view! { <EyeIcon /> }.into_any()
}

fn delivery_in(deliveries: &[Delivery], id: &str) -> Option<Delivery> {
    let found = deliveries.iter().find(|delivery| delivery.id == id);
    found.copied()
}

/// The item of the row `key`: the latest while it is in the list, the last
/// one while it leaves.
fn item_in<K, T>(list: &PresenceList<K, T>, key: &K) -> Option<T>
where
    K: Clone + PartialEq + Send + Sync + 'static,
    T: Clone + Send + Sync + 'static,
{
    let rows = list.rows();
    let row = rows.into_iter().find(|row| row.key == *key);
    row.map(|row| row.item)
}

/// One bar per hour, as tall as its traffic; an hour with a failure takes
/// the failure colour.
#[component]
fn HourStrip(
    #[prop(into)] hours: Signal<Vec<HourBucket>>,
    #[prop(into)] summary: Signal<String>,
) -> impl IntoView {
    let label = move || format!("Deliveries per hour over 24 hours. {}", summary.get());
    let bars = (0..HOURS).map(|hour| {
        let style = move || hours.with(|hours| bar_style_at(hours, hour));
        let class = move || {
            let tone = hours.with(|hours| bar_tone_at(hours, hour));
            cn(&[BAR, tone])
        };
        view! { <span style=style class=class></span> }
    });
    let bars = bars.collect_view();

    view! {
        <div class="flex flex-col gap-1.5">
            <div role="img" aria-label=label class="flex h-10 items-end gap-[3px]">
                {bars}
            </div>
            <div aria-hidden="true" class="text-muted-foreground flex justify-between text-[11px]">
                <span>"24 h ago"</span>
                <span>"Now"</span>
            </div>
        </div>
    }
}

#[component]
fn DeliveryRow(
    fallback: Delivery,
    #[prop(into)] deliveries: Signal<Vec<Delivery>>,
    #[prop(into)] open_id: Signal<Option<&'static str>>,
    #[prop(into)] has_retry_column: Signal<bool>,
    #[prop(into)] pressed: Signal<Option<&'static str>>,
    on_open: Callback<&'static str>,
    on_retry: Callback<&'static str>,
) -> impl IntoView {
    let id = fallback.id;
    let delivery = Memo::new(move |_| {
        let found = deliveries.with(|all| delivery_in(all, id));
        found.unwrap_or(fallback)
    });
    let status = Memo::new(move |_| delivery.get().status);
    let is_open = Signal::derive(move || open_id.get() == Some(id));
    let open_control = format!("delivery-{id}");
    let retry_control = format!("retry-{id}");
    let row_class = move || {
        let held = pressed.get();
        let is_pressed = held == Some(open_control.as_str());
        let tone = row_tone_of(is_open.get());
        cn(&[DELIVERY_ROW, tone, pressed_quiet_of(is_pressed)])
    };
    let aria_expanded = move || is_open.get().to_string();
    let code_word = Signal::derive(move || delivery.with(code_word_of));
    let variant = Signal::derive(move || code_variant_of(status.get()));
    let status_key = Signal::derive(move || status_key_of(status.get()).to_string());
    let retry_state = Signal::derive(move || retry_state_of(status.get()));
    let retry_class = Signal::derive(move || {
        let held = pressed.get();
        let is_pressed = held == Some(retry_control.as_str());
        pressed_button_of(is_pressed).to_string()
    });
    let shows_retry_now = move || delivery.with(shows_retry);
    let retry_column = move || {
        let has_column = has_retry_column.get();
        has_column.then(|| {
            view! {
                <span class="flex w-[5.5rem] shrink-0 justify-end">
                    <Show when=shows_retry_now>
                        <MorphButton
                            r#type="button"
                            size=ButtonSize::Sm
                            variant=ButtonVariant::Outline
                            state=retry_state
                            labels=retry_labels()
                            on_click=move |_| on_retry.run(id)
                            class=retry_class
                        />
                    </Show>
                </span>
            }
        })
    };

    view! {
        <div class="flex items-center gap-1.5">
            <button
                type="button"
                data-row="true"
                aria-expanded=aria_expanded
                on:click=move |_| on_open.run(id)
                class=row_class
            >
                <Swap swap_key=status_key class="size-4 shrink-0">
                    {move || mark_icon_of(status.get())}
                </Swap>
                <code class="min-w-0 flex-1 truncate font-mono text-xs">
                    {fallback.event.name()}
                </code>
                <Badge variant=variant class="tabular-nums transition-colors duration-300">
                    <Swap swap_key=code_word>{move || code_word.get()}</Swap>
                </Badge>
                <span class="text-muted-foreground hidden w-16 shrink-0 text-end text-xs tabular-nums @sm:block">
                    {fallback.time}
                </span>
            </button>
            {retry_column}
        </div>
    }
}

#[component]
fn SecretRow(
    #[prop(into)] secret: Signal<&'static str>,
    #[prop(into)] is_shown: Signal<bool>,
    #[prop(into)] rotate: Signal<RotateStatus>,
    on_action: Callback<WebhookAction>,
) -> impl IntoView {
    let is_asking = Signal::derive(move || rotate.get() == RotateStatus::Asking);
    let is_rotated = Signal::derive(move || rotate.get() == RotateStatus::Rotated);
    let shown_secret = move || shown_secret_of(secret.get(), is_shown.get());
    let aria_pressed = move || is_shown.get().to_string();
    let aria_expanded = move || is_asking.get().to_string();
    let reveal_label = move || reveal_label_of(is_shown.get());
    let eye_key = Signal::derive(move || is_shown.get().to_string());
    let copied_text = Signal::derive(move || secret.get().to_string());

    view! {
        <div class="flex flex-col gap-2">
            <h3 class="text-muted-foreground text-xs">"Signing secret"</h3>
            <div class="flex items-center gap-1">
                <code class=SECRET_CODE>{shown_secret}</code>
                <Button
                    r#type="button"
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::Icon
                    attr:aria-pressed=aria_pressed
                    attr:aria-label=reveal_label
                    on_click=move |_| on_action.run(WebhookAction::SecretToggled)
                    class="text-muted-foreground"
                >
                    <Swap swap_key=eye_key>{move || eye_icon_of(is_shown.get())}</Swap>
                </Button>
                <Button
                    r#type="button"
                    variant=ButtonVariant::Outline
                    attr:aria-expanded=aria_expanded
                    disabled=is_rotated
                    on_click=move |_| on_action.run(WebhookAction::RotateAsked)
                >
                    "Rotate"
                </Button>
            </div>
            <Fold open=is_asking>
                <div class="bg-destructive/10 flex flex-wrap items-center gap-x-3 gap-y-2 rounded-lg p-2.5">
                    <p class="min-w-48 flex-1 text-xs leading-5">
                        "Rotate the secret? Deliveries signed with the old one are refused from that moment."
                    </p>
                    <div class="flex items-center gap-2">
                        <Button
                            r#type="button"
                            size=ButtonSize::Sm
                            variant=ButtonVariant::Destructive
                            on_click=move |_| on_action.run(WebhookAction::Rotated)
                        >
                            "Rotate secret"
                        </Button>
                        <Button
                            r#type="button"
                            size=ButtonSize::Sm
                            variant=ButtonVariant::Ghost
                            on_click=move |_| on_action.run(WebhookAction::RotateCancelled)
                        >
                            "Keep it"
                        </Button>
                    </div>
                </div>
            </Fold>
            <Fold open=is_rotated>
                <div class="bg-foreground/[0.03] dark:bg-foreground/[0.05] flex flex-col gap-2.5 rounded-lg p-2.5">
                    <p class="flex items-center gap-1.5 text-xs">
                        <CheckIcon class="text-success-foreground size-3.5 shrink-0" />
                        "New secret, shown once. Copy it before you close this"
                    </p>
                    <div class=SECRET_BOX>
                        <code class="min-w-0 flex-1 truncate font-mono text-xs">
                            {move || secret.get()}
                        </code>
                        <CopyButton text=copied_text label="Copy the new signing secret" />
                    </div>
                    <Button
                        r#type="button"
                        variant=ButtonVariant::Outline
                        size=ButtonSize::Sm
                        on_click=move |_| on_action.run(WebhookAction::RotateDone)
                        class="self-end"
                    >
                        "Done"
                    </Button>
                </div>
            </Fold>
        </div>
    }
}

/// The open delivery's inspector, folding in as it opens and out as it
/// closes.
#[component]
fn InspectorItem(
    fallback: Delivery,
    list: PresenceList<&'static str, Delivery>,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
    #[prop(into)] tab: Signal<InspectorTab>,
    on_tab_change: Callback<InspectorTab>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    let delivery = Memo::new(move |_| {
        let found = item_in(&list, &INSPECTOR_KEY);
        found.unwrap_or(fallback)
    });

    view! {
        <div class="overflow-hidden" style=move || presence.style() node_ref=presence.node()>
            <Inspector delivery=delivery tab=tab on_tab_change=on_tab_change />
        </div>
    }
}

/// One endpoint: its health, its success rate over a day, its signing
/// secret, and its recent deliveries with the open one inspected.
#[component]
pub fn EndpointDetail(
    #[prop(into)] endpoint: Signal<Endpoint>,
    #[prop(into)] state: Signal<WebhookState>,
    #[prop(into)] pressed: Signal<Option<&'static str>>,
    on_action: Callback<WebhookAction>,
    on_back: Callback<()>,
    on_retry: Callback<&'static str>,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = Signal::derive(move || row_presence_of(should_reduce_motion.get()));
    let endpoint_id = Memo::new(move |_| endpoint.with(|endpoint| endpoint.id.clone()));
    let health = Memo::new(move |_| {
        let id = endpoint_id.get();
        state.with(|state| health_of(state, &id))
    });
    let hours = Memo::new(move |_| {
        let current = endpoint.get();
        state.with(|state| hours_of(state, &current))
    });
    let totals = Memo::new(move |_| hours.with(|hours| totals_of(hours)));
    let deliveries = Memo::new(move |_| {
        let id = endpoint_id.get();
        state.with(|state| deliveries_of(state, &id))
    });
    let open_id = Memo::new(move |_| state.with(|state| state.open_delivery_id));
    let has_deliveries = move || deliveries.with(|deliveries| !deliveries.is_empty());
    let has_retry_column =
        Signal::derive(move || deliveries.with(|all| all.iter().any(shows_retry)));
    let summary = Signal::derive(move || delivered_word_of(totals.get()));
    let shown_delivery = Memo::new(move |_| {
        let Some(id) = open_id.get() else {
            return Vec::new();
        };
        let found = deliveries.with(|all| delivery_in(all, id));
        found.into_iter().collect::<Vec<_>>()
    });
    let inspector = use_presence_list(shown_delivery, |_| INSPECTOR_KEY, PresenceMode::Sync);
    let tab = Memo::new(move |_| state.with(|state| state.tab));
    let secret = Memo::new(move |_| endpoint.with(|endpoint| endpoint.secret));
    let is_secret_shown = Memo::new(move |_| state.with(|state| state.is_secret_shown));
    let rotate = Memo::new(move |_| state.with(|state| state.rotate));
    let rate = Signal::derive(move || totals.get().rate);
    let url = move || endpoint.with(|endpoint| endpoint.url.clone());
    let dot_class = move || cn(&[DOT, health_dot_of(health.get())]);
    let health_word = Signal::derive(move || health_word_of(health.get()).to_string());
    let back_class = Signal::derive(move || {
        let is_back_pressed = pressed.get() == Some("back");
        cn(&[
            "text-muted-foreground -ms-2 self-start @4xl:hidden",
            pressed_button_of(is_back_pressed),
        ])
    });
    let open_delivery = Callback::new(move |id: &'static str| {
        on_action.run(WebhookAction::DeliveryOpened(id));
    });
    let change_tab = Callback::new(move |tab: InspectorTab| on_action.run(WebhookAction::Tab(tab)));

    view! {
        <section
            aria-label="Endpoint"
            class="flex flex-col gap-4 transition-opacity duration-200 starting:opacity-0"
        >
            <Button
                r#type="button"
                variant=ButtonVariant::Ghost
                size=ButtonSize::Sm
                attr:data-back="true"
                on_click=move |_| on_back.run(())
                class=back_class
            >
                <ArrowLeftIcon />
                "Endpoints"
            </Button>

            <div class=CARD>
                <header class="flex flex-col gap-1.5">
                    <p class="flex items-center gap-2 text-xs">
                        <span aria-hidden="true" class=dot_class></span>
                        <WordRoll text=health_word labels=health_words() />
                    </p>
                    <h2 class="font-mono text-[13px] font-medium break-all">{url}</h2>
                </header>

                <div class="flex flex-col gap-3">
                    <div class="flex flex-wrap items-baseline gap-x-2.5 gap-y-1">
                        <MotionNumber
                            value=rate
                            format=RATE_FORMAT
                            suffix="%"
                            class="text-2xl leading-8 font-semibold"
                        />
                        <span class="text-muted-foreground text-xs">
                            "answered with a success in 24 hours"
                        </span>
                        <Badge variant=BadgeVariant::Secondary class="ms-auto">
                            "Illustrative"
                        </Badge>
                    </div>
                    <HourStrip hours=hours summary=summary />
                    <p class="text-muted-foreground text-xs tabular-nums">
                        {move || summary.get()}
                    </p>
                </div>

                <SecretRow
                    secret=secret
                    is_shown=is_secret_shown
                    rotate=rotate
                    on_action=on_action
                />

                <div class="flex flex-col gap-2">
                    <h3 class="text-muted-foreground text-xs">"Recent deliveries"</h3>
                    <Show when=move || !has_deliveries()>
                        <p class="text-muted-foreground text-[13px]">
                            "Nothing was sent here yet. The first event shows up in this list."
                        </p>
                    </Show>
                    <ul class="-mx-2 flex flex-col" on:keydown=move_between_rows>
                        <For each=move || deliveries.get() key=|delivery| delivery.id let:delivery>
                            <li>
                                <DeliveryRow
                                    fallback=delivery
                                    deliveries=deliveries
                                    open_id=open_id
                                    has_retry_column=has_retry_column
                                    pressed=pressed
                                    on_open=open_delivery
                                    on_retry=on_retry
                                />
                            </li>
                        </For>
                    </ul>
                    <For each=move || inspector.rows() key=|row| row.key let:row>
                        <InspectorItem
                            fallback=row.item
                            list=inspector
                            presence=row.presence
                            motion=motion
                            tab=tab
                            on_tab_change=change_tab
                        />
                    </For>
                </div>
            </div>
        </section>
    }
}
