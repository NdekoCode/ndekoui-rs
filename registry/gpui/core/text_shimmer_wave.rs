use ndekoui_gpui::frames::use_running_time;
use ndekoui_gpui::letters::{LetterMove, LetterPart, Letters, letter_parts};
use ndekoui_gpui::look::color_var;
use ndekoui_gpui::motion::{Course, EASE_IN_OUT, Transition};
use ndekoui_gpui::prelude::*;

const REST_PER_LETTER: f64 = 0.05;

const MILLISECONDS_PER_SECOND: f64 = 1000.0;

/// How far the eye is from the letters, in pixels.
const PERSPECTIVE: f64 = 500.0;

#[derive(Clone, Copy)]
struct Wave {
    duration: f64,
    spread: f64,
    transition: Transition,
    count: usize,
}

impl Wave {
    /// How high the letter is on the wave: 0 at rest, 1 at the top.
    fn height_of(&self, index: usize, elapsed: f64) -> f64 {
        let letter_count = self.count as f64;
        let moving_ms = self.transition.milliseconds();
        let resting = letter_count * REST_PER_LETTER / self.spread;
        let turn_ms = moving_ms + resting * MILLISECONDS_PER_SECOND;
        let delay = index as f64 * self.duration / self.spread / letter_count;
        let since_start = elapsed - delay * MILLISECONDS_PER_SECOND;
        if since_start < 0.0 {
            return 0.0;
        }
        let in_turn = since_start % turn_ms;
        let halves = in_turn / moving_ms * 2.0;
        let course = Course::new(&self.transition);
        let is_rising = halves < 1.0;
        if is_rising {
            return course.share(halves * moving_ms);
        }
        let falling = (halves - 1.0).min(1.0);
        1.0 - course.share(falling * moving_ms)
    }
}

pub struct TextShimmerWave {
    key: Key,
    text: SharedString,
    look: Look,
    duration: f64,
    z_distance: f64,
    x_distance: f64,
    y_distance: f64,
    spread: f64,
    scale_distance: f64,
    rotate_y_distance: f64,
    transition: Option<Transition>,
}

component!(TextShimmerWave);
ndekoui_gpui::default_new!(TextShimmerWave);

impl TextShimmerWave {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            text: SharedString::default(),
            look: Look::new(),
            duration: 1.0,
            z_distance: 10.0,
            x_distance: 2.0,
            y_distance: -2.0,
            spread: 1.0,
            scale_distance: 1.1,
            rotate_y_distance: 10.0,
            transition: None,
        }
    }

    pub fn text(mut self, text: impl Into<SharedString>) -> Self {
        self.text = text.into();
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }

    pub fn duration(mut self, duration: f64) -> Self {
        self.duration = duration;
        self
    }

    pub fn z_distance(mut self, z_distance: f64) -> Self {
        self.z_distance = z_distance;
        self
    }

    pub fn x_distance(mut self, x_distance: f64) -> Self {
        self.x_distance = x_distance;
        self
    }

    pub fn y_distance(mut self, y_distance: f64) -> Self {
        self.y_distance = y_distance;
        self
    }

    pub fn spread(mut self, spread: f64) -> Self {
        self.spread = spread;
        self
    }

    pub fn scale_distance(mut self, scale_distance: f64) -> Self {
        self.scale_distance = scale_distance;
        self
    }

    pub fn rotate_y_distance(mut self, rotate_y_distance: f64) -> Self {
        self.rotate_y_distance = rotate_y_distance;
        self
    }

    pub fn transition(mut self, transition: Transition) -> Self {
        self.transition = Some(transition);
        self
    }

    /// The letter at the top of the wave.
    fn peak(&self) -> LetterMove {
        let nearer = PERSPECTIVE / (PERSPECTIVE - self.z_distance);
        let scale = self.scale_distance * nearer;
        let width = scale * self.rotate_y_distance.to_radians().cos();
        LetterMove {
            x: self.x_distance as f32,
            y: self.y_distance as f32,
            scale_x: width as f32,
            scale_y: scale as f32,
            ..LetterMove::REST
        }
    }
}

impl RenderOnce for TextShimmerWave {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let should_reduce_motion = prefers_reduced_motion(cx);
        let elapsed = use_running_time(window, cx, true);
        let peak = self.peak();
        let default_transition = Transition::tween(self.duration, EASE_IN_OUT);
        let wave = Wave {
            duration: self.duration,
            spread: self.spread,
            transition: self.transition.unwrap_or(default_transition),
            count: self.text.chars().count(),
        };
        let base = theme().muted_foreground;
        let light = theme().foreground;
        let draw = move |part: LetterPart| {
            let height = wave.height_of(part.index, elapsed) as f32;
            let base = color_var("base-color", base);
            let light = color_var("base-gradient-color", light);
            let color = base.blend(light.opacity(height));
            let mut moved = LetterMove::REST;
            if !should_reduce_motion {
                moved = LetterMove::REST.toward(&peak, height);
            }
            moved.color = Some(color);
            moved
        };
        let parts = letter_parts(&self.text);
        let look = Look::new().relative().w_fit();
        div()
            .look(cn([look, self.look]))
            .child(Letters::new(self.text, parts, draw))
    }
}
