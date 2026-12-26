use leptos::prelude::*;

use super::scan_pattern::{GRID, Grain};

const REST_SCALE: f64 = 0.88;

const GROW_MS: u32 = 340;

const APPEAR_MS: u32 = 200;

const FADE_SHARE: f64 = 0.3;

const STILL_FADE: &str = "opacity 200ms linear";

const FALL_EASE: &str = "cubic-bezier(0.55, 0.085, 0.68, 0.53)";

const CELL_CLASS: &str = "bg-foreground absolute size-(--cell) rounded-[30%]";

fn percent_of(index: i32) -> f64 {
    let cell_percent = 100.0 / f64::from(GRID);
    let percent = f64::from(index) * cell_percent;
    let scaled = percent * 1000.0;
    let rounded = scaled.round();
    rounded / 1000.0
}

fn cells_style() -> String {
    let cell = percent_of(1);
    format!("--cell:{cell}%;--fall-ease:{FALL_EASE}")
}

fn place_of(grain: &Grain) -> String {
    let left = percent_of(grain.col);
    let top = percent_of(grain.row);
    format!("left:{left}%;top:{top}%;")
}

fn whole_percent_of(modules: f64) -> i64 {
    let percent = modules * 100.0;
    percent.round() as i64
}

fn travel_of(grain: &Grain) -> String {
    let across = whole_percent_of(grain.fall_x);
    let down = whole_percent_of(grain.fall_y);
    format!("{across}% {down}%")
}

fn fall_transition_of(grain: &Grain) -> String {
    let fade_span = grain.fall_ms * FADE_SHARE;
    let fade_ms = fade_span.round();
    let lands_at = grain.pour_delay_ms + grain.fall_ms;
    let fade_from = lands_at - fade_ms;
    let fall = format!(
        "translate {}ms var(--fall-ease) {}ms",
        grain.fall_ms, grain.pour_delay_ms
    );
    let fade = format!("opacity {fade_ms}ms linear {fade_from}ms");
    let shrink = format!("scale 1ms linear {lands_at}ms");
    [fall, fade, shrink].join(", ")
}

fn grow_transition_of(grain: &Grain) -> String {
    let delay = grain.grow_delay_ms;
    let grow = format!("scale {GROW_MS}ms var(--ease-out-strong) {delay}ms");
    let appear = format!("opacity {APPEAR_MS}ms linear {delay}ms");
    [grow, appear].join(", ")
}

fn still_opacity_of(is_fallen: bool) -> u8 {
    if is_fallen {
        return 0;
    }
    1
}

fn grain_style_of(grain: &Grain, is_fallen: bool, is_still: bool) -> String {
    let place = place_of(grain);
    if is_still {
        let opacity = still_opacity_of(is_fallen);
        return format!("{place}scale:{REST_SCALE};opacity:{opacity};transition:{STILL_FADE}");
    }
    if is_fallen {
        let travel = travel_of(grain);
        let transition = fall_transition_of(grain);
        return format!("{place}translate:{travel};scale:0;opacity:0;transition:{transition}");
    }
    let transition = grow_transition_of(grain);
    format!("{place}translate:0% 0%;scale:{REST_SCALE};opacity:1;transition:{transition}")
}

#[component]
pub fn ScanCells(
    grains: Vec<Grain>,
    #[prop(into)] is_fallen: Signal<bool>,
    #[prop(into)] is_still: Signal<bool>,
) -> impl IntoView {
    let cells = grains
        .into_iter()
        .map(|grain| {
            let style = move || {
                let has_fallen = is_fallen.get();
                let stands_still = is_still.get();
                grain_style_of(&grain, has_fallen, stands_still)
            };
            view! { <span style=style class=CELL_CLASS></span> }
        })
        .collect_view();
    view! {
        <div
            aria-hidden="true"
            style=cells_style()
            class="absolute inset-0 forced-colors:*:bg-[CanvasText]"
        >
            {cells}
        </div>
    }
}
