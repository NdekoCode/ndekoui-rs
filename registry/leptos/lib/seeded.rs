//! A number drawn from a text, the same on the server and in the browser,
//! so a picture generated from a name never changes between two renders,
//! and a pick from a list by its bits. The math ships in `ndekoui-leptos`.
//!
//! ```ignore
//! use crate::components::lib::seeded::{hash_of, picked_from};
//!
//! let hash = hash_of("Brightmoor Supply");
//! let color = picked_from(&COLORS, hash, 1);
//! ```

#[allow(unused_imports, reason = "a project uses only some of them")]
pub use ndekoui_leptos::seeded::{hash_of, picked_from};
