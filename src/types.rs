//! A module that defines core types in opal.

pub mod color;
pub mod generic;
pub mod vector;
pub mod vertex;
pub mod bytes;


pub use bytes::{BigEndian, LittleEndian, NativeEndian, ByteOrdering};
pub use color::Color;
pub use generic::{Float, Integer};
pub use vector::{Vector2, Vector2I};
pub use vertex::Vertex;
