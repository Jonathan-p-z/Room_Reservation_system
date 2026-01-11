use crate::models::TimeSlot;
use chrono::{DateTime, Utc};
use std::error::Error;

pub trait Calendar: Send + Sync {
    fn is_available(&self, room_id: &str, time_slot: &TimeSlot) -> Result<bool, Box<dyn Error>>;
}

pub struct ExternalCalendarApi;

impl ExternalCalendarApi {
    pub fn check_availability(&self, room_id: String, start: DateTime<Utc>, end: DateTime<Utc>) -> bool {
        let _ = (room_id, start, end);
        true
    }
}

pub struct CalendarAdapter {
    api: ExternalCalendarApi,
}

impl CalendarAdapter {
    pub fn new(api: ExternalCalendarApi) -> Self {
        Self { api }
    }
}

impl Calendar for CalendarAdapter {
    fn is_available(&self, room_id: &str, time_slot: &TimeSlot) -> Result<bool, Box<dyn Error>> {
        Ok(self.api.check_availability(
            room_id.to_string(),
            time_slot.start,
            time_slot.end,
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::TimeSlot;
    use chrono::{Duration, Utc};

    #[test]
    fn adapter_exposes_calendar_interface() {
        let calendar: Box<dyn Calendar> = Box::new(CalendarAdapter::new(ExternalCalendarApi));
        let now = Utc::now();
        let slot = TimeSlot {
            start: now,
            end: now + Duration::hours(1),
        };
        assert_eq!(calendar.is_available("R1", &slot).unwrap(), true);
    }
}
