mod models;
mod interfaces;
mod implementations;
mod service;
mod logger;
mod flyweight;
mod room_factory;
mod validation;
mod composite;
mod calendar_adapter;
mod ui;

use std::sync::Arc;
use chrono::{Utc, Duration};
use crate::models::{ReservationRequest, User, TimeSlot};
use crate::implementations::{EmailNotifier, SmsNotifier, InMemoryReservationRepository};
use crate::service::ReservationManager;
use crate::interfaces::{NotificationSender, ReservationRepository, Room};
use crate::room_factory::{DefaultRoomFactory, RoomFactory, RoomKind};
use crate::composite::RoomGroup;
use crate::logger::Logger;
use crate::calendar_adapter::{CalendarAdapter, ExternalCalendarApi};

fn main() {
    ui::banner("Système de Réservation de Salles (démo)");
    Logger::global().info("Démarrage application");
    Logger::global().warn("Logger configuré (exemple warn)");
    
    let repository: Arc<dyn ReservationRepository> = Arc::new(InMemoryReservationRepository::new());
    let email_notifier = Arc::new(EmailNotifier);
    let sms_notifier = Arc::new(SmsNotifier);
    let notifiers: Vec<Arc<dyn NotificationSender>> = vec![
        email_notifier,
        sms_notifier,
    ];

    let manager = ReservationManager::new(Arc::clone(&repository), notifiers.clone());
    let user = User {
        id: "user-123".to_string(),
        name: "Alice Smith".to_string(),
        email: "alice@example.com".to_string(),
    };

    let factory = DefaultRoomFactory;
    let classroom = factory.create_room(
        "Room-101",
        30,
        RoomKind::Classroom { has_projector: true },
    );

    let conference_room = factory.create_room(
        "Conf-A",
        10,
        RoomKind::ConferenceRoom {
            has_video_conf: true,
        },
    );

    let now = Utc::now();
    let time_slot = TimeSlot {
        start: now + Duration::hours(1),
        end: now + Duration::hours(2),
    };

    ui::section("Réservation 1: Salle de classe");
    let request = ReservationRequest {
        user: user.clone(),
        time_slot: time_slot.clone(),
        activity: "lecture".to_string(),
        attendees: 20,
    };

    ui::show_request(classroom.as_ref(), &request);

    match manager.book_room(classroom.as_ref(), request.clone()) {
        Ok(reservation) => ui::show_success(&reservation),
        Err(e) => {
            Logger::global().error(format!("Réservation échouée: {e}"));
            ui::show_error(e.as_ref())
        }
    }

    ui::section("Réservation 2: Salle de conférence (même créneau)");
    let request2 = ReservationRequest {
        user: user.clone(),
        time_slot: time_slot.clone(),
        activity: "meeting".to_string(),
        attendees: 8,
    };

    ui::show_request(conference_room.as_ref(), &request2);

    match manager.book_room(conference_room.as_ref(), request2.clone()) {
        Ok(reservation) => ui::show_success(&reservation),
        Err(e) => {
            Logger::global().error(format!("Réservation échouée: {e}"));
            ui::show_error(e.as_ref())
        }
    }

    ui::section("Réservation 3: Salle de classe (conflit attendu)");
    ui::show_request(classroom.as_ref(), &request);
    match manager.book_room(classroom.as_ref(), request.clone()) {
        Ok(reservation) => ui::show_success(&reservation),
        Err(e) => {
            Logger::global().error(format!("Réservation échouée: {e}"));
            ui::show_error(e.as_ref())
        }
    }

    ui::section("Réservation 4: Groupe de salles (Composite)");
    let mut group = RoomGroup::new("Groupe-1");
    group.add_room(factory.create_room(
        "Room-102",
        25,
        RoomKind::Classroom { has_projector: false },
    ));
    group.add_room(factory.create_room(
        "Lab-1",
        12,
        RoomKind::Lab {
            equipment_type: "Electronics".to_string(),
        },
    ));

    let group_request = ReservationRequest {
        user: user.clone(),
        time_slot: TimeSlot {
            start: now + Duration::hours(3),
            end: now + Duration::hours(4),
        },
        activity: "lecture".to_string(),
        attendees: 10,
    };

    ui::kv("Groupe", group.get_id());
    ui::kv("Nb salles", group.rooms().len().to_string());
    ui::kv(
        "Créneau",
        format!(
            "{} -> {}",
            group_request.time_slot.start.to_rfc3339(),
            group_request.time_slot.end.to_rfc3339()
        ),
    );

    match manager.book_room_group(&group, group_request) {
        Ok(reservations) => ui::show_group_success(reservations.len()),
        Err(e) => {
            Logger::global().error(format!("Réservation groupe échouée: {e}"));
            ui::show_error(e.as_ref())
        }
    }

    ui::section("Réservation 5: Adapter + Strategy (calendrier externe)");
    let calendar = Arc::new(CalendarAdapter::new(ExternalCalendarApi));
    let validator = validation::validation_with_calendar(calendar);
    let manager_with_calendar = ReservationManager::new_with_validator(
        Arc::clone(&repository),
        notifiers,
        validator,
    );

    let calendar_request = ReservationRequest {
        user: user.clone(),
        time_slot: TimeSlot {
            start: now + Duration::hours(5),
            end: now + Duration::hours(6),
        },
        activity: "meeting".to_string(),
        attendees: 5,
    };

    ui::show_request(conference_room.as_ref(), &calendar_request);

    match manager_with_calendar.book_room(conference_room.as_ref(), calendar_request) {
        Ok(reservation) => ui::show_success(&reservation),
        Err(e) => ui::show_error(e.as_ref()),
    }

    ui::section("Fin");
}
