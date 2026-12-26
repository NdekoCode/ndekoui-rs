use leptos::ev;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::{Element, HtmlElement};
use ndekoui_leptos::icons::{
    ChevronsUpDownIcon, Icon, IconProps, LogOutIcon, MonitorIcon, MoonIcon, SettingsIcon, SunIcon,
};
use ndekoui_leptos::position::Align;

use crate::components::ui::popover::{Popover, PopoverContent, PopoverTrigger};
use crate::components::user_menu::parts::face::{
    FACE_CHEVRON, FACE_TRIGGER, Face, FaceStage, notice,
};

struct Theme {
    id: &'static str,
    label: &'static str,
    icon: Icon,
    hint: &'static str,
}

const THEME_COUNT: usize = 3;

static THEMES: [Theme; THEME_COUNT] = [
    Theme {
        id: "system",
        label: "System",
        icon: MonitorIcon,
        hint: "Follows your device",
    },
    Theme {
        id: "light",
        label: "Light",
        icon: SunIcon,
        hint: "Light, day and night",
    },
    Theme {
        id: "dark",
        label: "Dark",
        icon: MoonIcon,
        hint: "Dark, day and night",
    },
];

const TILES: &str = "grid grid-cols-3 gap-1 px-1 pt-0.5 pb-1.5";

const TILE: &str = "text-muted-foreground hover:bg-foreground/[0.04] focus-visible:ring-ring/25 aria-checked:bg-foreground/[0.07] aria-checked:text-foreground flex h-15 flex-col items-center justify-center gap-1.5 rounded-md text-xs font-medium outline-none transition-[background-color,color,scale] duration-150 focus-visible:ring-[3px] active:scale-[0.97] motion-reduce:active:scale-100 [&_svg]:size-4";

fn theme_of(id: &str) -> &'static Theme {
    let found = THEMES.iter().find(|theme| theme.id == id);
    found.unwrap_or(&THEMES[0])
}

fn tab_index_of(is_chosen: bool) -> &'static str {
    if is_chosen {
        return "0";
    }
    "-1"
}

fn neighbour_of(id: &str, step: usize) -> &'static str {
    let found = THEMES.iter().position(|theme| theme.id == id);
    let index = found.unwrap_or_default();
    let next = (index + step) % THEME_COUNT;
    THEMES[next].id
}

const FORWARD: usize = 1;

const BACKWARD: usize = THEME_COUNT - 1;

const ROW: &str = "hover:bg-foreground/5 focus-visible:ring-ring/25 flex h-8 w-full items-center gap-2.5 rounded-md px-2 text-left text-[13px] outline-none transition-colors duration-150 focus-visible:ring-[3px] [&_svg]:text-muted-foreground [&_svg]:size-4";

fn focus_tile(event: &ev::KeyboardEvent, id: &str) {
    let pressed = event.target();
    let pressed = pressed.and_then(|pressed| pressed.dyn_into::<Element>().ok());
    let group = pressed.and_then(|pressed| pressed.parent_element());
    let found = THEMES.iter().position(|theme| theme.id == id);
    let place = found.unwrap_or_default() + 1;
    let selector = format!("[role=radio]:nth-child({place})");
    let tile = group.and_then(|group| group.query_selector(&selector).ok().flatten());
    let tile = tile.and_then(|tile| tile.dyn_into::<HtmlElement>().ok());
    if let Some(tile) = tile {
        let _ = tile.focus();
    }
}

#[component]
fn ThemeTile(theme: &'static Theme, chosen: RwSignal<&'static str>) -> impl IntoView {
    let is_chosen = move || chosen.get() == theme.id;
    let follow_keys = move |event: ev::KeyboardEvent| {
        let step = match event.key().as_str() {
            "ArrowRight" | "ArrowDown" => FORWARD,
            "ArrowLeft" | "ArrowUp" => BACKWARD,
            _ => return,
        };
        event.prevent_default();
        let next = neighbour_of(theme.id, step);
        chosen.set(next);
        focus_tile(&event, next);
    };
    view! {
        <button
            type="button"
            role="radio"
            aria-checked=move || is_chosen().to_string()
            tabindex=move || tab_index_of(is_chosen())
            class=TILE
            on:click=move |_| chosen.set(theme.id)
            on:keydown=follow_keys
        >
            {(theme.icon)(IconProps::builder().build())}
            {theme.label}
        </button>
    }
}

#[component]
pub fn UserMenu03() -> impl IntoView {
    let chosen = RwSignal::new(THEMES[0].id);
    let hint = Signal::derive(move || theme_of(chosen.get()).hint.to_string());
    let tiles = move || {
        let tiles = THEMES.iter().map(move |theme| {
            view! { <ThemeTile theme=theme chosen=chosen /> }
        });
        tiles.collect_view()
    };
    view! {
        <FaceStage>
            <Popover>
                <PopoverTrigger class=FACE_TRIGGER>
                    <Face name="Mika Sorel" hint=hint />
                    <ChevronsUpDownIcon class=FACE_CHEVRON />
                </PopoverTrigger>
                <PopoverContent align=Align::Start class="w-61 p-1">
                    <p
                        id="user-menu-03-theme"
                        class="text-muted-foreground px-2 py-1.5 text-xs font-medium"
                    >
                        "Theme"
                    </p>
                    <div role="radiogroup" aria-labelledby="user-menu-03-theme" class=TILES>
                        {tiles()}
                    </div>
                    <button
                        type="button"
                        class=ROW
                        on:click=notice("The preferences would open here")
                    >
                        <SettingsIcon />
                        "Preferences"
                    </button>
                    <button type="button" class=ROW on:click=notice("You would be signed out here")>
                        <LogOutIcon />
                        "Sign out"
                    </button>
                </PopoverContent>
            </Popover>
        </FaceStage>
    }
}
