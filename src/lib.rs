pub mod alpha;
pub mod gen_poly;

pub use alpha::{Alpha, ALPHA_EXP, ALPHA_LOG};
pub use gen_poly::GenPoly;

#[cfg(test)]
mod tests;