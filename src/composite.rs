use crate::interfaces::Room;

/// Composite: un groupe de salles traitable comme une unité.
pub struct RoomGroup {
    id: String,
    rooms: Vec<Box<dyn Room>>,
}

impl RoomGroup {
    pub fn new(id: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            rooms: Vec::new(),
        }
    }

    pub fn add_room(&mut self, room: Box<dyn Room>) {
        self.rooms.push(room);
    }

    pub fn rooms(&self) -> &[Box<dyn Room>] {
        &self.rooms
    }
}

impl Room for RoomGroup {
    fn get_id(&self) -> &str {
        &self.id
    }

    fn get_capacity(&self) -> u32 {
        self.rooms.iter().map(|r| r.get_capacity()).sum()
    }

    fn get_type(&self) -> &str {
        "Groupe de salles"
    }

    fn is_suitable_for(&self, activity: &str) -> bool {
        self.rooms.iter().all(|r| r.is_suitable_for(activity))
    }
}
