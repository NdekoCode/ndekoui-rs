use super::data::{DOCK, PLACES, starting_missions, starting_vehicles};
use super::route::{Point, length_of, line_of, metres_label_of, path_between, travel};

const DRAIN: f64 = 0.1;

const CHARGE: f64 = 0.6;

const LOW_BATTERY: f64 = 20.0;

const EMPTY_BATTERY: f64 = 8.0;

const READY_BATTERY: f64 = 25.0;

const FIRST_TICKS: usize = 8;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Carrier,
    Tug,
    Scout,
}

impl Kind {
    pub fn label(self) -> &'static str {
        match self {
            Self::Carrier => "Carrier",
            Self::Tug => "Tug",
            Self::Scout => "Scout",
        }
    }

    fn pace(self) -> f64 {
        match self {
            Self::Carrier => 1.3,
            Self::Tug => 1.0,
            Self::Scout => 1.9,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    Working,
    Idle,
    Returning,
    Charging,
    Held,
    Blocked,
}

impl Status {
    pub fn label(self) -> &'static str {
        match self {
            Self::Working => "On a mission",
            Self::Idle => "Ready",
            Self::Returning => "Returning",
            Self::Charging => "Charging",
            Self::Held => "Held",
            Self::Blocked => "Blocked",
        }
    }

    fn is_moving(self) -> bool {
        matches!(self, Self::Working | Self::Returning)
    }

    fn is_stopped(self) -> bool {
        matches!(self, Self::Held | Self::Blocked)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MissionState {
    Waiting,
    ToPickup,
    ToDrop,
    Done,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Panel {
    Fleet,
    Missions,
    Alerts,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FleetFilter {
    All,
    Moving,
    Ready,
    Attention,
}

pub const FILTERS: [FleetFilter; 4] = [
    FleetFilter::All,
    FleetFilter::Moving,
    FleetFilter::Ready,
    FleetFilter::Attention,
];

impl FleetFilter {
    pub fn label(self) -> &'static str {
        match self {
            Self::All => "All",
            Self::Moving => "Moving",
            Self::Ready => "Ready",
            Self::Attention => "Check",
        }
    }

    fn keeps(self, vehicle: &Vehicle) -> bool {
        match self {
            Self::All => true,
            Self::Moving => vehicle.status.is_moving(),
            Self::Ready => vehicle.is_ready(),
            Self::Attention => vehicle.needs_attention(),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Vehicle {
    pub id: u32,
    pub name: &'static str,
    pub kind: Kind,
    pub place: Point,
    pub battery: f64,
    pub status: Status,
    pub mission: Option<u32>,
    pub path: Vec<Point>,
}

impl Vehicle {
    fn is_ready(&self) -> bool {
        let is_free = matches!(self.status, Status::Idle | Status::Charging);
        is_free && self.battery >= READY_BATTERY
    }

    fn needs_attention(&self) -> bool {
        let is_low = self.battery < LOW_BATTERY && self.status != Status::Charging;
        is_low || self.status.is_stopped()
    }

    fn head_to(&mut self, stop: Point) {
        self.path = path_between(self.place, stop);
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Mission {
    pub id: u32,
    pub cargo: String,
    pub from: usize,
    pub to: usize,
    pub state: MissionState,
    pub vehicle: Option<u32>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Alert {
    pub id: u32,
    pub vehicle: u32,
    pub text: String,
    pub is_read: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VehicleRow {
    pub id: u32,
    pub name: &'static str,
    pub line: String,
    pub status: Status,
    pub battery: u32,
    pub is_selected: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Mark {
    pub id: u32,
    pub place: Point,
    pub status: Status,
    pub is_selected: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MissionRow {
    pub id: u32,
    pub cargo: String,
    pub route: String,
    pub line: String,
    pub is_waiting: bool,
    pub is_done: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AlertRow {
    pub id: u32,
    pub vehicle: u32,
    pub name: &'static str,
    pub text: String,
    pub is_read: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VehicleView {
    pub id: u32,
    pub name: &'static str,
    pub kind: &'static str,
    pub status: Status,
    pub battery: u32,
    pub mission: String,
    pub left: String,
    pub is_stopped: bool,
    pub can_hold: bool,
    pub can_return: bool,
    pub can_take: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Plan {
    pub cargo: String,
    pub from: usize,
    pub to: usize,
    pub error: Option<String>,
}

impl Plan {
    fn new() -> Self {
        Self {
            cargo: String::new(),
            from: 1,
            to: 7,
            error: None,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Fleet {
    pub vehicles: Vec<Vehicle>,
    pub missions: Vec<Mission>,
    pub alerts: Vec<Alert>,
    pub panel: Panel,
    pub filter: FleetFilter,
    pub query: String,
    pub selected: Option<u32>,
    pub is_running: bool,
    pub plan: Option<Plan>,
    pub spoken: String,
}

impl Fleet {
    pub fn new() -> Self {
        let mut fleet = Self {
            vehicles: starting_vehicles(),
            missions: starting_missions(),
            alerts: Vec::new(),
            panel: Panel::Fleet,
            filter: FleetFilter::All,
            query: String::new(),
            selected: None,
            is_running: true,
            plan: None,
            spoken: String::new(),
        };
        fleet.send(1, 301);
        fleet.send(2, 302);
        fleet.send(3, 303);
        fleet.send(4, 304);
        for _ in 0..FIRST_TICKS {
            fleet.tick();
        }
        fleet.block(2);
        fleet.spoken.clear();
        fleet
    }

    fn block(&mut self, id: u32) {
        if let Some(vehicle) = self.vehicle_mut(id) {
            vehicle.status = Status::Blocked;
        }
        self.raise(id, "Something is lying on the road ahead");
    }

    fn vehicle(&self, id: u32) -> Option<&Vehicle> {
        self.vehicles.iter().find(|vehicle| vehicle.id == id)
    }

    fn vehicle_mut(&mut self, id: u32) -> Option<&mut Vehicle> {
        self.vehicles.iter_mut().find(|vehicle| vehicle.id == id)
    }

    fn mission(&self, id: u32) -> Option<&Mission> {
        self.missions.iter().find(|mission| mission.id == id)
    }

    fn mission_mut(&mut self, id: u32) -> Option<&mut Mission> {
        self.missions.iter_mut().find(|mission| mission.id == id)
    }

    fn name_of(&self, id: u32) -> &'static str {
        self.vehicle(id).map_or("Unknown", |vehicle| vehicle.name)
    }

    fn raise(&mut self, vehicle: u32, text: &str) {
        let ids = self.alerts.iter().map(|alert| alert.id);
        let id = ids.max().unwrap_or(0) + 1;
        let alert = Alert {
            id,
            vehicle,
            text: text.to_string(),
            is_read: false,
        };
        self.alerts.insert(0, alert);
        let name = self.name_of(vehicle);
        self.spoken = format!("{name}: {text}");
    }

    pub fn tick(&mut self) {
        let ids: Vec<u32> = self.vehicles.iter().map(|vehicle| vehicle.id).collect();
        for id in ids {
            self.tick_vehicle(id);
        }
    }

    fn tick_vehicle(&mut self, id: u32) {
        let Some(vehicle) = self.vehicle_mut(id) else {
            return;
        };
        if vehicle.status == Status::Charging {
            let charged = vehicle.battery + CHARGE;
            vehicle.battery = charged.min(100.0);
            if vehicle.battery >= 100.0 {
                vehicle.status = Status::Idle;
            }
            return;
        }
        if !vehicle.status.is_moving() {
            return;
        }
        let before = vehicle.battery;
        let after = (before - DRAIN).max(1.0);
        vehicle.battery = after;
        vehicle.place = travel(vehicle.place, &mut vehicle.path, vehicle.kind.pace());
        let has_arrived = vehicle.path.is_empty();
        let is_working = vehicle.status == Status::Working;
        let is_newly_low = before >= LOW_BATTERY && after < LOW_BATTERY;
        if is_newly_low {
            self.raise(id, "Battery is under 20%");
        }
        let is_empty = after < EMPTY_BATTERY;
        if is_working && is_empty {
            self.recall(id);
            self.raise(id, "Battery too low, mission handed back");
            return;
        }
        if has_arrived {
            self.arrive(id);
        }
    }

    fn arrive(&mut self, id: u32) {
        let Some(vehicle) = self.vehicle_mut(id) else {
            return;
        };
        let Some(mission_id) = vehicle.mission else {
            vehicle.status = Status::Charging;
            return;
        };
        let Some(mission) = self.mission_mut(mission_id) else {
            return;
        };
        if mission.state == MissionState::ToPickup {
            mission.state = MissionState::ToDrop;
            let stop = PLACES[mission.to].stop;
            if let Some(vehicle) = self.vehicle_mut(id) {
                vehicle.head_to(stop);
            }
            return;
        }
        mission.state = MissionState::Done;
        let cargo = mission.cargo.clone();
        if let Some(vehicle) = self.vehicle_mut(id) {
            vehicle.mission = None;
            vehicle.status = Status::Idle;
        }
        let name = self.name_of(id);
        self.spoken = format!("{name} delivered {cargo}");
    }

    pub fn send(&mut self, vehicle_id: u32, mission_id: u32) {
        let is_ready = self.vehicle(vehicle_id).is_some_and(Vehicle::is_ready);
        if !is_ready {
            return;
        }
        let Some(mission) = self.mission_mut(mission_id) else {
            return;
        };
        if mission.state != MissionState::Waiting {
            return;
        }
        mission.state = MissionState::ToPickup;
        mission.vehicle = Some(vehicle_id);
        let cargo = mission.cargo.clone();
        let stop = PLACES[mission.from].stop;
        if let Some(vehicle) = self.vehicle_mut(vehicle_id) {
            vehicle.mission = Some(mission_id);
            vehicle.status = Status::Working;
            vehicle.head_to(stop);
        }
        let name = self.name_of(vehicle_id);
        self.spoken = format!("{name} sent for {cargo}");
    }

    pub fn nearest_ready(&self, mission_id: u32) -> Option<u32> {
        let mission = self.mission(mission_id)?;
        let stop = PLACES[mission.from].stop;
        let ready = self.vehicles.iter().filter(|vehicle| vehicle.is_ready());
        let nearest = ready.min_by(|first, second| {
            let first_way = way_of(first, stop);
            let second_way = way_of(second, stop);
            first_way.total_cmp(&second_way)
        });
        nearest.map(|vehicle| vehicle.id)
    }

    pub fn send_nearest(&mut self, mission_id: u32) {
        let Some(vehicle) = self.nearest_ready(mission_id) else {
            return;
        };
        self.send(vehicle, mission_id);
        self.selected = Some(vehicle);
    }

    pub fn has_ready(&self) -> bool {
        self.vehicles.iter().any(Vehicle::is_ready)
    }

    pub fn recall(&mut self, id: u32) {
        for mission in &mut self.missions {
            let is_carried = mission.state != MissionState::Done;
            if is_carried && mission.vehicle == Some(id) {
                mission.state = MissionState::Waiting;
                mission.vehicle = None;
            }
        }
        if let Some(vehicle) = self.vehicle_mut(id) {
            vehicle.mission = None;
            vehicle.status = Status::Returning;
            vehicle.head_to(PLACES[DOCK].stop);
        }
        let name = self.name_of(id);
        self.spoken = format!("{name} is returning to the dock");
    }

    pub fn hold(&mut self, id: u32) {
        if let Some(vehicle) = self.vehicle_mut(id) {
            vehicle.status = Status::Held;
        }
        let name = self.name_of(id);
        self.spoken = format!("{name} is held");
    }

    pub fn resume(&mut self, id: u32) {
        if let Some(vehicle) = self.vehicle_mut(id) {
            vehicle.status = resumed_status_of(vehicle);
        }
        for alert in &mut self.alerts {
            if alert.vehicle == id {
                alert.is_read = true;
            }
        }
        let name = self.name_of(id);
        self.spoken = format!("{name} is moving again");
    }

    pub fn toggle_running(&mut self) {
        self.is_running = !self.is_running;
    }

    pub fn show_panel(&mut self, id: &str) {
        self.panel = match id {
            "missions" => Panel::Missions,
            "alerts" => Panel::Alerts,
            _ => Panel::Fleet,
        };
    }

    pub fn panel_id(&self) -> &'static str {
        match self.panel {
            Panel::Fleet => "fleet",
            Panel::Missions => "missions",
            Panel::Alerts => "alerts",
        }
    }

    pub fn show_filter(&mut self, label: &str) {
        let found = FILTERS.into_iter().find(|filter| filter.label() == label);
        self.filter = found.unwrap_or(self.filter);
    }

    pub fn clear_filters(&mut self) {
        self.filter = FleetFilter::All;
        self.query.clear();
    }

    fn matching(&self) -> Vec<&Vehicle> {
        let query = self.query.trim().to_lowercase();
        let kept = self.vehicles.iter().filter(|vehicle| {
            let name = vehicle.name.to_lowercase();
            let is_named = name.contains(&query);
            is_named && self.filter.keeps(vehicle)
        });
        kept.collect()
    }

    pub fn vehicle_rows(&self) -> Vec<VehicleRow> {
        let rows = self.matching().into_iter().map(|vehicle| VehicleRow {
            id: vehicle.id,
            name: vehicle.name,
            line: self.vehicle_line_of(vehicle),
            status: vehicle.status,
            battery: percent_of(vehicle.battery),
            is_selected: self.selected == Some(vehicle.id),
        });
        rows.collect()
    }

    fn vehicle_line_of(&self, vehicle: &Vehicle) -> String {
        let mission = vehicle.mission.and_then(|id| self.mission(id));
        let Some(mission) = mission else {
            return vehicle.kind.label().to_string();
        };
        match mission.state {
            MissionState::ToPickup => {
                format!("{}, to {}", mission.cargo, PLACES[mission.from].name)
            }
            _ => format!("{}, to {}", mission.cargo, PLACES[mission.to].name),
        }
    }

    pub fn marks(&self) -> Vec<Mark> {
        let marks = self.vehicles.iter().map(|vehicle| Mark {
            id: vehicle.id,
            place: vehicle.place,
            status: vehicle.status,
            is_selected: self.selected == Some(vehicle.id),
        });
        marks.collect()
    }

    pub fn selected_line(&self) -> String {
        let selected = self.selected.and_then(|id| self.vehicle(id));
        selected.map_or_else(String::new, |vehicle| line_of(vehicle.place, &vehicle.path))
    }

    pub fn step_selected(&mut self, step: i64) {
        let ids: Vec<u32> = self.matching().iter().map(|vehicle| vehicle.id).collect();
        if ids.is_empty() {
            return;
        }
        let place = ids.iter().position(|id| Some(*id) == self.selected);
        let last = ids.len() as i64 - 1;
        let next = place.map_or(0, |place| (place as i64 + step).clamp(0, last));
        self.selected = Some(ids[next as usize]);
    }

    pub fn selected_view(&self) -> Option<VehicleView> {
        let vehicle = self.vehicle(self.selected?)?;
        let is_docked = matches!(vehicle.status, Status::Returning | Status::Charging);
        Some(VehicleView {
            id: vehicle.id,
            name: vehicle.name,
            kind: vehicle.kind.label(),
            status: vehicle.status,
            battery: percent_of(vehicle.battery),
            mission: self.mission_label_of(vehicle),
            left: metres_label_of(length_of(vehicle.place, &vehicle.path)),
            is_stopped: vehicle.status.is_stopped(),
            can_hold: vehicle.status.is_moving(),
            can_return: !is_docked,
            can_take: vehicle.is_ready(),
        })
    }

    fn mission_label_of(&self, vehicle: &Vehicle) -> String {
        let mission = vehicle.mission.and_then(|id| self.mission(id));
        mission.map_or_else(|| "None".to_string(), |mission| mission.cargo.clone())
    }

    pub fn waiting_rows(&self) -> Vec<MissionRow> {
        let rows = self.mission_rows().into_iter();
        rows.filter(|row| row.is_waiting).collect()
    }

    pub fn mission_rows(&self) -> Vec<MissionRow> {
        let mut missions: Vec<&Mission> = self.missions.iter().collect();
        missions.sort_by_key(|mission| order_of(mission.state));
        let rows = missions.into_iter().map(|mission| MissionRow {
            id: mission.id,
            cargo: mission.cargo.clone(),
            route: route_label_of(mission),
            line: self.mission_line_of(mission),
            is_waiting: mission.state == MissionState::Waiting,
            is_done: mission.state == MissionState::Done,
        });
        rows.collect()
    }

    fn mission_line_of(&self, mission: &Mission) -> String {
        let name = mission.vehicle.map_or("", |id| self.name_of(id));
        match mission.state {
            MissionState::Waiting => "Waiting for a vehicle".to_string(),
            MissionState::ToPickup => format!("{name}, on the way to load"),
            MissionState::ToDrop => format!("{name}, loaded"),
            MissionState::Done => format!("Delivered by {name}"),
        }
    }

    pub fn alert_rows(&self) -> Vec<AlertRow> {
        let rows = self.alerts.iter().map(|alert| AlertRow {
            id: alert.id,
            vehicle: alert.vehicle,
            name: self.name_of(alert.vehicle),
            text: alert.text.clone(),
            is_read: alert.is_read,
        });
        rows.collect()
    }

    pub fn unread_count(&self) -> usize {
        let unread = self.alerts.iter().filter(|alert| !alert.is_read);
        unread.count()
    }

    pub fn waiting_count(&self) -> usize {
        let states = self.missions.iter().map(|mission| mission.state);
        states
            .filter(|state| *state == MissionState::Waiting)
            .count()
    }

    pub fn moving_count(&self) -> usize {
        let moving = self
            .vehicles
            .iter()
            .filter(|vehicle| vehicle.status.is_moving());
        moving.count()
    }

    pub fn acknowledge(&mut self, id: u32) {
        let alert = self.alerts.iter_mut().find(|alert| alert.id == id);
        if let Some(alert) = alert {
            alert.is_read = true;
        }
    }

    pub fn start_plan(&mut self) {
        self.plan = Some(Plan::new());
    }

    pub fn drop_plan(&mut self) {
        self.plan = None;
    }

    pub fn change_plan_cargo(&mut self, cargo: String) {
        if let Some(plan) = self.plan.as_mut() {
            plan.cargo = cargo;
            plan.error = None;
        }
    }

    pub fn change_plan_from(&mut self, id: &str) {
        if let Some(plan) = self.plan.as_mut() {
            plan.from = place_from(id, plan.from);
            plan.error = None;
        }
    }

    pub fn change_plan_to(&mut self, id: &str) {
        if let Some(plan) = self.plan.as_mut() {
            plan.to = place_from(id, plan.to);
            plan.error = None;
        }
    }

    pub fn save_plan(&mut self) {
        let Some(plan) = self.plan.as_mut() else {
            return;
        };
        let cargo = plan.cargo.trim().to_string();
        if cargo.is_empty() {
            plan.error = Some("Say what has to be carried".to_string());
            return;
        }
        if plan.from == plan.to {
            plan.error = Some("Pick two different places".to_string());
            return;
        }
        let from = plan.from;
        let to = plan.to;
        let ids = self.missions.iter().map(|mission| mission.id);
        let id = ids.max().unwrap_or(300) + 1;
        self.missions.push(Mission {
            id,
            cargo,
            from,
            to,
            state: MissionState::Waiting,
            vehicle: None,
        });
        self.plan = None;
        self.spoken = "Mission added".to_string();
    }

    pub fn escape(&mut self) {
        if self.plan.is_some() {
            self.plan = None;
            return;
        }
        self.selected = None;
    }
}

fn way_of(vehicle: &Vehicle, stop: Point) -> f64 {
    let path = path_between(vehicle.place, stop);
    length_of(vehicle.place, &path)
}

fn resumed_status_of(vehicle: &Vehicle) -> Status {
    if vehicle.mission.is_some() {
        return Status::Working;
    }
    if vehicle.path.is_empty() {
        return Status::Idle;
    }
    Status::Returning
}

fn percent_of(battery: f64) -> u32 {
    battery.round().clamp(0.0, 100.0) as u32
}

fn order_of(state: MissionState) -> u32 {
    match state {
        MissionState::Waiting => 0,
        MissionState::ToPickup | MissionState::ToDrop => 1,
        MissionState::Done => 2,
    }
}

fn route_label_of(mission: &Mission) -> String {
    let from = PLACES[mission.from].name;
    let to = PLACES[mission.to].name;
    format!("{from} to {to}")
}

fn place_from(id: &str, current: usize) -> usize {
    let found = PLACES.iter().position(|place| place.name == id);
    found.unwrap_or(current)
}
