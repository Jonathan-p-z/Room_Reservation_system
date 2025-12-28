use crate::interfaces::{Room, NotificationSender, ReservationRepository};
use crate::models::{Reservation, User, TimeSlot, ReservationStatus};
use std::error::Error;
use std::sync::Arc;
use uuid::Uuid;

pub struct ReservationManager {
    repository: Arc<dyn ReservationRepository>,
    notifiers: Vec<Arc<dyn NotificationSender>>,
}

impl ReservationManager {
    pub fn new(
        repository: Arc<dyn ReservationRepository>,
        notifiers: Vec<Arc<dyn NotificationSender>>,
    ) -> Self {
        Self {
            repository,
            notifiers,
        }
    }

    pub fn book_room(
        &self,
        user: User,
        room: &dyn Room,
        time_slot: TimeSlot,
    ) -> Result<Reservation, Box<dyn Error>> {
        let conflicts = self.repository.find_conflicts(room.get_id(), &time_slot)?;
        if !conflicts.is_empty() {
            return Err(format!("La salle {} est déjà réservée pour ce créneau horaire.", room.get_id()).into());
        }

        let reservation = Reservation {
            id: Uuid::new_v4().to_string(),
            room_id: room.get_id().to_string(),
            user_id: user.id.clone(),
            time_slot,
            status: ReservationStatus::Confirmed,
        };

        self.repository.save(reservation.clone())?;
        let message = format!(
            "Réservation confirmée pour la salle {} ({}).",
            room.get_id(),
            room.get_type()
        );
        
        for notifier in &self.notifiers {
            notifier.send_notification(&user, &message)?;
        }

        Ok(reservation)
    }
}
