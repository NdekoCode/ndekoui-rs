use super::web_audio::{call, construct, field_of, set_field};
use crate::components::ui::audio_player::MediaPlayer;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsValue;
use std::slice::from_ref;

const SMOOTHING_S: f64 = 0.03;

const BAND_WIDTH: f64 = 0.9;

struct Board {
    context: JsValue,
    preamp: JsValue,
    filters: Vec<JsValue>,
}

fn filter_kind_of(index: usize, count: usize) -> &'static str {
    let last = count - 1;
    if index == 0 {
        return "lowshelf";
    }
    if index == last {
        return "highshelf";
    }
    "peaking"
}

fn set_param(node: &JsValue, name: &str, value: f64) -> Result<(), JsValue> {
    let param = field_of(node, name)?;
    set_field(&param, "value", &JsValue::from_f64(value))
}

fn slide_param(context: &JsValue, node: &JsValue, value: f64) -> Result<(), JsValue> {
    let param = field_of(node, "gain")?;
    let now = field_of(context, "currentTime")?;
    let value = JsValue::from_f64(value);
    let smoothing = JsValue::from_f64(SMOOTHING_S);
    call(&param, "setTargetAtTime", &[value, now, smoothing])?;
    Ok(())
}

// NOTE: the boosts would distort a loud song, so the whole sound goes down first.
fn preamp_of(gains: &[f64]) -> f64 {
    let highest = gains.iter().copied().fold(0.0, f64::max);
    10.0_f64.powf(-highest / 20.0)
}

impl Board {
    fn build(media: &JsValue, frequencies: &[f64]) -> Result<Self, JsValue> {
        let context = construct("AudioContext", &[])?;
        let source = call(&context, "createMediaElementSource", from_ref(media))?;
        let preamp = call(&context, "createGain", &[])?;
        call(&source, "connect", from_ref(&preamp))?;
        let mut previous = preamp.clone();
        let mut filters = Vec::new();
        for (index, frequency) in frequencies.iter().enumerate() {
            let filter = call(&context, "createBiquadFilter", &[])?;
            let kind = filter_kind_of(index, frequencies.len());
            set_field(&filter, "type", &JsValue::from_str(kind))?;
            set_param(&filter, "frequency", *frequency)?;
            set_param(&filter, "Q", BAND_WIDTH)?;
            call(&previous, "connect", from_ref(&filter))?;
            previous = filter.clone();
            filters.push(filter);
        }
        let speakers = field_of(&context, "destination")?;
        call(&previous, "connect", &[speakers])?;
        call(&context, "resume", &[])?;
        Ok(Self {
            context,
            preamp,
            filters,
        })
    }

    fn tune(&self, gains: &[f64]) {
        let _ = slide_param(&self.context, &self.preamp, preamp_of(gains));
        for (filter, gain) in self.filters.iter().zip(gains) {
            let _ = slide_param(&self.context, filter, *gain);
        }
    }

    fn close(&self) {
        let _ = call(&self.context, "close", &[]);
    }
}

pub fn use_equaliser(player: MediaPlayer, frequencies: &'static [f64], gains: Signal<Vec<f64>>) {
    let board = StoredValue::new_local(None::<Board>);
    // NOTE: the browser only lets sound through after a press, so the filters wait.
    Effect::new(move |_| {
        let is_playing = player.is_playing();
        let is_built = board.with_value(Option::is_some);
        let should_build = is_playing && !is_built;
        if !should_build {
            return;
        }
        let Some(media) = player.media() else {
            return;
        };
        let Ok(built) = Board::build(&media, frequencies) else {
            return;
        };
        gains.with_untracked(|gains| built.tune(gains));
        board.set_value(Some(built));
    });
    Effect::new(move |_| {
        let gains = gains.get();
        board.with_value(|board| {
            if let Some(board) = board {
                board.tune(&gains);
            }
        });
    });
    on_cleanup(move || {
        let built = board.try_update_value(Option::take).flatten();
        if let Some(built) = built {
            built.close();
        }
    });
}
