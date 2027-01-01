use gpui::Bounds;
use ndekoui_gpui::frames::use_running_time;
use ndekoui_gpui::prelude::*;

#[allow(dead_code, reason = "an app slides its track one way or the other")]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum InfiniteSliderDirection {
    #[default]
    Horizontal,
    Vertical,
}

const DEFAULT_GAP: f64 = 16.0;

const DEFAULT_SPEED: f64 = 100.0;

const MILLISECONDS_PER_SECOND: f64 = 1000.0;

/// Where an item stands along the track before it moves.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Place {
    start: f32,
    length: f32,
}

#[derive(Clone, Debug, Default, PartialEq)]
struct Track {
    items: Vec<Place>,
    /// How far each item was drawn from its place.
    shifts: Vec<f32>,
    frame_length: f32,
    elapsed: f64,
    travelled: f64,
}

impl Track {
    /// The items follow one another, then come again: one turn is their length and a last gap. When they
    /// are too few to fill the frame, the turn grows so that none of them appears in the middle of it.
    fn turn_length(&self, gap: f32) -> f32 {
        let mut end = 0.0_f32;
        let mut longest = 0.0_f32;
        for item in &self.items {
            end = end.max(item.start + item.length);
            longest = longest.max(item.length);
        }
        let turn = end + gap;
        turn.max(self.frame_length + longest)
    }

    fn move_on(&mut self, elapsed: f64, speed: f64) {
        let seconds = (elapsed - self.elapsed) / MILLISECONDS_PER_SECOND;
        self.elapsed = elapsed;
        self.travelled += seconds * speed.max(0.0);
    }

    /// An item that has left on one side comes back on the other one.
    fn place_items(&mut self, gap: f32, is_reversed: bool) {
        let turn = self.turn_length(gap);
        let mut travelled = self.travelled as f32;
        if is_reversed {
            travelled = -travelled;
        }
        self.shifts.clear();
        for item in &self.items {
            let end = item.start - travelled + item.length;
            let wrapped_end = end.rem_euclid(turn);
            let start = wrapped_end - item.length;
            self.shifts.push(start - item.start);
        }
    }

    fn shift_of(&self, index: usize) -> Pixels {
        let shift = self.shifts.get(index).copied();
        px(shift.unwrap_or(0.0))
    }

    fn measure(&mut self, boxes: &[Bounds<Pixels>], origin: Pixels, is_horizontal: bool) -> bool {
        let mut items = Vec::new();
        for (index, item) in boxes.iter().enumerate() {
            let mut start = item.left();
            let mut length = item.size.width;
            if !is_horizontal {
                start = item.top();
                length = item.size.height;
            }
            let shift = self.shift_of(index);
            let place = Place {
                start: f32::from(start - origin - shift).round(),
                length: f32::from(length),
            };
            items.push(place);
        }
        let has_changed = items != self.items;
        self.items = items;
        has_changed
    }
}

pub struct InfiniteSlider {
    key: Key,
    gap: f64,
    speed: f64,
    speed_on_hover: Option<f64>,
    direction: InfiniteSliderDirection,
    reverse: bool,
    look: Look,
    children: Vec<AnyElement>,
}

component!(InfiniteSlider);
ndekoui_gpui::default_new!(InfiniteSlider);

impl InfiniteSlider {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            gap: DEFAULT_GAP,
            speed: DEFAULT_SPEED,
            speed_on_hover: None,
            direction: InfiniteSliderDirection::default(),
            reverse: false,
            look: Look::new(),
            children: Vec::new(),
        }
    }

    pub fn gap(mut self, gap: f64) -> Self {
        self.gap = gap;
        self
    }

    pub fn speed(mut self, speed: f64) -> Self {
        self.speed = speed;
        self
    }

    pub fn speed_on_hover(mut self, speed_on_hover: f64) -> Self {
        self.speed_on_hover = Some(speed_on_hover);
        self
    }

    pub fn direction(mut self, direction: InfiniteSliderDirection) -> Self {
        self.direction = direction;
        self
    }

    pub fn reverse(mut self, reverse: bool) -> Self {
        self.reverse = reverse;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl ParentElement for InfiniteSlider {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for InfiniteSlider {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let should_reduce_motion = use_prefers_reduced_motion(cx);
        let is_horizontal = self.direction == InfiniteSliderDirection::Horizontal;
        let is_hovered = use_signal(window, cx, || false);
        let fresh_focus = cx.focus_handle();
        let focus = use_hook(window, cx, || fresh_focus);
        let track = use_hook(window, cx, || CopyValue::new(Track::default()));
        let elapsed = use_running_time(window, cx, !should_reduce_motion);
        let is_attended = is_hovered.get() || focus.contains_focused(window, cx);
        let slowed = self.speed_on_hover.filter(|_| is_attended);
        let speed = slowed.unwrap_or(self.speed);
        let gap = self.gap as f32;
        track.with_mut(|track| {
            track.move_on(elapsed, speed);
            if should_reduce_motion {
                track.travelled = 0.0;
            }
            track.place_items(gap, self.reverse);
        });
        let mut items = Vec::new();
        for (index, child) in self.children.into_iter().enumerate() {
            let shift = track.with(|track| track.shift_of(index));
            let mut item = div().relative().flex_none().child(child);
            if is_horizontal {
                item = item.left(shift);
            } else {
                item = item.top(shift);
            }
            items.push(item);
        }
        let origin = use_hook(window, cx, || CopyValue::new(px(0.0)));
        let frame_probe = gpui::canvas(
            move |bounds, window, _| {
                let mut start = bounds.left();
                let mut length = bounds.size.width;
                if !is_horizontal {
                    start = bounds.top();
                    length = bounds.size.height;
                }
                origin.set(start);
                let length = f32::from(length);
                let is_same = track.peek().frame_length == length;
                if !is_same {
                    track.write().frame_length = length;
                    window.request_animation_frame();
                }
            },
            |_, (), _, _| {},
        );
        let measure = move |boxes: Vec<Bounds<Pixels>>, window: &mut Window, _: &mut App| {
            let start = *origin.peek();
            let has_changed = track.with_mut(|track| track.measure(&boxes, start, is_horizontal));
            if has_changed {
                window.request_animation_frame();
            }
        };
        let row = div()
            .flex()
            .when(!is_horizontal, |column| column.flex_col())
            .gap(px(gap))
            .on_children_prepainted(measure)
            .children(items);
        let look = Look::new().relative().overflow_hidden();
        div()
            .id("infinite-slider")
            .track_focus(&focus)
            .on_hover(move |is_over, _, _| is_hovered.set(*is_over))
            .look(cn([look, self.look]))
            .child(frame_probe.absolute().inset_0())
            .child(row)
    }
}
