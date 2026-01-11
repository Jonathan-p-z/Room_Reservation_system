use crate::interfaces::{Room, NotificationSender, ReservationRepository};
use crate::models::{Reservation, ReservationRequest, ReservationStatus};
use crate::validation::{ReservationValidationStrategy, standard_validation};
use crate::composite::RoomGroup;
use crate::logger::Logger;
use std::error::Error;
use std::sync::Arc;
use uuid::Uuid;

pub struct ReservationManager {
    repository: Arc<dyn ReservationRepository>,
    notifiers: Vec<Arc<dyn NotificationSender>>,
    validator: Arc<dyn ReservationValidationStrategy>,
}

impl ReservationManager {
    pub fn new(
        repository: Arc<dyn ReservationRepository>,
        notifiers: Vec<Arc<dyn NotificationSender>>,
    ) -> Self {
        Self {
            repository,
            notifiers,
            validator: standard_validation(),
        }
    }

    pub fn new_with_validator(
        repository: Arc<dyn ReservationRepository>,
        notifiers: Vec<Arc<dyn NotificationSender>>,
        validator: Arc<dyn ReservationValidationStrategy>,
    ) -> Self {
        Self {
            repository,
            notifiers,
            validator,
        }
    }

    pub fn book_room(&self, room: &dyn Room, request: ReservationRequest) -> Result<Reservation, Box<dyn Error>> {
        Logger::global().info("Tentative de réservation (single room)");
        self.validator.validate(self.repository.as_ref(), room, &request)?;

        let reservation = Reservation {
            id: Uuid::new_v4().to_string(),
            room_id: room.get_id().to_string(),
            user_id: request.user.id.clone(),
            time_slot: request.time_slot,
            status: ReservationStatus::Confirmed,
        };

        self.repository.save(reservation.clone())?;
        let message = format!(
            "Réservation confirmée pour la salle {} ({}).",
            room.get_id(),
            room.get_type()
        );
        
        for notifier in &self.notifiers {
            notifier.send_notification(&request.user, &message)?;
        }

        Ok(reservation)
    }

    /// Composite: réserver un groupe de salles en une seule opération (all-or-nothing).
    pub fn book_room_group(
        &self,
        group: &RoomGroup,
        request: ReservationRequest,
    ) -> Result<Vec<Reservation>, Box<dyn Error>> {
        Logger::global().info("Tentative de réservation (room group)");

        for room in group.rooms() {
            self.validator
                .validate(self.repository.as_ref(), room.as_ref(), &request)?;
        }

        let mut reservations = Vec::with_capacity(group.rooms().len());
        for room in group.rooms() {
            let reservation = Reservation {
                id: Uuid::new_v4().to_string(),
                room_id: room.get_id().to_string(),
                user_id: request.user.id.clone(),
                time_slot: request.time_slot.clone(),
                status: ReservationStatus::Confirmed,
            };
            self.repository.save(reservation.clone())?;
            reservations.push(reservation);
        }

        let message = format!(
            "Réservation confirmée pour le groupe '{}' ({} salles).",
            group.get_id(),
            reservations.len()
        );

        for notifier in &self.notifiers {
            notifier.send_notification(&request.user, &message)?;
        }

        Ok(reservations)
    }
}
