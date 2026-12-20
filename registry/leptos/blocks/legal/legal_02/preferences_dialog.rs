use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::{LockIcon, XIcon};
use ndekoui_leptos::{cn, use_id};

use crate::components::lib::demonstration::{pressed_quiet_of, pressed_solid_of};
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::switch::Switch;

use super::data::{
    NECESSARY, OPTIONAL_CATEGORIES, OptionalCategory, OptionalCategoryId, SITE_NAME,
};
use super::session::ConsentDraft;

const LAYER: &str = "absolute inset-0 z-30";

const BACKDROP: &str =
    "absolute inset-0 cursor-default bg-black/40 backdrop-blur-xs transition-opacity duration-200";

const PANEL: &str = "bg-card text-card-foreground hairline-ring ring-border absolute top-1/2 left-1/2 flex max-h-[calc(100%-2rem)] w-[calc(100%-2rem)] max-w-md -translate-x-1/2 -translate-y-1/2 flex-col gap-4 overflow-x-hidden overflow-y-auto rounded-2xl p-5 shadow-xl shadow-black/8 transition-[opacity,scale] duration-200 ease-(--ease-out-strong) @md:p-6";

const SWITCH_HOLDER: &str =
    "mt-0.5 inline-flex rounded-full transition-[scale] duration-150 ease-(--ease-out-strong)";

fn layer_of(is_open: bool) -> &'static str {
    if is_open {
        return "";
    }
    "pointer-events-none"
}

fn backdrop_of(is_open: bool) -> &'static str {
    if is_open {
        return "opacity-100";
    }
    "opacity-0"
}

fn panel_of(is_open: bool) -> &'static str {
    if is_open {
        return "scale-100 opacity-100";
    }
    "scale-95 opacity-0 duration-150"
}

/// The control the demonstration presses to switch the category `id`.
const fn switch_press_of(id: OptionalCategoryId) -> &'static str {
    match id {
        OptionalCategoryId::Preferences => "switch-preferences",
        OptionalCategoryId::Analytics => "switch-analytics",
        OptionalCategoryId::Marketing => "switch-marketing",
    }
}

fn locked_badge() -> impl IntoView {
    view! {
        <Badge variant=BadgeVariant::Secondary>
            <LockIcon />
            "Always on"
        </Badge>
    }
}

/// A kind of cookie with what it does, and the switch that allows it.
#[component]
fn CategoryRow(
    name: &'static str,
    line: &'static str,
    #[prop(into)] is_on: Signal<bool>,
    is_locked: bool,
    #[prop(into)] is_pressed: Signal<bool>,
    /// A locked category takes no change.
    #[prop(into, optional)]
    on_switch: Option<Callback<bool>>,
) -> impl IntoView {
    let name_id = use_id();
    let line_id = use_id();
    let labelled_by = name_id.clone();
    let described_by = line_id.clone();
    let holder_class = move || cn(&[SWITCH_HOLDER, pressed_quiet_of(is_pressed.get())]);
    let badge = is_locked.then(locked_badge);
    view! {
        <li class="flex items-start gap-4 py-3">
            <div class="flex min-w-0 flex-1 flex-col gap-1">
                <p id=name_id class="flex flex-wrap items-center gap-2 text-[13px] font-medium">
                    {name}
                    {badge}
                </p>
                <p id=line_id class="text-muted-foreground text-xs text-pretty">
                    {line}
                </p>
            </div>
            <span class=holder_class>
                <Switch
                    checked=is_on
                    disabled=is_locked
                    nostrip:on_checked_change=on_switch
                    attr:aria-labelledby=labelled_by
                    attr:aria-describedby=described_by
                />
            </span>
        </li>
    }
}

fn optional_row_of(
    category: &'static OptionalCategory,
    draft: Signal<ConsentDraft>,
    pressed: Signal<Option<&'static str>>,
    on_switch: Callback<(OptionalCategoryId, bool)>,
) -> impl IntoView + use<> {
    let id = category.id;
    let control = switch_press_of(id);
    let is_on = Signal::derive(move || draft.get().is_on(id));
    let is_pressed = Signal::derive(move || pressed.get() == Some(control));
    let switch = move |is_on: bool| on_switch.run((id, is_on));
    view! {
        <CategoryRow
            name=category.name
            line=category.line
            is_on=is_on
            is_locked=false
            is_pressed=is_pressed
            on_switch=switch
        />
    }
}

/// Drawn inside the block, so it never covers anything but the page it belongs to. While it is
/// open the page under it is inert, so the keyboard stays in the dialog until it closes.
#[component]
pub fn PreferencesDialog(
    #[prop(into)] is_open: Signal<bool>,
    #[prop(into)] draft: Signal<ConsentDraft>,
    #[prop(into)] pressed: Signal<Option<&'static str>>,
    #[prop(into)] on_switch: Callback<(OptionalCategoryId, bool)>,
    #[prop(into)] on_accept_all: Callback<()>,
    #[prop(into)] on_reject_all: Callback<()>,
    #[prop(into)] on_save: Callback<()>,
    #[prop(into)] on_close: Callback<()>,
) -> impl IntoView {
    let title_id = use_id();
    let line_id = use_id();
    let labelled_by = title_id.clone();
    let described_by = line_id.clone();
    let description = format!(
        "Choose what {SITE_NAME} may keep on this device. You can change it any time from Cookie settings at the foot of the page."
    );
    let close_on_escape = move |event: ev::KeyboardEvent| {
        if event.key() != "Escape" {
            return;
        }
        event.prevent_default();
        on_close.run(());
    };
    let layer_class = move || cn(&[LAYER, layer_of(is_open.get())]);
    let backdrop_class = move || cn(&[BACKDROP, backdrop_of(is_open.get())]);
    let panel_class = move || cn(&[PANEL, panel_of(is_open.get())]);
    let reject_class = Signal::derive(move || {
        let is_pressed = pressed.get() == Some("reject-in-dialog");
        pressed_quiet_of(is_pressed).to_string()
    });
    let save_class = Signal::derive(move || {
        let is_pressed = pressed.get() == Some("save");
        pressed_solid_of(is_pressed).to_string()
    });
    let optional_rows = move || {
        let rows = OPTIONAL_CATEGORIES
            .iter()
            .map(|category| optional_row_of(category, draft, pressed, on_switch));
        rows.collect_view()
    };
    view! {
        <div inert=move || !is_open.get() on:keydown=close_on_escape class=layer_class>
            <button
                type="button"
                tabindex="-1"
                aria-label="Close cookie preferences"
                on:click=move |_| on_close.run(())
                class=backdrop_class
            ></button>
            <div
                role="dialog"
                aria-modal="true"
                aria-labelledby=labelled_by
                aria-describedby=described_by
                class=panel_class
            >
                <div class="flex flex-col gap-1.5 pe-8">
                    <h2
                        id=title_id
                        data-dialog-title="true"
                        tabindex="-1"
                        class="text-lg leading-tight font-semibold outline-none"
                    >
                        "Cookie preferences"
                    </h2>
                    <p id=line_id class="text-muted-foreground text-[13px] text-pretty">
                        {description}
                    </p>
                </div>
                <ul class="hairline-divide-y divide-border flex flex-col">
                    <CategoryRow
                        name=NECESSARY.name
                        line=NECESSARY.line
                        is_on=true
                        is_locked=true
                        is_pressed=false
                    />
                    {optional_rows}
                </ul>
                <div class="flex flex-wrap items-center justify-end gap-2">
                    <Button
                        r#type="button"
                        variant=ButtonVariant::Outline
                        on_click=move |_| on_reject_all.run(())
                        class=reject_class
                    >
                        "Reject all"
                    </Button>
                    <Button
                        r#type="button"
                        variant=ButtonVariant::Outline
                        on_click=move |_| on_accept_all.run(())
                    >
                        "Accept all"
                    </Button>
                    <Button r#type="button" on_click=move |_| on_save.run(()) class=save_class>
                        "Save choices"
                    </Button>
                </div>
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
            </div>
        </div>
    }
}
