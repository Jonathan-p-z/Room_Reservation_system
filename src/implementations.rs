use crate::interfaces::{Room, NotificationSender, ReservationRepository};
use crate::models::{Reservation, User, TimeSlot};
use crate::flyweight::{self, RoomTypeInfo};
use std::collections::HashMap;
use std::sync::{Mutex, Arc};
use std::error::Error;
use crate::logger::Logger;

#[allow(dead_code)]
pub struct Classroom {
    pub id: String,
    pub capacity: u32,
    pub has_projector: bool,
    type_info: &'static RoomTypeInfo,
}

impl Classroom {
    pub fn new(id: impl Into<String>, capacity: u32, has_projector: bool) -> Self {
        Self {
            id: id.into(),
            capacity,
            has_projector,
            type_info: flyweight::classroom_type(),
        }
    }
}

impl Room for Classroom {
    fn get_id(&self) -> &str { &self.id }
    fn get_capacity(&self) -> u32 { self.capacity }
    fn get_type(&self) -> &str { self.type_info.name }
    fn is_suitable_for(&self, activity: &str) -> bool {
        let _ = self.has_projector;
        self.type_info.is_activity_supported(activity)
    }
}

#[allow(dead_code)]
pub struct ConferenceRoom {
    pub id: String,
    pub capacity: u32,
    pub has_video_conf: bool,
    type_info: &'static RoomTypeInfo,
}

impl ConferenceRoom {
    pub fn new(id: impl Into<String>, capacity: u32, has_video_conf: bool) -> Self {
        Self {
            id: id.into(),
            capacity,
            has_video_conf,
            type_info: flyweight::conference_room_type(),
        }
    }
}

impl Room for ConferenceRoom {
    fn get_id(&self) -> &str { &self.id }
    fn get_capacity(&self) -> u32 { self.capacity }
    fn get_type(&self) -> &str { self.type_info.name }
    fn is_suitable_for(&self, activity: &str) -> bool {
        let _ = self.has_video_conf;
        self.type_info.is_activity_supported(activity)
    }
}

#[allow(dead_code)]
pub struct Lab {
    pub id: String,
    pub capacity: u32,
    pub equipment_type: String,
    type_info: &'static RoomTypeInfo,
}

impl Lab {
    pub fn new(id: impl Into<String>, capacity: u32, equipment_type: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            capacity,
            equipment_type: equipment_type.into(),
            type_info: flyweight::lab_type(),
        }
    }
}

impl Room for Lab {
    fn get_id(&self) -> &str { &self.id }
    fn get_capacity(&self) -> u32 { self.capacity }
    fn get_type(&self) -> &str { self.type_info.name }
    fn is_suitable_for(&self, activity: &str) -> bool {
        let _ = &self.equipment_type;
        self.type_info.is_activity_supported(activity)
    }
}

#[allow(dead_code)]
pub struct EmailNotifier;
impl NotificationSender for EmailNotifier {
    fn send_notification(&self, user: &User, message: &str) -> Result<(), Box<dyn Error>> {
        Logger::global().info("Notification Email envoyée");
        println!(" [EMAIL] À : {} <{}>\n   Message : {}", user.name, user.email, message);
        Ok(())
    }
}

#[allow(dead_code)]
pub struct SmsNotifier;
impl NotificationSender for SmsNotifier {
    fn send_notification(&self, user: &User, message: &str) -> Result<(), Box<dyn Error>> {
        Logger::global().info("Notification SMS envoyée");
        println!(" [SMS] À : {}\n   Message : {}", user.name, message);
        Ok(())
    }
}

#[allow(dead_code)]
pub struct InMemoryReservationRepository {
    storage: Arc<Mutex<HashMap<String, Reservation>>>,
}

impl InMemoryReservationRepository {
    pub fn new() -> Self {
        Self {
            storage: Arc::new(Mutex::new(HashMap::new())),
        }
    }
}

impl ReservationRepository for InMemoryReservationRepository {
    fn save(&self, reservation: Reservation) -> Result<(), Box<dyn Error>> {
        Logger::global().debug("Sauvegarde réservation en mémoire");
        let mut store = self.storage.lock().unwrap();
        store.insert(reservation.id.clone(), reservation);
        Ok(())
    }

    fn find_by_id(&self, id: &str) -> Result<Option<Reservation>, Box<dyn Error>> {
        let store = self.storage.lock().unwrap();
        Ok(store.get(id).cloned())
    }

    fn find_conflicts(&self, room_id: &str, time_slot: &TimeSlot) -> Result<Vec<Reservation>, Box<dyn Error>> {
        let store = self.storage.lock().unwrap();
        let conflicts = store.values()
            .filter(|r| {
                r.room_id == room_id &&
                r.time_slot.start < time_slot.end &&
                r.time_slot.end > time_slot.start
            })
            .cloned()
            .collect();
        Ok(conflicts)
    }
}
