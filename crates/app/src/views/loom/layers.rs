//! All layers of the loom, from top to bottom.

mod books;
mod characters;
mod links;
mod notes;
mod places;
mod plotlines;
mod rhythm;

pub use books::color_of;

use super::layer::Layer;

/// The first one stays in place while the others scroll below it.
pub fn all() -> Vec<Box<dyn Layer>> {
    vec![
        Box::<books::Books>::default(),
        Box::<notes::Notes>::default(),
        Box::<plotlines::Plotlines>::default(),
        Box::<characters::Characters>::default(),
        Box::<places::Places>::default(),
        Box::<links::Links>::default(),
        Box::<rhythm::Rhythm>::default(),
    ]
}
