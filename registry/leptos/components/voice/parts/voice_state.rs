/// What a voice agent is doing.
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

/// The words of every state, so a roll keeps the width of the longest.
pub fn voice_state_labels() -> Vec<String> {
    let words = VOICE_STATES.map(voice_state_word_of);
    words.map(str::to_string).to_vec()
}

/// A number for each state.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct StateTable {
    pub idle: f64,
    pub listening: f64,
    pub thinking: f64,
    pub speaking: f64,
}

impl StateTable {
    fn value_of(&self, state: VoiceState) -> f64 {
        match state {
            VoiceState::Idle => self.idle,
            VoiceState::Listening => self.listening,
            VoiceState::Thinking => self.thinking,
            VoiceState::Speaking => self.speaking,
        }
    }

    fn slot_of(&mut self, state: VoiceState) -> &mut f64 {
        match state {
            VoiceState::Idle => &mut self.idle,
            VoiceState::Listening => &mut self.listening,
            VoiceState::Thinking => &mut self.thinking,
            VoiceState::Speaking => &mut self.speaking,
        }
    }
}

fn weight_of(is_state: bool) -> f64 {
    if is_state {
        return 1.0;
    }
    0.0
}

pub fn one_hot_of(state: VoiceState) -> StateTable {
    StateTable {
        idle: weight_of(state == VoiceState::Idle),
        listening: weight_of(state == VoiceState::Listening),
        thinking: weight_of(state == VoiceState::Thinking),
        speaking: weight_of(state == VoiceState::Speaking),
    }
}

pub fn ease_weights(weights: &mut StateTable, target: &StateTable, amount: f64) {
    for state in VOICE_STATES {
        let gap = target.value_of(state) - weights.value_of(state);
        *weights.slot_of(state) += gap * amount;
    }
}

pub fn blend_of(values: &StateTable, weights: &StateTable) -> f64 {
    let mut total = 0.0;
    for state in VOICE_STATES {
        total += values.value_of(state) * weights.value_of(state);
    }
    total
}
