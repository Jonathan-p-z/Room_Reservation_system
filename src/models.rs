#![allow(dead_code)]

use chrono::{DateTime, Utc};

#[derive(Debug, Clone)]
pub struct User {
    pub id: String,
    pub name: String,
    pub email: String,
}

#[derive(Debug, Clone)]
pub struct TimeSlot {
    pub start: DateTime<Utc>,
    pub end: DateTime<Utc>,
}

#[derive(Debug, Clone)]
pub struct Reservation {
    pub id: String,
    pub room_id: String,
    pub user_id: String,
    pub time_slot: TimeSlot,
    pub status: ReservationStatus,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ReservationStatus {
    Pending,
    Confirmed,
    Cancelled,
}
