//! Rust-only preview. Native Rattle uses src/pricing.rt and checks its contracts.
#[path = "../src/engine.rt"]
mod engine;

pub use engine::{Error, Fill, Level, SCALE, Side, simulate};

mod pricing {
    pub fn take_quantity(requested: u64, available: u64) -> u64 {
        requested.min(available)
    }

    pub fn distance(low: u128, high: u128) -> u128 {
        high - low
    }
}
