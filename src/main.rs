mod models;
mod interfaces;
mod implementations;
mod service;

use std::sync::Arc;
use chrono::{Utc, Duration};
use crate::models::{User, TimeSlot};
use crate::implementations::{Classroom, ConferenceRoom, EmailNotifier, SmsNotifier, InMemoryReservationRepository};
use crate::service::ReservationManager;
use crate::interfaces::NotificationSender;

fn main() {
    println!("--- Initialisation du Système de Réservation de Salles ---");
    
    let repository = Arc::new(InMemoryReservationRepository::new());
    let email_notifier = Arc::new(EmailNotifier);
    let sms_notifier = Arc::new(SmsNotifier);
        let notifiers: Vec<Arc<dyn NotificationSender>> = vec![
        email_notifier,
        sms_notifier,
    ];

    let manager = ReservationManager::new(repository, notifiers);
    let user = User {
        id: "user-123".to_string(),
        name: "Alice Smith".to_string(),
        email: "alice@example.com".to_string(),
    };

    let classroom = Classroom {
        id: "Room-101".to_string(),
        capacity: 30,
        has_projector: true,
    };

    let conference_room = ConferenceRoom {
        id: "Conf-A".to_string(),
        capacity: 10,
        has_video_conf: true,
    };

    let now = Utc::now();
    let time_slot = TimeSlot {
        start: now + Duration::hours(1),
        end: now + Duration::hours(2),
    };

    println!("\n--- Tentative de réservation : Salle de classe ---");
    match manager.book_room(user.clone(), &classroom, time_slot.clone()) {
        Ok(reservation) => println!(" Succès ! ID de réservation : {}", reservation.id),
        Err(e) => println!(" Erreur : {}", e),
    }

    println!("\n--- Tentative de réservation : Salle de conférence (Même créneau) ---");
    match manager.book_room(user.clone(), &conference_room, time_slot.clone()) {
        Ok(reservation) => println!("Succès ! ID de réservation : {}", reservation.id),
        Err(e) => println!(" Erreur : {}", e),
    }

    println!("\n--- Tentative de réservation : Salle de classe À NOUVEAU (Conflit) ---");
    match manager.book_room(user.clone(), &classroom, time_slot.clone()) {
        Ok(reservation) => println!(" Succès ! ID de réservation : {}", reservation.id),
        Err(e) => println!(" Erreur : {}", e),
    }
}
