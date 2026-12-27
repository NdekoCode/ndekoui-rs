use super::model::{Kind, Mission, MissionState, Status, Vehicle};
use super::route::Point;

pub const SITE_NAME: &str = "Tarn Yard";

pub const DOCK: usize = 0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Place {
    pub name: &'static str,
    pub stop: Point,
    pub corner: Point,
    pub width: f64,
    pub height: f64,
}

const fn north(name: &'static str, x: f64) -> Place {
    Place {
        name,
        stop: Point::new(x, 21.0),
        corner: Point::new(x - 17.0, 5.0),
        width: 34.0,
        height: 13.0,
    }
}

const fn south(name: &'static str, x: f64) -> Place {
    Place {
        name,
        stop: Point::new(x, 79.0),
        corner: Point::new(x - 17.0, 82.0),
        width: 34.0,
        height: 13.0,
    }
}

const fn side(name: &'static str, x: f64, left: f64) -> Place {
    Place {
        name,
        stop: Point::new(x, 50.0),
        corner: Point::new(left, 42.0),
        width: 14.0,
        height: 16.0,
    }
}

pub static PLACES: [Place; 8] = [
    side("Dock", 20.0, 2.0),
    north("North store", 42.0),
    north("Cold room", 80.0),
    north("Quay", 118.0),
    south("Packing", 42.0),
    south("Workshop", 80.0),
    south("Returns", 118.0),
    side("Gate", 140.0, 144.0),
];

pub const ROADS: &str = "M20 50H140M42 21V79M80 21V79M118 21V79";

fn vehicle(id: u32, name: &'static str, kind: Kind, x: f64, y: f64, battery: f64) -> Vehicle {
    Vehicle {
        id,
        name,
        kind,
        place: Point::new(x, y),
        battery,
        status: Status::Idle,
        mission: None,
        path: Vec::new(),
    }
}

pub fn starting_vehicles() -> Vec<Vehicle> {
    let mut charging = vehicle(6, "Fennel", Kind::Tug, 20.0, 50.0, 41.0);
    charging.status = Status::Charging;
    vec![
        vehicle(1, "Juniper", Kind::Carrier, 42.0, 32.0, 78.0),
        vehicle(2, "Sorrel", Kind::Tug, 96.0, 50.0, 63.0),
        vehicle(3, "Bracken", Kind::Carrier, 118.0, 70.0, 25.6),
        vehicle(4, "Yarrow", Kind::Scout, 80.0, 40.0, 91.0),
        vehicle(5, "Teasel", Kind::Tug, 80.0, 79.0, 55.0),
        charging,
        vehicle(7, "Clover", Kind::Scout, 140.0, 50.0, 87.0),
    ]
}

fn mission(id: u32, cargo: &str, from: usize, to: usize) -> Mission {
    Mission {
        id,
        cargo: cargo.to_string(),
        from,
        to,
        state: MissionState::Waiting,
        vehicle: None,
    }
}

pub fn starting_missions() -> Vec<Mission> {
    vec![
        mission(301, "Rope drums", 1, 3),
        mission(302, "Fish crates", 3, 2),
        mission(303, "Empty pallets", 6, 4),
        mission(304, "Pump parts", 5, 7),
        mission(305, "Label rolls", 1, 4),
        mission(306, "Ice packs", 2, 7),
    ]
}
