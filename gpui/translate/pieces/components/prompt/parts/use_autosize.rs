/// A field as tall as its text, up to a height.
#[derive(Clone, Copy, PartialEq)]
pub struct Autosize {
    number: u64,
    max_height: f64,
}

impl Autosize {
    pub fn data_name(&self) -> String {
        format!("autosize={}", self.number)
    }

    pub fn grows_to(&self) -> f64 {
        self.max_height
    }

    pub fn selector(&self) -> String {
        format!("[data-autosize=\"{}\"]", self.number)
    }
}

#[track_caller]
pub fn use_autosize(window: &mut Window, cx: &mut App, _value: &str, max_height: f64) -> Autosize {
    let number = use_hook(window, cx, next_field_number);
    Autosize { number, max_height }
}
