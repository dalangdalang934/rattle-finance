//! Local Rust preview only. Native Rattle enters through src/lib.rt and
//! checks src/pricing.rt instead of using these three reference operations.
#[path = "../src/indicators.rt"]
mod indicators;
#[path = "../src/savings.rt"]
mod savings;
#[path = "../src/spot.rt"]
mod spot;

pub use indicators::{ema, max_drawdown, sma};
pub use savings::{Dca, compound, dca, roi};
pub use spot::{Error, Position, SCALE, Settlement, quote, trading_fee};

mod pricing {
    pub fn spread(bid: u64, ask: u64) -> u64 {
        ask - bid
    }

    pub fn midpoint(bid: u64, ask: u64) -> u64 {
        bid.midpoint(ask)
    }

    pub fn fee(amount: u64, bps: u64) -> u64 {
        super::spot::rounded(amount as u128 * bps as u128, super::spot::BPS).unwrap()
    }
}
