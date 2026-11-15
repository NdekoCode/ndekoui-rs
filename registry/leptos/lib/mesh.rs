//! The gradient that stands for a name with no picture: a hue and a light
//! drawn from the name, or a colour that already means something. The
//! `mesh-fill` utility of the theme reads the style it gives, and its math
//! ships in `ndekoui-leptos`.
//!
//! ```ignore
//! use crate::components::lib::mesh::{mesh_in, mesh_of};
//!
//! let person = mesh_of("Lena Fischer").css();
//! let agent = mesh_in("var(--series-1)", "Planner").css();
//! ```

#[allow(unused_imports, reason = "a project uses only some of them")]
pub use ndekoui_leptos::mesh::{MeshStyle, mesh_in, mesh_of};
