use crate::components::ui::audio_player::MediaPlayer;
use dioxus::document::Eval;
use dioxus::prelude::*;
use ndekoui_dioxus::use_id;

const FILTERS: &str = r#"
const SMOOTHING_S = 0.03;
const BAND_WIDTH = 0.9;
const FREQUENCIES = __FREQUENCIES__;
const last = FREQUENCIES.length - 1;
let gains = FREQUENCIES.map(() => 0);
let board = null;
const kindOf = (index) => {
  if (index === 0) {
    return "lowshelf";
  }
  if (index === last) {
    return "highshelf";
  }
  return "peaking";
};
const build = (media) => {
  const context = new AudioContext();
  const source = context.createMediaElementSource(media);
  const preamp = context.createGain();
  source.connect(preamp);
  let previous = preamp;
  const filters = FREQUENCIES.map((frequency, index) => {
    const filter = context.createBiquadFilter();
    filter.type = kindOf(index);
    filter.frequency.value = frequency;
    filter.Q.value = BAND_WIDTH;
    previous.connect(filter);
    previous = filter;
    return filter;
  });
  previous.connect(context.destination);
  void context.resume();
  return { context, preamp, filters };
};
const slide = (param, value) => {
  param.setTargetAtTime(value, board.context.currentTime, SMOOTHING_S);
};
const tune = () => {
  if (!board) {
    return;
  }
  const highest = Math.max(0, ...gains);
  slide(board.preamp.gain, 10 ** (-highest / 20));
  board.filters.forEach((filter, index) => slide(filter.gain, gains[index]));
};
for (;;) {
  const [name, values] = await dioxus.recv();
  if (name === "close") {
    break;
  }
  if (name === "gains") {
    gains = values;
  }
  const media = document.querySelector(`[data-equaliser="__MARK__"] audio`);
  if (name === "play" && media && !board) {
    board = build(media);
  }
  tune();
}
void board?.context.close();
"#;

fn tell(filters: Signal<Option<Eval>>, command: &'static str, values: Vec<f64>) {
    let filters = *filters.read();
    if let Some(filters) = filters {
        let _ = filters.send((command, values));
    }
}

pub fn use_equaliser(
    player: MediaPlayer,
    frequencies: &'static [f64],
    gains: Memo<Vec<f64>>,
) -> String {
    let mark = use_id();
    let mut filters = use_signal(|| None::<Eval>);
    let script = FILTERS
        .replace("__MARK__", &mark)
        .replace("__FREQUENCIES__", &format!("{frequencies:?}"));
    use_effect(move || filters.set(Some(document::eval(&script))));
    use_effect(move || tell(filters, "gains", gains()));
    // NOTE: the browser only lets sound through after a press, so the filters wait.
    use_effect(move || {
        if player.is_playing() {
            tell(filters, "play", Vec::new());
        }
    });
    use_drop(move || {
        let opened = *filters.peek();
        if let Some(opened) = opened {
            let _ = opened.send(("close", Vec::<f64>::new()));
        }
    });
    mark
}
