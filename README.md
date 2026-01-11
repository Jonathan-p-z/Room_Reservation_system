# Room Reservation System (Rust)

Mini-projet de **réservation de salles** en Rust, conçu pour illustrer une architecture propre (traits + services) et l’application de plusieurs **patrons de conception** (créationnels, comportementaux et structurels).

Le projet fournit une démonstration console (`cargo run`) avec :
- création de salles via une Factory,
- validation de réservation via des Strategies (pipeline de règles),
- réservation d’un **groupe** de salles (Composite),
- intégration simulée d’un **calendrier externe** via un Adapter,
- journalisation centralisée via un **Logger Singleton**.

---

## Objectifs pédagogiques

- Mettre en pratique la POO (interfaces/implémentations) en Rust avec des `trait`.
- Améliorer l’architecture en appliquant des patterns concrets.
- Garder un code testable, extensible et lisible.

---

## Fonctionnalités

- **Réserver une salle** pour un utilisateur sur un créneau.
- **Détecter les conflits** (chevauchement de créneaux pour une même salle).
- **Notifier l’utilisateur** (exemples : Email + SMS).
- **Valider les demandes** via un pipeline de règles (créneau valide, capacité, activité adaptée, conflits, etc.).
- **Réserver un groupe de salles** en une seule opération (all-or-nothing).
- **Adapter un calendrier externe simulé** (optionnel) pour vérifier la disponibilité.

---

## Stack technique

- Langage : **Rust** (edition **2024**)
- Dépendances :
  - `chrono` : gestion des dates/créneaux
  - `uuid` : génération d’IDs de réservation

Voir [Cargo.toml](Cargo.toml).

---

## Architecture (vue d’ensemble)

Le code est séparé en trois couches simples :

1. **Modèle** (données)
   - `User`, `TimeSlot`, `Reservation`, `ReservationRequest`, `ReservationStatus`
   - Fichier : [src/models.rs](src/models.rs)

2. **Contrats** (interfaces via `trait`)
   - `Room`, `ReservationRepository`, `NotificationSender`
   - Fichier : [src/interfaces.rs](src/interfaces.rs)

3. **Implémentations & services**
   - Salles concrètes + repository mémoire + notifiers : [src/implementations.rs](src/implementations.rs)
   - Orchestration métier : `ReservationManager` dans [src/service.rs](src/service.rs)

Le binaire de démo est dans [src/main.rs](src/main.rs).

---

## Patrons de conception utilisés

### 1) Singleton — Logger global

**Problème résolu** : éviter de passer une instance de logger partout tout en garantissant une seule instance.

- Implémentation : [src/logger.rs](src/logger.rs)
- Usage : `Logger::global().info(...)` (ex: [src/service.rs](src/service.rs))

Configuration :
- Variable d’environnement `RRS_LOG_LEVEL` ∈ `error|warn|info|debug`.

---

### 2) Flyweight — infos immuables partagées par type de salle

**Problème résolu** : centraliser et partager des informations immuables (nom du type, activités supportées) entre toutes les salles d’un même type.

- Flyweights : [src/flyweight.rs](src/flyweight.rs)
- Intégration dans les salles : champs `type_info: &'static RoomTypeInfo` dans [src/implementations.rs](src/implementations.rs)

---

### 3) Factory / Factory Method — création des salles

**Problème résolu** : centraliser la construction des `Room` (évite des `match`/constructeurs dispersés dans l’application).

- `RoomKind` + `DefaultRoomFactory` : [src/room_factory.rs](src/room_factory.rs)
- Usage dans la démo : [src/main.rs](src/main.rs)

---

### 4) Strategy — validation des réservations

**Problème résolu** : rendre la validation extensible (ajouter/retirer des règles sans toucher au service principal).

- Contrat : `ReservationValidationStrategy`
- Implémentations :
  - `TimeSlotOrderStrategy`
  - `CapacityStrategy`
  - `ActivitySuitabilityStrategy`
  - `NoConflictStrategy`
  - `CalendarAvailabilityStrategy` (si calendrier)
  - `ValidationPipeline` (composition)
- Fichier : [src/validation.rs](src/validation.rs)

Intégration :
- `ReservationManager` reçoit une strategy (par défaut `standard_validation()`) : [src/service.rs](src/service.rs)

---

### 5) Composite — groupe de salles réservables

**Problème résolu** : manipuler un ensemble de salles comme une “salle unique” et réserver en une opération.

- Structure `RoomGroup` : [src/composite.rs](src/composite.rs)
- Méthode `book_room_group` (all-or-nothing) : [src/service.rs](src/service.rs)
- Exemple dans la démo : [src/main.rs](src/main.rs)

---

### 6) Adapter (optionnel) — intégration d’un calendrier externe simulé

**Problème résolu** : intégrer une API externe dont l’interface n’est pas compatible avec le projet.

- Interface cible : `Calendar`
- API simulée : `ExternalCalendarApi`
- Adapter : `CalendarAdapter`
- Fichier : [src/calendar_adapter.rs](src/calendar_adapter.rs)

Couplage avec la Strategy :
- `CalendarAvailabilityStrategy` dans [src/validation.rs](src/validation.rs)

---

## Démonstration (CLI)

La démo console exécute plusieurs scénarios :

1. Réservation d’une salle de classe
2. Réservation d’une salle de conférence sur le même créneau
3. Réservation de la salle de classe à nouveau (conflit)
4. Tentative de réservation d’un groupe (Composite)
5. Réservation avec calendrier externe (Adapter + Strategy)

L’affichage console est centralisé dans :
- [src/ui.rs](src/ui.rs)

---

## Installation & exécution

### Pré-requis

- Rust installé (via rustup)

### Lancer l’application

```bash
cargo run
```

### Changer le niveau de logs

PowerShell :
```powershell
$env:RRS_LOG_LEVEL = "debug"
cargo run
```

Ou en une ligne :
```powershell
$env:RRS_LOG_LEVEL = "warn"; cargo run
```

---

## Tests

Le projet contient quelques tests unitaires (ex: singleton, factory, stratégie, adapter).

```bash
cargo test
```

---

## Structure du projet

```text
.
├─ Cargo.toml
├─ Cargo.lock
├─ Documentation.docx
├─ src/
│  ├─ main.rs
│  ├─ models.rs
│  ├─ interfaces.rs
│  ├─ implementations.rs
│  ├─ service.rs
│  ├─ validation.rs
│  ├─ room_factory.rs
│  ├─ flyweight.rs
│  ├─ composite.rs
│  ├─ calendar_adapter.rs
│  ├─ logger.rs
│  └─ ui.rs
└─ target/
```

---

## Notes (Windows / Git)

Si tu vois un warning du type :

> `LF will be replaced by CRLF the next time Git touches it`

C’est un avertissement lié aux **fins de ligne** (LF vs CRLF). Ça n’empêche pas le code de fonctionner.

Optionnel (recommandé) : ajouter un `.gitattributes` pour standardiser les fins de ligne (souvent `eol=lf`, pratique pour Rust).

---

## Pistes d’amélioration

- Ajouter un vrai stockage (fichier/DB) au lieu de `InMemoryReservationRepository`.
- Ajouter une interface CLI interactive (menu, saisie utilisateur).
- Gérer l’annulation/modification de réservation.
- Implémenter des politiques de validation différentes selon le type de salle ou le rôle utilisateur.

---

