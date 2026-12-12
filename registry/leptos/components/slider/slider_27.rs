use leptos::prelude::*;
use ndekoui_leptos::Orientation;
use ndekoui_leptos::slider::{
    Slider as SliderPrimitive, SliderControl, SliderIndicator, SliderThumb, SliderTrack,
};

struct Band {
    frequency: &'static str,
    name: &'static str,
    initial_gain: f64,
}

const BANDS: [Band; 5] = [
    Band {
        frequency: "60",
        name: "60 Hz",
        initial_gain: 2.0,
    },
    Band {
        frequency: "250",
        name: "250 Hz",
        initial_gain: 1.0,
    },
    Band {
        frequency: "1k",
        name: "1 kHz",
        initial_gain: -1.0,
    },
    Band {
        frequency: "4k",
        name: "4 kHz",
        initial_gain: -3.0,
    },
    Band {
        frequency: "16k",
        name: "16 kHz",
        initial_gain: 2.0,
    },
];

const MIN_GAIN: f64 = -5.0;

const MAX_GAIN: f64 = 5.0;

const CONTROL: &str = "relative flex h-full touch-none flex-col items-center px-2 select-none data-disabled:opacity-50";

const TRACK: &str = "bg-foreground/10 relative h-full w-1 grow rounded-full";

const THUMB: &str = concat!(
    "group/thumb block h-6 w-4 shrink-0 rounded-[5px] bg-white shadow-[0_1px_3px_rgb(0_0_0/0.18)] hairline-ring ring-foreground/15 outline-none ",
    "transition-[scale,box-shadow] duration-150 ease-(--ease-out-strong) has-focus-visible:ring-[3px] has-focus-visible:ring-ring/30 data-dragging:scale-110",
);

const VALUE_BUBBLE: &str = concat!(
    "pointer-events-none absolute start-full top-1/2 ms-2.5 -translate-y-1/2 origin-left whitespace-nowrap ",
    "rounded-lg px-2 py-1 text-xs font-medium tabular-nums text-popover-foreground ",
    "[--bubble-top:var(--popover)] [--bubble-bottom:color-mix(in_oklab,var(--popover),var(--primary)_9%)] ",
    "bg-linear-to-b from-(--bubble-top) to-(--bubble-bottom) hairline-ring ring-border shadow-md shadow-black/6 ",
    "scale-95 opacity-0 transition-[opacity,scale] duration-150 ease-(--ease-out-strong) ",
    "group-data-dragging/thumb:scale-100 group-data-dragging/thumb:opacity-100 ",
    "group-has-focus-visible/thumb:scale-100 group-has-focus-visible/thumb:opacity-100",
);

const BAND: &str =
    "relative flex flex-col items-center gap-2 has-focus-visible:z-10 has-data-dragging:z-10";

fn gain_label_of(gain: f64) -> String {
    if gain > 0.0 {
        return format!("+{gain} dB");
    }
    format!("{gain} dB")
}

/// What a thumb announces: its gain with a sign and a unit.
fn gain_text_of((_formatted_value, gain, _index): (String, f64, usize)) -> String {
    gain_label_of(gain)
}

fn first_gain_of(values: &[f64]) -> f64 {
    let first = values.first();
    first.copied().unwrap_or_default()
}

/// One band of the equalizer: a vertical slider whose thumb shows its gain
/// while it is dragged or focused, over the band's frequency.
#[component]
fn EqualizerBand(band: &'static Band) -> impl IntoView {
    let gain = RwSignal::new(band.initial_gain);
    let slider_value = Signal::derive(move || vec![gain.get()]);
    let change_gain = move |values: Vec<f64>| {
        let next_gain = first_gain_of(&values);
        gain.set(next_gain);
    };
    let gain_label = move || gain_label_of(gain.get());
    let name = band.name;
    let frequency = band.frequency;
    view! {
        <div class=BAND>
            <SliderPrimitive
                value=slider_value
                on_value_change=change_gain
                min=MIN_GAIN
                max=MAX_GAIN
                orientation=Orientation::Vertical
                class="min-h-0 flex-1"
            >
                <SliderControl class=CONTROL>
                    <SliderTrack class=TRACK>
                        <SliderIndicator class="bg-primary rounded-full" />
                        <SliderThumb aria_label=name value_text=gain_text_of class=THUMB>
                            <span class=VALUE_BUBBLE aria-hidden="true">
                                {gain_label}
                            </span>
                        </SliderThumb>
                    </SliderTrack>
                </SliderControl>
            </SliderPrimitive>
            <span class="text-muted-foreground text-xs tabular-nums" aria-hidden="true">
                {frequency}
            </span>
        </div>
    }
}

/// A five band equalizer of vertical sliders.
#[component]
pub fn Slider27() -> impl IntoView {
    let bands = move || {
        let bands = BANDS
            .iter()
            .map(|band| view! { <EqualizerBand band=band /> });
        bands.collect_view()
    };
    view! {
        <fieldset class="flex w-full max-w-xs flex-col px-2">
            <legend class="mb-4 text-[13px] font-medium">"Equalizer"</legend>
            <div class="flex h-48 justify-center gap-8">{bands}</div>
        </fieldset>
    }
}
