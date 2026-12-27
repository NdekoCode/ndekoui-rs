use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{CopyPlusIcon, MoveIcon, TrashIcon, UnlockIcon};

use crate::components::lib::words::count_of;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuSeparator, DropdownMenuTrigger,
};
use crate::components::ui::input::Input;

use super::dom::hold_typing;
use super::fields::{NumberInput, PaintField, RangeField};
use super::model::{Edge, Field, Kind, Shape};
use super::store::{Store, act};

const FIELDS: [Field; 4] = [Field::X, Field::Y, Field::Width, Field::Height];

const EDGES: [(Edge, &str); 6] = [
    (Edge::Left, "Left of the page"),
    (Edge::Middle, "Middle, side to side"),
    (Edge::Right, "Right of the page"),
    (Edge::Top, "Top of the page"),
    (Edge::Centre, "Middle, top to bottom"),
    (Edge::Bottom, "Bottom of the page"),
];

fn edge_item(store: Store, edge: Edge, name: &'static str) -> impl IntoView {
    view! {
        <DropdownMenuItem on_click=move |_: ev::MouseEvent| {
            act(store, |studio| studio.align(edge));
        }>{name}</DropdownMenuItem>
    }
}

#[component]
fn ArrangeMenu(store: Store, can_restack: bool) -> impl IntoView {
    let trigger = button_variants(ButtonVariant::Outline, ButtonSize::Sm);
    let edges = move || {
        let edges = EDGES.into_iter();
        let edges = edges.map(|(edge, name)| edge_item(store, edge, name));
        edges.collect_view()
    };
    view! {
        <DropdownMenu>
            <DropdownMenuTrigger class=cn(&[&trigger, "flex-1"])>
                <MoveIcon />
                "Arrange"
            </DropdownMenuTrigger>
            <DropdownMenuContent class="w-56">
                {edges}
                <DropdownMenuSeparator />
                <DropdownMenuItem
                    disabled=!can_restack
                    on_click=move |_: ev::MouseEvent| act(store, |studio| studio.restack(true))
                >
                    "Bring forward"
                </DropdownMenuItem>
                <DropdownMenuItem
                    disabled=!can_restack
                    on_click=move |_: ev::MouseEvent| act(store, |studio| studio.restack(false))
                >
                    "Send backward"
                </DropdownMenuItem>
            </DropdownMenuContent>
        </DropdownMenu>
    }
}

#[component]
fn Actions(store: Store, can_restack: bool) -> impl IntoView {
    view! {
        <div class="flex items-center gap-1.5">
            <ArrangeMenu store=store can_restack=can_restack />
            <Button
                variant=ButtonVariant::Ghost
                size=ButtonSize::IconSm
                attr:aria-label="Duplicate"
                on_click=move |_: ev::MouseEvent| act(store, |studio| studio.duplicate())
            >
                <CopyPlusIcon />
            </Button>
            <Button
                variant=ButtonVariant::Ghost
                size=ButtonSize::IconSm
                attr:aria-label="Delete"
                on_click=move |_: ev::MouseEvent| act(store, |studio| studio.delete())
            >
                <TrashIcon />
            </Button>
        </div>
    }
}

fn part_of<Part>(store: Store, read: fn(&Shape) -> Part) -> Memo<Option<Part>>
where
    Part: PartialEq + Send + Sync + 'static,
{
    Memo::new(move |_| store.with(|studio| studio.only_selected().map(read)))
}

fn number_of(store: Store, read: fn(&Shape) -> f64) -> Signal<f64> {
    let part = part_of(store, read);
    Signal::derive(move || part.get().unwrap_or_default())
}

fn words_of(store: Store, read: fn(&Shape) -> String) -> Signal<String> {
    let part = part_of(store, read);
    Signal::derive(move || part.get().unwrap_or_default())
}

fn roundest_of(shape: &Shape) -> f64 {
    shape.width.min(shape.height) / 2.0
}

fn field_row(store: Store, field: Field) -> impl IntoView {
    let value = Signal::derive(move || {
        let value = store.with(|studio| studio.only_selected().map(|shape| shape.field(field)));
        value.unwrap_or_default()
    });
    view! { <NumberInput store=store field=field value=value /> }
}

#[component]
fn WordsField(store: Store) -> impl IntoView {
    let words = words_of(store, |shape| shape.text.clone());
    view! {
        <label class="flex flex-col gap-1.5">
            <span class="text-muted-foreground text-xs">"Words"</span>
            <Input
                class="h-8"
                value=words
                on_value_change=move |text: String| act(store, |studio| studio.set_text(&text))
                on:keydown=move |event: ev::KeyboardEvent| hold_typing(&event)
            />
        </label>
    }
}

#[component]
fn RadiusField(store: Store) -> impl IntoView {
    let roundest = number_of(store, roundest_of);
    let radius = number_of(store, |shape| shape.radius.min(roundest_of(shape)));
    view! {
        <RangeField
            label="Corner radius"
            value=radius
            max=roundest
            unit=" px"
            on_change=move |radius: f64| act(store, |studio| studio.set_radius(radius))
        />
    }
}

#[component]
fn FreeShape(store: Store) -> impl IntoView {
    let kind = part_of(store, |shape| shape.kind);
    let paint = part_of(store, |shape| shape.paint);
    let opacity = number_of(store, |shape| shape.opacity);
    let rows = FIELDS.into_iter();
    let rows = rows.map(|field| field_row(store, field)).collect_view();
    view! {
        <Actions store=store can_restack=true />
        <div class="flex flex-col gap-1.5">{rows}</div>
        <Show when=move || kind.get() == Some(Kind::Text)>
            <WordsField store=store />
        </Show>
        <PaintField store=store chosen=paint />
        <RangeField
            label="Opacity"
            value=opacity
            max=100.0
            unit="%"
            on_change=move |opacity: f64| act(store, |studio| studio.set_opacity(opacity))
        />
        <Show when=move || kind.get() == Some(Kind::Rectangle)>
            <RadiusField store=store />
        </Show>
    }
}

#[component]
fn LockedShape(store: Store) -> impl IntoView {
    let unlock = move |_: ev::MouseEvent| {
        act(store, |studio| {
            let id = studio.only_selected().map(|shape| shape.id);
            if let Some(id) = id {
                studio.toggle_locked(id);
            }
        });
    };
    view! {
        <p class="text-muted-foreground text-[13px] text-balance">
            "This layer is locked, so it stays where it is."
        </p>
        <Button variant=ButtonVariant::Outline size=ButtonSize::Sm on_click=unlock>
            <UnlockIcon />
            "Unlock layer"
        </Button>
    }
}

#[component]
fn OneShape(store: Store) -> impl IntoView {
    let name = words_of(store, |shape| shape.name.clone());
    let is_locked = part_of(store, |shape| shape.is_locked);
    let free = move || view! { <FreeShape store=store /> };
    view! {
        <Input
            attr:aria-label="Layer name"
            class="h-8 shrink-0 font-medium"
            value=name
            on_value_change=move |name: String| act(store, |studio| studio.set_name(&name))
            on:keydown=move |event: ev::KeyboardEvent| hold_typing(&event)
        />
        <Show when=move || is_locked.get() == Some(true) fallback=free>
            <LockedShape store=store />
        </Show>
    }
}

fn nothing() -> impl IntoView {
    view! {
        <h2 class="text-[13px] font-medium">"Nothing selected"</h2>
        <p class="text-muted-foreground text-[13px] text-balance">
            "Choose a layer to change its place, colour and opacity. Hold Shift to choose several."
        </p>
    }
}

#[component]
fn SeveralShapes(store: Store) -> impl IntoView {
    let title = move || {
        let count = store.with(|studio| studio.selected.len());
        count_of(count, "layer selected", Some("layers selected"))
    };
    let chosen = Memo::new(|_| None::<usize>);
    view! {
        <h2 class="text-[13px] font-medium">{title}</h2>
        <Actions store=store can_restack=false />
        <PaintField store=store chosen=chosen />
    }
}

#[component]
pub fn Properties(store: Store) -> impl IntoView {
    let count = Memo::new(move |_| store.with(|studio| studio.selected.len().min(2)));
    let body = move || match count.get() {
        0 => nothing().into_any(),
        1 => view! { <OneShape store=store /> }.into_any(),
        _ => view! { <SeveralShapes store=store /> }.into_any(),
    };
    view! {
        <div class="flex min-h-0 w-full flex-1 flex-col gap-4 overflow-y-auto p-1">{body}</div>
    }
}
