use super::data::DOCKS;

const CLOSEST: f64 = 3.0;

const WIDEST: f64 = 1.0;

const ZOOM_STEP: f64 = 0.5;

const NUDGE: f64 = 10.0;

const UNITS_PER_PIXEL: f64 = 0.12;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Dock {
    pub id: u32,
    pub name: &'static str,
    pub street: &'static str,
    pub x: f64,
    pub y: f64,
    pub bikes: u32,
    pub slots: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Need {
    All,
    Bikes,
    Slots,
}

pub const NEEDS: [Need; 3] = [Need::All, Need::Bikes, Need::Slots];

impl Need {
    pub fn label(self) -> &'static str {
        match self {
            Self::All => "All",
            Self::Bikes => "Take",
            Self::Slots => "Return",
        }
    }

    pub fn named(label: &str) -> Self {
        let mut needs = NEEDS.into_iter();
        let found = needs.find(|need| need.label() == label);
        found.unwrap_or(Self::All)
    }

    fn keeps(self, dock: &Dock) -> bool {
        match self {
            Self::All => true,
            Self::Bikes => dock.bikes > 0,
            Self::Slots => dock.slots > 0,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Camera {
    x: f64,
    y: f64,
    zoom: f64,
}

const HOME: Camera = Camera {
    x: 80.0,
    y: 50.0,
    zoom: WIDEST,
};

impl Camera {
    /// How far the map is moved and how much larger it is drawn: left, top, zoom.
    pub fn view(self) -> (f64, f64, f64) {
        let left = 80.0 - self.x * self.zoom;
        let top = 50.0 - self.y * self.zoom;
        (left, top, self.zoom)
    }

    pub fn is_closest(self) -> bool {
        self.zoom >= CLOSEST
    }

    pub fn is_widest(self) -> bool {
        self.zoom <= WIDEST
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct City {
    docks: Vec<Dock>,
    pub need: Need,
    pub query: String,
    pub selected: Option<u32>,
    pub held: Option<u32>,
    pub camera: Camera,
    grip: Option<(f64, f64)>,
    pub spoken: String,
}

impl City {
    pub fn new() -> Self {
        Self {
            docks: DOCKS.to_vec(),
            need: Need::All,
            query: String::new(),
            selected: Some(1),
            held: None,
            camera: HOME,
            grip: None,
            spoken: String::new(),
        }
    }

    pub fn shown(&self) -> Vec<Dock> {
        let wanted = self.query.trim().to_lowercase();
        let docks = self.docks.iter().copied();
        let shown = docks.filter(|dock| {
            let has_name = dock.name.to_lowercase().contains(&wanted);
            has_name && self.need.keeps(dock)
        });
        shown.collect()
    }

    fn dock(&self, id: u32) -> Option<Dock> {
        let mut docks = self.docks.iter().copied();
        docks.find(|dock| dock.id == id)
    }

    pub fn selected_dock(&self) -> Option<Dock> {
        self.dock(self.selected?)
    }

    pub fn held_dock(&self) -> Option<Dock> {
        self.dock(self.held?)
    }

    pub fn select(&mut self, id: u32) {
        let Some(dock) = self.dock(id) else {
            return;
        };
        self.selected = Some(id);
        self.camera.x = dock.x;
        self.camera.y = dock.y;
        self.camera.zoom = self.camera.zoom.max(1.5);
    }

    fn change_bikes(&mut self, id: u32, change: i32) {
        let mut docks = self.docks.iter_mut();
        if let Some(dock) = docks.find(|dock| dock.id == id) {
            dock.bikes = dock.bikes.saturating_add_signed(change);
        }
    }

    pub fn hold(&mut self, id: u32) {
        self.let_go();
        self.change_bikes(id, -1);
        self.held = Some(id);
        if let Some(dock) = self.dock(id) {
            self.spoken = format!("One bike held at {} for 10 minutes", dock.name);
        }
    }

    pub fn let_go(&mut self) {
        let Some(id) = self.held.take() else {
            return;
        };
        self.change_bikes(id, 1);
        self.spoken = "The bike is free again".to_string();
    }

    pub fn zoom_in(&mut self) {
        self.camera.zoom = (self.camera.zoom + ZOOM_STEP).min(CLOSEST);
    }

    pub fn zoom_out(&mut self) {
        self.camera.zoom = (self.camera.zoom - ZOOM_STEP).max(WIDEST);
    }

    pub fn see_all(&mut self) {
        self.camera = HOME;
    }

    fn pan(&mut self, x: f64, y: f64) {
        self.camera.x = (self.camera.x + x).clamp(0.0, 160.0);
        self.camera.y = (self.camera.y + y).clamp(0.0, 100.0);
    }

    pub fn press_key(&mut self, key: &str) -> bool {
        match key {
            "ArrowLeft" => self.pan(-NUDGE, 0.0),
            "ArrowRight" => self.pan(NUDGE, 0.0),
            "ArrowUp" => self.pan(0.0, -NUDGE),
            "ArrowDown" => self.pan(0.0, NUDGE),
            "+" | "=" => self.zoom_in(),
            "-" => self.zoom_out(),
            "0" => self.see_all(),
            _ => return false,
        }
        true
    }

    pub fn is_dragging(&self) -> bool {
        self.grip.is_some()
    }

    pub fn grab(&mut self, x: f64, y: f64) {
        self.grip = Some((x, y));
    }

    pub fn drag(&mut self, x: f64, y: f64) {
        let Some((from_x, from_y)) = self.grip else {
            return;
        };
        let units = UNITS_PER_PIXEL / self.camera.zoom;
        let across = (from_x - x) * units;
        let down = (from_y - y) * units;
        self.pan(across, down);
        self.grip = Some((x, y));
    }

    pub fn release(&mut self) {
        self.grip = None;
    }
}

pub fn supply_text_of(dock: &Dock) -> String {
    format!(
        "{}, {}",
        bikes_text_of(dock.bikes),
        slots_text_of(dock.slots)
    )
}

fn bikes_text_of(count: u32) -> String {
    if count == 1 {
        return "1 bike".to_string();
    }
    format!("{count} bikes")
}

fn slots_text_of(count: u32) -> String {
    if count == 1 {
        return "1 free slot".to_string();
    }
    format!("{count} free slots")
}
