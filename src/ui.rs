use crate::interfaces::Room;
use crate::models::{Reservation, ReservationRequest};

pub fn banner(title: &str) {
    println!();
    println!("============================================================");
    println!("{title}");
    println!("============================================================");
}

pub fn section(title: &str) {
    println!();
    println!("------------------------------");
    println!("{title}");
    println!("------------------------------");
}

pub fn kv(key: &str, value: impl AsRef<str>) {
    println!("  - {:<18} {}", key, value.as_ref());
}

pub fn show_request(room: &dyn Room, request: &ReservationRequest) {
    kv("Salle", format!("{} ({})", room.get_id(), room.get_type()));
    kv("Capacité", room.get_capacity().to_string());
    kv("Activité", &request.activity);
    kv("Participants", request.attendees.to_string());
    kv(
        "Créneau",
        format!(
            "{} -> {}",
            request.time_slot.start.to_rfc3339(),
            request.time_slot.end.to_rfc3339()
        ),
    );
    kv("Utilisateur", format!("{} ({})", request.user.name, request.user.id));
}

pub fn show_success(reservation: &Reservation) {
    println!("  Statut: SUCCÈS");
    kv("Reservation ID", &reservation.id);
    kv("Room ID", &reservation.room_id);
    kv("User ID", &reservation.user_id);
    kv("État", format!("{:?}", reservation.status));
}

pub fn show_group_success(count: usize) {
    println!("  Statut: SUCCÈS");
    kv("Réservations", count.to_string());
}

pub fn show_error(err: &dyn std::error::Error) {
    println!("  Statut: ÉCHEC");
    kv("Raison", err.to_string());
}
