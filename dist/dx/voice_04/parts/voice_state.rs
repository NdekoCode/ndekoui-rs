#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum VoiceState {
    #[default]
    Idle,
    Listening,
    Thinking,
    Speaking,
}

pub const VOICE_STATES: [VoiceState; 4] = [
    VoiceState::Idle,
    VoiceState::Listening,
    VoiceState::Thinking,
    VoiceState::Speaking,
];

pub fn voice_state_word_of(state: VoiceState) -> &'static str {
    match state {
        VoiceState::Idle => "Idle",
        VoiceState::Listening => "Listening",
        VoiceState::Thinking => "Thinking",
        VoiceState::Speaking => "Speaking",
    }
}

pub fn voice_state_labels() -> Vec<String> {
    let words = VOICE_STATES.map(voice_state_word_of);
    words.map(str::to_string).to_vec()
}

pub fn voice_state_key_of(state: VoiceState) -> &'static str {
    match state {
        VoiceState::Idle => "idle",
        VoiceState::Listening => "listening",
        VoiceState::Thinking => "thinking",
        VoiceState::Speaking => "speaking",
    }
}

pub const VOICE_STATE_JS: &str = r#"
const VOICE_STATES = ["idle", "listening", "thinking", "speaking"];
function oneHotOf(state) {
  return {
    idle: Number(state === "idle"),
    listening: Number(state === "listening"),
    thinking: Number(state === "thinking"),
    speaking: Number(state === "speaking"),
  };
}
function easeWeights(weights, target, amount) {
  for (const state of VOICE_STATES) {
    const gap = target[state] - weights[state];
    weights[state] += gap * amount;
  }
}
function blendOf(values, weights) {
  let total = 0;
  for (const state of VOICE_STATES) {
    total += values[state] * weights[state];
  }
  return total;
}
"#;
