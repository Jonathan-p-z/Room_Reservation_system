use std::sync::OnceLock;

/// Flyweight: données immuables partagées entre toutes les salles d'un même type.
#[derive(Debug)]
pub struct RoomTypeInfo {
    pub name: &'static str,
    pub suitable_activities: &'static [&'static str],
}

impl RoomTypeInfo {
    pub fn is_activity_supported(&self, activity: &str) -> bool {
        self.suitable_activities
            .iter()
            .any(|a| a.eq_ignore_ascii_case(activity))
    }
}

pub fn classroom_type() -> &'static RoomTypeInfo {
    static INFO: OnceLock<RoomTypeInfo> = OnceLock::new();
    INFO.get_or_init(|| RoomTypeInfo {
        name: "Salle de classe",
        suitable_activities: &["lecture", "exam"],
    })
}

pub fn conference_room_type() -> &'static RoomTypeInfo {
    static INFO: OnceLock<RoomTypeInfo> = OnceLock::new();
    INFO.get_or_init(|| RoomTypeInfo {
        name: "Salle de conférence",
        suitable_activities: &["meeting", "presentation"],
    })
}

pub fn lab_type() -> &'static RoomTypeInfo {
    static INFO: OnceLock<RoomTypeInfo> = OnceLock::new();
    INFO.get_or_init(|| RoomTypeInfo {
        name: "Laboratoire",
        suitable_activities: &["experiment", "practical_work"],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flyweight_instances_are_shared() {
        let a = classroom_type() as *const RoomTypeInfo;
        let b = classroom_type() as *const RoomTypeInfo;
        assert_eq!(a, b);
    }
}
