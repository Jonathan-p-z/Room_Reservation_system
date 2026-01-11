use crate::calendar_adapter::Calendar;
use crate::interfaces::{ReservationRepository, Room};
use crate::models::ReservationRequest;
use std::error::Error;
use std::sync::Arc;

pub trait ReservationValidationStrategy: Send + Sync {
    fn validate(
        &self,
        repository: &dyn ReservationRepository,
        room: &dyn Room,
        request: &ReservationRequest,
    ) -> Result<(), Box<dyn Error>>;
}

pub struct ValidationPipeline {
    strategies: Vec<Arc<dyn ReservationValidationStrategy>>,
}

impl ValidationPipeline {
    pub fn new(strategies: Vec<Arc<dyn ReservationValidationStrategy>>) -> Self {
        Self { strategies }
    }
}

impl ReservationValidationStrategy for ValidationPipeline {
    fn validate(
        &self,
        repository: &dyn ReservationRepository,
        room: &dyn Room,
        request: &ReservationRequest,
    ) -> Result<(), Box<dyn Error>> {
        for s in &self.strategies {
            s.validate(repository, room, request)?;
        }
        Ok(())
    }
}

pub struct TimeSlotOrderStrategy;
impl ReservationValidationStrategy for TimeSlotOrderStrategy {
    fn validate(
        &self,
        _repository: &dyn ReservationRepository,
        _room: &dyn Room,
        request: &ReservationRequest,
    ) -> Result<(), Box<dyn Error>> {
        if request.time_slot.start >= request.time_slot.end {
            return Err("Le créneau horaire est invalide (start >= end).".into());
        }
        Ok(())
    }
}

pub struct CapacityStrategy;
impl ReservationValidationStrategy for CapacityStrategy {
    fn validate(
        &self,
        _repository: &dyn ReservationRepository,
        room: &dyn Room,
        request: &ReservationRequest,
    ) -> Result<(), Box<dyn Error>> {
        if room.get_capacity() < request.attendees {
            return Err(format!(
                "Capacité insuffisante: {} places < {} participants.",
                room.get_capacity(),
                request.attendees
            )
            .into());
        }
        Ok(())
    }
}

pub struct ActivitySuitabilityStrategy;
impl ReservationValidationStrategy for ActivitySuitabilityStrategy {
    fn validate(
        &self,
        _repository: &dyn ReservationRepository,
        room: &dyn Room,
        request: &ReservationRequest,
    ) -> Result<(), Box<dyn Error>> {
        if !room.is_suitable_for(&request.activity) {
            return Err(format!(
                "La salle {} ({}) n'est pas adaptée à l'activité '{}'.",
                room.get_id(),
                room.get_type(),
                request.activity
            )
            .into());
        }
        Ok(())
    }
}

pub struct NoConflictStrategy;
impl ReservationValidationStrategy for NoConflictStrategy {
    fn validate(
        &self,
        repository: &dyn ReservationRepository,
        room: &dyn Room,
        request: &ReservationRequest,
    ) -> Result<(), Box<dyn Error>> {
        let conflicts = repository.find_conflicts(room.get_id(), &request.time_slot)?;
        if !conflicts.is_empty() {
            return Err(format!(
                "La salle {} est déjà réservée pour ce créneau horaire.",
                room.get_id()
            )
            .into());
        }
        Ok(())
    }
}

pub struct CalendarAvailabilityStrategy {
    calendar: Arc<dyn Calendar>,
}

impl CalendarAvailabilityStrategy {
    pub fn new(calendar: Arc<dyn Calendar>) -> Self {
        Self { calendar }
    }
}

impl ReservationValidationStrategy for CalendarAvailabilityStrategy {
    fn validate(
        &self,
        _repository: &dyn ReservationRepository,
        room: &dyn Room,
        request: &ReservationRequest,
    ) -> Result<(), Box<dyn Error>> {
        if !self.calendar.is_available(room.get_id(), &request.time_slot)? {
            return Err(format!(
                "Le calendrier externe indique que la salle {} n'est pas disponible.",
                room.get_id()
            )
            .into());
        }
        Ok(())
    }
}

pub fn standard_validation() -> Arc<dyn ReservationValidationStrategy> {
    Arc::new(ValidationPipeline::new(vec![
        Arc::new(TimeSlotOrderStrategy),
        Arc::new(ActivitySuitabilityStrategy),
        Arc::new(CapacityStrategy),
        Arc::new(NoConflictStrategy),
    ]))
}

pub fn validation_with_calendar(calendar: Arc<dyn Calendar>) -> Arc<dyn ReservationValidationStrategy> {
    Arc::new(ValidationPipeline::new(vec![
        Arc::new(TimeSlotOrderStrategy),
        Arc::new(ActivitySuitabilityStrategy),
        Arc::new(CapacityStrategy),
        Arc::new(CalendarAvailabilityStrategy::new(calendar)),
        Arc::new(NoConflictStrategy),
    ]))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::implementations::{Classroom, InMemoryReservationRepository};
    use crate::models::{ReservationRequest, TimeSlot, User};
    use chrono::{Duration, Utc};

    #[test]
    fn strategy_rejects_capacity_overflow() {
        let repo = InMemoryReservationRepository::new();
        let validator = standard_validation();

        let room = Classroom::new("C1", 10, true);
        let now = Utc::now();
        let request = ReservationRequest {
            user: User {
                id: "u".to_string(),
                name: "n".to_string(),
                email: "e".to_string(),
            },
            time_slot: TimeSlot {
                start: now,
                end: now + Duration::hours(1),
            },
            activity: "lecture".to_string(),
            attendees: 11,
        };

        let err = validator
            .validate(&repo, &room, &request)
            .expect_err("should fail");
        assert!(err.to_string().contains("Capacité"));
    }

    #[test]
    fn strategy_accepts_valid_request() {
        let repo = InMemoryReservationRepository::new();
        let validator = standard_validation();

        let room = Classroom::new("C1", 10, true);
        let now = Utc::now();
        let request = ReservationRequest {
            user: User {
                id: "u".to_string(),
                name: "n".to_string(),
                email: "e".to_string(),
            },
            time_slot: TimeSlot {
                start: now,
                end: now + Duration::hours(1),
            },
            activity: "lecture".to_string(),
            attendees: 10,
        };

        validator.validate(&repo, &room, &request).unwrap();
    }
}
