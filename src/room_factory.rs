use crate::interfaces::Room;
use crate::implementations::{Classroom, ConferenceRoom, Lab};

#[derive(Debug, Clone)]
pub enum RoomKind {
    Classroom { has_projector: bool },
    ConferenceRoom { has_video_conf: bool },
    Lab { equipment_type: String },
}

pub trait RoomFactory: Send + Sync {
    fn create_room(&self, id: impl Into<String>, capacity: u32, kind: RoomKind) -> Box<dyn Room>;
}

pub struct DefaultRoomFactory;

impl RoomFactory for DefaultRoomFactory {
    fn create_room(&self, id: impl Into<String>, capacity: u32, kind: RoomKind) -> Box<dyn Room> {
        match kind {
            RoomKind::Classroom { has_projector } => Box::new(Classroom::new(id, capacity, has_projector)),
            RoomKind::ConferenceRoom { has_video_conf } => {
                Box::new(ConferenceRoom::new(id, capacity, has_video_conf))
            }
            RoomKind::Lab { equipment_type } => Box::new(Lab::new(id, capacity, equipment_type)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn factory_creates_rooms() {
        let factory = DefaultRoomFactory;
        let room = factory.create_room(
            "A",
            10,
            RoomKind::ConferenceRoom {
                has_video_conf: true,
            },
        );
        assert_eq!(room.get_id(), "A");
        assert_eq!(room.get_capacity(), 10);
        assert_eq!(room.get_type(), "Salle de conférence");
    }
}
