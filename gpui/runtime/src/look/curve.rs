use ndekoui_core::motion::CubicBezier;

/// The pace of a transition. The named ones are the `--ease-*` of ndeko.css.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Curve {
    /// What Tailwind uses when nothing is said.
    #[default]
    Default,
    Linear,
    In,
    Out,
    InOut,
    Standard,
    OutQuint,
    OutStrong,
    InOutStrong,
    Drawer,
    Bezier(f32, f32, f32, f32),
}

impl Curve {
    fn bezier(self) -> CubicBezier {
        match self {
            Self::Default => CubicBezier::new(0.4, 0.0, 0.2, 1.0),
            Self::Linear => CubicBezier::new(0.0, 0.0, 1.0, 1.0),
            Self::In => CubicBezier::new(0.4, 0.0, 1.0, 1.0),
            Self::Out => CubicBezier::new(0.0, 0.0, 0.2, 1.0),
            Self::InOut => CubicBezier::new(0.4, 0.0, 0.2, 1.0),
            Self::Standard => CubicBezier::new(0.2, 0.0, 0.0, 1.0),
            Self::OutQuint => CubicBezier::new(0.22, 1.0, 0.36, 1.0),
            Self::OutStrong => CubicBezier::new(0.23, 1.0, 0.32, 1.0),
            Self::InOutStrong => CubicBezier::new(0.77, 0.0, 0.175, 1.0),
            Self::Drawer => CubicBezier::new(0.32, 0.72, 0.0, 1.0),
            Self::Bezier(x1, y1, x2, y2) => {
                CubicBezier::new(x1.into(), y1.into(), x2.into(), y2.into())
            }
        }
    }

    /// Where the movement is when `progress` of its time has passed, both from 0 to 1.
    pub fn ease(self, progress: f32) -> f32 {
        let is_over = progress >= 1.0;
        if is_over {
            return 1.0;
        }
        let is_waiting = progress <= 0.0;
        if is_waiting {
            return 0.0;
        }
        self.bezier().ease(progress.into()) as f32
    }
}

impl From<CubicBezier> for Curve {
    fn from(curve: CubicBezier) -> Self {
        let CubicBezier { x1, y1, x2, y2 } = curve;
        Self::Bezier(x1 as f32, y1 as f32, x2 as f32, y2 as f32)
    }
}

pub fn ease_out_strong() -> Curve {
    Curve::OutStrong
}

pub fn ease_in_out_strong() -> Curve {
    Curve::InOutStrong
}

pub fn ease_out_quint() -> Curve {
    Curve::OutQuint
}

pub fn ease_standard() -> Curve {
    Curve::Standard
}

pub fn ease_drawer() -> Curve {
    Curve::Drawer
}
