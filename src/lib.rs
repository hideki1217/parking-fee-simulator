
use chrono::{DateTime, Local};

#[derive(Debug, PartialEq, Eq)]
struct JPY(u32);

trait ParkingFeeRule {
    fn calculate_fee(&self, start: DateTime<Local>, end: DateTime<Local>) -> (JPY, DateTime<Local>);
}

pub mod descrete_linear_fee;
