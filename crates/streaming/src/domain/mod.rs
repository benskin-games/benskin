//! The rules of texture streaming. Nothing here reads a file, a clock or a graphics chip, so
//! every rule is tested without them.

pub mod budget;
pub mod choose;
pub mod encoding;
pub mod levels;
pub mod near;
pub mod streams;
pub mod upload;
