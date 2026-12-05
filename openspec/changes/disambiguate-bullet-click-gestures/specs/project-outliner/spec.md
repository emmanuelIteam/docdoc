# Spec Delta

## MODIFIED Requirements

### Requirement: Toggle collapse on double-click
The system SHALL allow a line that has children to be collapsed or expanded by quickly double-clicking its selection button: two clicks on the same button less than one second apart. A second click that arrives one second or more after the previous click on the same button SHALL NOT collapse or expand the line; it is a selection click.

#### Scenario: Double-click collapses a node
- **WHEN** the user double-clicks the selection button of an expanded node that has children
- **THEN** the node is collapsed and its children are hidden

#### Scenario: Double-click expands a node
- **WHEN** the user double-clicks the selection button of a collapsed node that has children
- **THEN** the node is expanded and its children become visible

#### Scenario: Double-click on a leaf does nothing
- **WHEN** the user double-clicks the selection button of a node that has no children
- **THEN** the node's state is unchanged

#### Scenario: A slow second click does not collapse the line
- **WHEN** the user clicks the selection button of a line and clicks it again one second or more after the previous click
- **THEN** the line is neither collapsed nor expanded, and the second click is handled as a selection click

## ADDED Requirements

### Requirement: Treat a slow repeat click as a selection click

Le système SHALL interpréter un second clic sur le bouton de sélection d'une ligne, survenant une seconde ou plus après le clic précédent sur ce même bouton, comme un clic de sélection : il applique le cycle de sélection (groupe ⇄ tête seule) et SHALL NOT replier ni déplier la ligne, quel que soit l'écart entre les deux clics au-delà d'une seconde.

#### Scenario: Un second clic lent réduit la sélection à la tête
- **WHEN** une ligne et ses sous-lignes sont sélectionnées et que l'utilisateur clique de nouveau sur le bouton de sélection de la tête une seconde ou plus après le clic précédent
- **THEN** seule la tête reste sélectionnée, ses sous-lignes sont désélectionnées, et la ligne n'est ni repliée ni dépliée

#### Scenario: Un second clic lent ré-élargit la sélection au groupe
- **WHEN** seule la tête est sélectionnée et que l'utilisateur clique de nouveau sur son bouton de sélection une seconde ou plus après le clic précédent
- **THEN** la tête et toutes ses sous-lignes sont de nouveau sélectionnées, et la ligne n'est ni repliée ni dépliée
