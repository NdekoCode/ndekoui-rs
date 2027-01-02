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

/// How much of each state shows, from 0 to 1. A change of state glides from one to the other.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StateWeights {
    pub idle: f64,
    pub listening: f64,
    pub thinking: f64,
    pub speaking: f64,
}

fn eased(from: f64, to: f64, amount: f64) -> f64 {
    let gap = to - from;
    from + gap * amount
}

impl StateWeights {
    const NONE: Self = Self {
        idle: 0.0,
        listening: 0.0,
        thinking: 0.0,
        speaking: 0.0,
    };

    pub const fn only(state: VoiceState) -> Self {
        let mut weights = Self::NONE;
        match state {
            VoiceState::Idle => weights.idle = 1.0,
            VoiceState::Listening => weights.listening = 1.0,
            VoiceState::Thinking => weights.thinking = 1.0,
            VoiceState::Speaking => weights.speaking = 1.0,
        }
        weights
    }

    pub fn ease_to(&mut self, state: VoiceState, amount: f64) {
        let target = Self::only(state);
        self.idle = eased(self.idle, target.idle, amount);
        self.listening = eased(self.listening, target.listening, amount);
        self.thinking = eased(self.thinking, target.thinking, amount);
        self.speaking = eased(self.speaking, target.speaking, amount);
    }

    /// A value given for each state, mixed by the weights.
    pub fn blend(&self, values: Self) -> f64 {
        let idle = values.idle * self.idle;
        let listening = values.listening * self.listening;
        let thinking = values.thinking * self.thinking;
        let speaking = values.speaking * self.speaking;
        idle + listening + thinking + speaking
    }
}
