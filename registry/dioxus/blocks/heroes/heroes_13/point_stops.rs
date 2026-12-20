/// The shapes of the page, as a JavaScript array for `createPointScene`: a
/// sphere on the hero, a smaller one off to the side as the chat comes in,
/// a ring around the chat card, and a wave under the abilities.
pub const POINT_STOPS: &str = r#"[
  {
    anchorId: "hero",
    at: 0.5,
    shape: "sphere",
    centreX: 0.5,
    centreY: 0.5,
    follow: 0.45,
    size: 0.46,
  },
  {
    anchorId: "chat",
    at: 0,
    shape: "sphere",
    centreX: 0.14,
    centreY: 0.5,
    follow: 0.6,
    size: 0.24,
  },
  {
    anchorId: "chat",
    at: 0.55,
    shape: "ring",
    centreX: 0.5,
    centreY: 0.5,
    follow: 1,
    size: 0.3,
    wrapsId: "chat-card",
  },
  {
    anchorId: "abilities",
    at: 0.25,
    until: 0.85,
    shape: "wave",
    centreX: 0.5,
    centreY: 0.76,
    follow: 0,
    size: 0.3,
  },
]"#;
