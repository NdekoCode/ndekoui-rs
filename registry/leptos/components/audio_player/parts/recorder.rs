use super::web_audio::{call, construct, field_of, set_field, settled};
use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos::wasm_bindgen::JsValue;
use leptos::wasm_bindgen::closure::Closure;
use leptos::web_sys::js_sys::{Array, Object, Uint8Array};
use std::slice::from_ref;

const SAMPLE_COUNT: u32 = 512;

const LOUDNESS: f64 = 3.4;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MicState {
    #[default]
    Off,
    Asking,
    On,
    Blocked,
}

struct Session {
    stream: JsValue,
    context: JsValue,
    analyser: JsValue,
    samples: Uint8Array,
    recorder: JsValue,
    _hear: Closure<dyn FnMut(JsValue)>,
}

impl Session {
    fn level(&self) -> f64 {
        let samples = JsValue::from(self.samples.clone());
        let _ = call(&self.analyser, "getByteTimeDomainData", &[samples]);
        let samples = self.samples.to_vec();
        let mut sum = 0.0;
        for sample in &samples {
            let centred = (f64::from(*sample) - 128.0) / 128.0;
            sum += centred * centred;
        }
        let mean = sum / samples.len() as f64;
        let level = mean.sqrt() * LOUDNESS;
        level.min(1.0)
    }

    fn close(&self) {
        stop_tracks(&self.stream);
        let _ = call(&self.context, "close", &[]);
    }
}

fn stop_tracks(stream: &JsValue) {
    let Ok(tracks) = call(stream, "getTracks", &[]) else {
        return;
    };
    for track in Array::from(&tracks).iter() {
        let _ = call(&track, "stop", &[]);
    }
}

fn address_of(event: &JsValue) -> Result<String, JsValue> {
    let sound = field_of(event, "data")?;
    let maker = field_of(&window(), "URL")?;
    let address = call(&maker, "createObjectURL", &[sound])?;
    address.as_string().ok_or(JsValue::NULL)
}

fn forget(address: &str) {
    if let Ok(maker) = field_of(&window(), "URL") {
        let _ = call(&maker, "revokeObjectURL", &[JsValue::from_str(address)]);
    }
}

async fn ask_for_stream() -> Result<JsValue, JsValue> {
    let navigator = window().navigator();
    let devices = field_of(&navigator, "mediaDevices")?;
    let wanted = Object::new();
    set_field(&wanted, "audio", &JsValue::TRUE)?;
    let asked = call(&devices, "getUserMedia", &[wanted.into()])?;
    settled(asked).await
}

#[derive(Clone, Copy)]
pub struct Recorder {
    pub state: RwSignal<MicState>,
    pub recording: RwSignal<Option<String>>,
    session: StoredValue<Option<Session>, LocalStorage>,
    attempt: StoredValue<u32>,
}

impl Recorder {
    pub fn start(self) {
        self.discard();
        let token = self.attempt.get_value();
        self.state.set(MicState::Asking);
        spawn_local(async move {
            let stream = ask_for_stream().await;
            let is_current = self.attempt.try_get_value() == Some(token);
            if !is_current {
                if let Ok(stream) = stream {
                    stop_tracks(&stream);
                }
                return;
            }
            let Ok(stream) = stream else {
                self.state.set(MicState::Blocked);
                return;
            };
            let Ok(session) = self.open(&stream) else {
                stop_tracks(&stream);
                self.state.set(MicState::Blocked);
                return;
            };
            self.session.set_value(Some(session));
            self.state.set(MicState::On);
        });
    }

    fn open(self, stream: &JsValue) -> Result<Session, JsValue> {
        let recorder = construct("MediaRecorder", from_ref(stream))?;
        let context = construct("AudioContext", &[])?;
        let source = call(&context, "createMediaStreamSource", from_ref(stream))?;
        let analyser = call(&context, "createAnalyser", &[])?;
        set_field(&analyser, "fftSize", &JsValue::from(SAMPLE_COUNT))?;
        call(&source, "connect", from_ref(&analyser))?;
        let hear = Closure::<dyn FnMut(JsValue)>::new(move |event: JsValue| {
            let address = address_of(&event).ok();
            self.release();
            self.recording.set(address);
        });
        set_field(&recorder, "ondataavailable", hear.as_ref())?;
        call(&recorder, "start", &[])?;
        Ok(Session {
            stream: stream.clone(),
            context,
            analyser,
            samples: Uint8Array::new_with_length(SAMPLE_COUNT),
            recorder,
            _hear: hear,
        })
    }

    fn order(self, method: &str) {
        self.session.with_value(|session| {
            if let Some(session) = session {
                let _ = call(&session.recorder, method, &[]);
            }
        });
    }

    pub fn pause(self) {
        self.order("pause");
    }

    pub fn resume(self) {
        self.order("resume");
    }

    pub fn finish(self) {
        self.order("stop");
    }

    pub fn level(self) -> f64 {
        let level = self
            .session
            .with_value(|session| session.as_ref().map(Session::level));
        level.unwrap_or_default()
    }

    // NOTE: the closure of the session may be the one that runs, so the session is
    // dropped after it.
    fn release(self) {
        let session = self.session.try_update_value(Option::take).flatten();
        let Some(session) = session else {
            return;
        };
        session.close();
        self.state.try_set(MicState::Off);
        spawn_local(async move { drop(session) });
    }

    pub fn discard(self) {
        self.attempt.try_update_value(|attempt| *attempt += 1);
        self.release();
        let address = self.recording.try_get_untracked().flatten();
        if let Some(address) = address {
            forget(&address);
            self.recording.try_set(None);
        }
    }
}

pub fn use_recorder() -> Recorder {
    let recorder = Recorder {
        state: RwSignal::new(MicState::Off),
        recording: RwSignal::new(None),
        session: StoredValue::new_local(None),
        attempt: StoredValue::new(0),
    };
    on_cleanup(move || recorder.discard());
    recorder
}
