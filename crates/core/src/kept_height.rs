#[derive(Clone, Copy, Debug, PartialEq)]
pub struct KeptHeight {
    measured_width: f64,
    tallest: f64,
}

impl KeptHeight {
    pub fn new(width: f64) -> Self {
        Self {
            measured_width: width,
            tallest: 0.0,
        }
    }

    pub fn read_width(&mut self, width: f64) -> bool {
        let has_new_width = width != self.measured_width;
        if !has_new_width {
            return false;
        }
        self.measured_width = width;
        self.tallest = 0.0;
        true
    }

    pub fn read_height(&mut self, height: f64) -> Option<f64> {
        let is_taller = height > self.tallest;
        if !is_taller {
            return None;
        }
        self.tallest = height;
        Some(height)
    }

    pub fn tallest(&self) -> f64 {
        self.tallest
    }
}

pub fn min_height_of(height: f64) -> String {
    format!("{height}px")
}
