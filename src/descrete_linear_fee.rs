use chrono::{DateTime, Duration, Local};

use crate::{JPY, ParkingFeeRule};

struct DescreteLinearFee {
    fee_per_unit_time: JPY,
    unit_time: Duration,
}
impl DescreteLinearFee {
    pub fn new(fee_per_unit_time: JPY, unit_time: Duration) -> Self {
        assert!(!unit_time.is_zero(), "Time unit cannot be zero");

        Self {
            fee_per_unit_time,
            unit_time,
        }
    }

    pub fn per_hour(fee_per_unit_time: JPY) -> Self {
        Self::new(fee_per_unit_time, Duration::hours(1))
    }
}
impl ParkingFeeRule for DescreteLinearFee {
    fn calculate_fee(
        &self,
        start: DateTime<Local>,
        end: DateTime<Local>,
    ) -> (JPY, DateTime<Local>) {
        assert!(start <= end, "End time must be after start time");

        let delta = end - start;
        let d = (delta.as_seconds_f64() / self.unit_time.as_seconds_f64()).ceil() as u32;

        (JPY(d * self.fee_per_unit_time.0), end)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn charges_one_hour_if_exactly_one_hour() {
        let rule = DescreteLinearFee::per_hour(JPY(1000));

        let start = Local::now();
        let end = start + (Duration::hours(1));

        let (fee, current) = rule.calculate_fee(start, end);
        assert_eq!(fee, JPY(1000));
        assert_eq!(current, end);
    }

    #[test]
    fn charges_one_hour_if_less_than_one_hour() {
        let rule: DescreteLinearFee = DescreteLinearFee::per_hour(JPY(1000));

        let start = Local::now();
        let end = start + (Duration::hours(1) - Duration::seconds(1));

        let (fee, current) = rule.calculate_fee(start, end);
        assert_eq!(fee, JPY(1000));
        assert_eq!(current, end);
    }

    #[test]
    fn charges_two_hour_if_more_than_one_hour() {
        let rule: DescreteLinearFee = DescreteLinearFee::per_hour(JPY(1000));

        let start = Local::now();
        let end = start + (Duration::hours(1) + Duration::seconds(1));

        let (fee, current) = rule.calculate_fee(start, end);
        assert_eq!(fee, JPY(2000));
        assert_eq!(current, end);
    }

    #[test]
    #[should_panic(expected = "Time unit cannot be zero")]
    fn panics_if_unit_time_is_zero() {
        DescreteLinearFee::new(JPY(1000), Duration::zero());
    }

    #[test]
    #[should_panic(expected = "End time must be after start time")]
    fn panic_if_end_time_is_before_start_time() {
        let rule = DescreteLinearFee::per_hour(JPY(1000));

        let start = Local::now();
        rule.calculate_fee(start, start - Duration::seconds(1));
    }
}
