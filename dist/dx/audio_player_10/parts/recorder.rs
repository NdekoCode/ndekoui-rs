use dioxus::document::{Eval, EvalError};
use dioxus::prelude::*;

const RECORDER: &str = r#"
const SAMPLE_COUNT = 512;
const LOUDNESS = 3.4;
const LEVEL_EVERY = 100;
let session = null;
let address = "";
let attempt = 0;
const tell = (name, level = 0, sound = "") => dioxus.send([name, level, sound]);
const stopTracks = (stream) => {
  for (const track of stream.getTracks()) {
    track.stop();
  }
};
const levelOf = ({ analyser, samples }) => {
  analyser.getByteTimeDomainData(samples);
  let sum = 0;
  for (const sample of samples) {
    const centred = (sample - 128) / 128;
    sum += centred * centred;
  }
  const mean = sum / samples.length;
  return Math.min(1, Math.sqrt(mean) * LOUDNESS);
};
const release = () => {
  if (!session) {
    return;
  }
  clearInterval(session.timer);
  stopTracks(session.stream);
  void session.context.close();
  session = null;
};
const discard = () => {
  attempt += 1;
  release();
  if (address) {
    URL.revokeObjectURL(address);
    address = "";
  }
};
const open = (stream) => {
  const recorder = new MediaRecorder(stream);
  const context = new AudioContext();
  const analyser = context.createAnalyser();
  analyser.fftSize = SAMPLE_COUNT;
  context.createMediaStreamSource(stream).connect(analyser);
  const samples = new Uint8Array(SAMPLE_COUNT);
  recorder.ondataavailable = (event) => {
    const isDiscarded = session?.recorder !== recorder;
    if (isDiscarded) {
      return;
    }
    release();
    address = URL.createObjectURL(event.data);
    tell("ready", 0, address);
  };
  recorder.start();
  session = { stream, context, analyser, samples, recorder };
  session.timer = setInterval(() => tell("level", levelOf(session)), LEVEL_EVERY);
};
const start = async () => {
  discard();
  const token = attempt;
  tell("asking");
  let stream = null;
  try {
    stream = await navigator.mediaDevices.getUserMedia({ audio: true });
    if (token !== attempt) {
      stopTracks(stream);
      return;
    }
    open(stream);
    tell("on");
  } catch {
    if (stream) {
      stopTracks(stream);
    }
    if (token === attempt) {
      tell("blocked");
    }
  }
};
const COMMANDS = {
  start: () => void start(),
  pause: () => session?.recorder.pause(),
  resume: () => session?.recorder.resume(),
  finish: () => session?.recorder.stop(),
  discard,
};
for (;;) {
  const name = await dioxus.recv();
  if (name === "close") {
    break;
  }
  COMMANDS[name]?.();
}
discard();
"#;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MicState {
    #[default]
    Off,
    Asking,
    On,
    Blocked,
}

type News = (String, f64, String);

#[derive(Clone, Copy, PartialEq)]
pub struct Recorder {
    pub state: Signal<MicState>,
    pub recording: Signal<Option<String>>,
    level: Signal<f64>,
    script: Signal<Option<Eval>>,
}

impl Recorder {
    fn tell(self, command: &'static str) {
        let script = *self.script.peek();
        if let Some(script) = script {
            let _ = script.send(command);
        }
    }

    pub fn start(self) {
        let mut recording = self.recording;
        recording.set(None);
        self.tell("start");
    }

    pub fn pause(self) {
        self.tell("pause");
    }

    pub fn resume(self) {
        self.tell("resume");
    }

    pub fn finish(self) {
        self.tell("finish");
    }

    pub fn level(self) -> f64 {
        *self.level.peek()
    }

    pub fn discard(self) {
        let mut state = self.state;
        let mut recording = self.recording;
        self.tell("discard");
        state.set(MicState::Off);
        recording.set(None);
    }

    fn apply(self, news: News) {
        let (name, loudness, address) = news;
        let mut state = self.state;
        let mut level = self.level;
        let mut recording = self.recording;
        match name.as_str() {
            "asking" => state.set(MicState::Asking),
            "on" => state.set(MicState::On),
            "blocked" => state.set(MicState::Blocked),
            "level" => level.set(loudness),
            "ready" => {
                state.set(MicState::Off);
                recording.set(Some(address));
            }
            _ => {}
        }
    }
}

async fn listen(recorder: Recorder, mut script: Eval) {
    loop {
        let received = script.recv::<News>().await;
        match received {
            Ok(news) => recorder.apply(news),
            Err(EvalError::Finished | EvalError::Unsupported) => return,
            Err(_) => continue,
        }
    }
}

pub fn use_recorder() -> Recorder {
    let recorder = Recorder {
        state: use_signal(MicState::default),
        recording: use_signal(|| None),
        level: use_signal(|| 0.0),
        script: use_signal(|| None),
    };
    use_effect(move || {
        let opened = document::eval(RECORDER);
        let mut script = recorder.script;
        script.set(Some(opened));
        spawn(listen(recorder, opened));
    });
    use_drop(move || recorder.tell("close"));
    recorder
}
