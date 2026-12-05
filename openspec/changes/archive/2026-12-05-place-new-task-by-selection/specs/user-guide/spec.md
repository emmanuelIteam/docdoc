## ADDED Requirements

### Requirement: Documenter la place de la nouvelle sous-tâche selon la sélection

Le système SHALL documenter dans la page « Aide » la place de la ligne créée par l'action `+` du menu d'une ligne : en fin de la liste des sous-tâches quand la tâche mère est sélectionnée avec ses sous-tâches, et en tête de cette liste — juste sous la tâche mère — quand seule la tâche mère est sélectionnée. Cette documentation SHALL tenir dans la section « Ajouter une sous-tâche », rester entièrement lisible sans JavaScript et ne rien tronquer.

#### Scenario: The guide explains the group insertion

- **WHEN** la page « Aide » est rendue
- **THEN** elle indique qu'une sous-tâche ajoutée alors que la tâche mère et ses sous-tâches sont sélectionnées est placée après ces sous-tâches

#### Scenario: The guide explains the head-only insertion

- **WHEN** la page « Aide » est rendue
- **THEN** elle indique qu'une sous-tâche ajoutée alors que seule la tâche mère est sélectionnée est placée juste sous elle, avant ses sous-tâches existantes

#### Scenario: The placement rule is readable without JavaScript

- **WHEN** la page « Aide » est affichée alors que `app.js` ne s'exécute pas
- **THEN** la règle de place de la nouvelle sous-tâche reste entièrement affichée dans la section « Ajouter une sous-tâche »
