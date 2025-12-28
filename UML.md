# UML Diagrams

## Class Diagram

```mermaid
classDiagram
    class Room {
        <<interface>>
        +get_id() String
        +get_capacity() u32
        +get_type() String
        +is_suitable_for(activity: String) bool
    }

    class Classroom {
        +id: String
        +capacity: u32
        +has_projector: bool
    }

    class ConferenceRoom {
        +id: String
        +capacity: u32
        +has_video_conf: bool
    }

    class Lab {
        +id: String
        +capacity: u32
        +equipment_type: String
    }

    Room <|.. Classroom
    Room <|.. ConferenceRoom
    Room <|.. Lab

    class NotificationSender {
        <<interface>>
        +send_notification(user: User, message: String) Result
    }

    class EmailNotifier {
    }

    class SmsNotifier {
    }

    NotificationSender <|.. EmailNotifier
    NotificationSender <|.. SmsNotifier

    class ReservationRepository {
        <<interface>>
        +save(reservation: Reservation) Result
        +find_by_id(id: String) Option~Reservation~
        +find_conflicts(room_id: String, time_slot: TimeSlot) Vec~Reservation~
    }

    class InMemoryReservationRepository {
        -storage: HashMap
    }

    ReservationRepository <|.. InMemoryReservationRepository

    class ReservationManager {
        -repository: Arc~ReservationRepository~
        -notifiers: Vec~Arc~NotificationSender~~
        +book_room(user: User, room: Room, time_slot: TimeSlot) Result
    }

    ReservationManager --> ReservationRepository
    ReservationManager --> NotificationSender
    ReservationManager ..> Room : uses
    ReservationManager ..> User : uses
    ReservationManager ..> Reservation : creates
```

## Sequence Diagram (Booking Process)

```mermaid
sequenceDiagram
    participant Client
    participant Manager as ReservationManager
    participant Repo as ReservationRepository
    participant Notifier as NotificationSender

    Client->>Manager: book_room(user, room, time_slot)
    activate Manager
    
    Manager->>Repo: find_conflicts(room_id, time_slot)
    activate Repo
    Repo-->>Manager: [] (No conflicts)
    deactivate Repo

    Manager->>Manager: Create Reservation Object

    Manager->>Repo: save(reservation)
    activate Repo
    Repo-->>Manager: Ok
    deactivate Repo

    loop For each notifier
        Manager->>Notifier: send_notification(user, message)
        activate Notifier
        Notifier-->>Manager: Ok
        deactivate Notifier
    end

    Manager-->>Client: Ok(Reservation)
    deactivate Manager
```
