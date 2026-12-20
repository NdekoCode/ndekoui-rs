use super::point_field::StopSpec;
use super::point_shapes::ShapeId;

pub static POINT_STOPS: [StopSpec; 4] = [
    StopSpec {
        anchor_id: "hero",
        at: 0.5,
        until: None,
        shape: ShapeId::Sphere,
        centre_x: 0.5,
        centre_y: 0.5,
        follow: 0.45,
        size: 0.46,
        wraps_id: None,
    },
    StopSpec {
        anchor_id: "chat",
        at: 0.0,
        until: None,
        shape: ShapeId::Sphere,
        centre_x: 0.14,
        centre_y: 0.5,
        follow: 0.6,
        size: 0.24,
        wraps_id: None,
    },
    StopSpec {
        anchor_id: "chat",
        at: 0.55,
        until: None,
        shape: ShapeId::Ring,
        centre_x: 0.5,
        centre_y: 0.5,
        follow: 1.0,
        size: 0.3,
        wraps_id: Some("chat-card"),
    },
    StopSpec {
        anchor_id: "abilities",
        at: 0.25,
        until: Some(0.85),
        shape: ShapeId::Wave,
        centre_x: 0.5,
        centre_y: 0.76,
        follow: 0.0,
        size: 0.3,
        wraps_id: None,
    },
];
