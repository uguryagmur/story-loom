//! All layers of the loom, from top to bottom.

mod books;

pub use books::color_of;

use super::layer::Layer;

/// The first one stays in place while the others scroll below it.
pub fn all() -> Vec<Box<dyn Layer>> {
    vec![Box::<books::Books>::default()]
}
