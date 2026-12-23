//! Turns a description of the scene into sound for two ears.

mod renderer;
mod scene;
mod source;

pub use renderer::Renderer;
pub use scene::{MAX_SOURCES, Scene, SourceState};
pub use source::{CLOSEST, distance_gain};
