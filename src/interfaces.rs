#![allow(dead_code, unused_imports)]

use crate::models::{Reservation, User, TimeSlot};
use std::error::Error;

pub trait Room: Send + Sync {
    fn get_id(&self) -> &str;
    fn get_capacity(&self) -> u32;
    fn get_type(&self) -> &str;
    fn is_suitable_for(&self, activity: &str) -> bool;
}

pub trait NotificationSender: Send + Sync {
    fn send_notification(&self, user: &User, message: &str) -> Result<(), Box<dyn Error>>;
}

pub trait ReservationRepository: Send + Sync {
    fn save(&self, reservation: Reservation) -> Result<(), Box<dyn Error>>;
    fn find_by_id(&self, id: &str) -> Result<Option<Reservation>, Box<dyn Error>>;
    fn find_conflicts(&self, room_id: &str, time_slot: &TimeSlot) -> Result<Vec<Reservation>, Box<dyn Error>>;
}
