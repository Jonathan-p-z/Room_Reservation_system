# Architecture et Principes SOLID

Ce document explique les choix d'architecture que nous avons faits pour le système de réservation. L'objectif n'était pas seulement de faire fonctionner le code, mais de le rendre maintenable et évolutif sur le long terme en suivant les principes SOLID.

Voici comment cela se traduit concrètement dans le code :

## 1. SRP : Chacun son métier (Single Responsibility)
L'idée est simple : un module ne doit avoir qu'une seule raison d'exister et de changer. Nous avons découpé le code pour éviter les "God Objects" qui font tout.

*   **`ReservationManager`** : C'est le chef d'orchestre. Il gère uniquement la logique (vérifier les dates, valider). Il ne sait pas comment on envoie un email ni comment on stocke les données.
*   **`InMemoryReservationRepository`** : Son seul travail est de stocker les données. Si demain on passe sur une base SQL, c'est le seul fichier qu'on touchera.
*   **`EmailNotifier` / `SmsNotifier`** : Ils ne font que de la mise en forme et de l'envoi de messages.

## 2. OCP : Facile à étendre, pas besoin de casser (Open/Closed)
On doit pouvoir ajouter des fonctionnalités sans modifier le code qui marche déjà.

*   **Ajout de salles** : Si on veut ajouter un type "Auditorium", on crée juste une nouvelle structure qui implémente `Room`. On n'a pas besoin d'aller modifier le code du `ReservationManager`.
*   **Nouvelles notifications** : Pour ajouter des notifications Slack ou Discord, on crée une nouvelle classe, on l'ajoute à la liste au démarrage, et c'est tout. Le cœur du système reste intact.

## 3. LSP : Pas de mauvaises surprises (Liskov Substitution)
On doit pouvoir utiliser n'importe quel type de salle ou de notification de manière interchangeable sans que le système ne plante.

*   Dans notre code, le `ReservationManager` manipule des objets `Room`. Qu'on lui donne une `Classroom`, une `ConferenceRoom` ou un `Lab`, il s'en fiche. Il n'a pas besoin de faire des `if (type == Classroom)` partout. Toutes les salles respectent le même contrat, donc elles sont interchangeables.

## 4. ISP : Des contrats précis (Interface Segregation)
On évite les interfaces énormes qui forcent à implémenter des méthodes inutiles.

*   Au lieu d'avoir une interface géante `SystemManager`, on a découpé :
    *   `Room` pour les infos de la salle.
    *   `NotificationSender` juste pour l'envoi.
    *   `ReservationRepository` juste pour la sauvegarde.
*   Cela rend le code plus léger : chaque module ne dépend que de ce qu'il utilise vraiment.

## 5. DIP : Indépendance des détails techniques (Dependency Inversion)
Le cœur du métier (la logique) ne doit pas dépendre des détails techniques (la base de données, l'API d'envoi de mails).

*   Notre `ReservationManager` (Haut niveau) ne dépend pas directement de `InMemoryReservationRepository` (Bas niveau).
*   Il dépend de l'interface `ReservationRepository`.
*   **L'avantage ?** On peut remplacer notre stockage mémoire par PostgreSQL, MongoDB ou des fichiers JSON sans changer une seule ligne de la logique métier. Tout se décide au moment de l'assemblage dans le `main.rs`.

---

## Les "Design Patterns" utilisés

Pour mettre tout ça en musique, nous avons utilisé quelques modèles classiques :

*   **Strategy** : Pour les notifications. On définit une stratégie générale ("Envoyer une notif") et on peut changer la méthode concrète (Email, SMS) à la volée.
*   **Repository** : Pour isoler la base de données du reste du code.
*   **Dependency Injection** : C'est ce qu'on fait dans le `main.rs`. On crée nos outils (repo, notifiers) et on les donne au Manager. C'est ce qui rend le code facile à tester.
