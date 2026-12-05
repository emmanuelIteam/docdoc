## ADDED Requirements

### Requirement: Display a first-child insertion at the head of the parent's block

Le système SHALL, quand un nœud est inséré comme **premier enfant** d'une ligne X, l'afficher directement sous X, avant toutes les sous-lignes existantes de X, à une profondeur supérieure d'un niveau. La ligne insérée SHALL NOT être affichée en fin de bloc de X ni entre deux de ses sous-lignes existantes. L'ordre d'affichage persisté SHALL rester le parcours préfixe de l'arbre, avec l'id du nouvel enfant immédiatement après celui de X.

#### Scenario: A first child opens the parent's block

- **WHEN** un nœud est inséré comme premier enfant d'une ligne X qui a déjà des sous-lignes affichées
- **THEN** l'ordre affiché est la ligne X, puis la nouvelle ligne, puis les sous-lignes existantes de X

#### Scenario: The first child is displayed at the sub-task depth

- **WHEN** un nœud est inséré comme premier enfant d'une ligne X de profondeur *n*
- **THEN** la nouvelle ligne est affichée à la profondeur *n* + 1, avec X pour parent

#### Scenario: A first child under a collapsed parent is revealed

- **WHEN** un nœud est inséré comme premier enfant d'une ligne X repliée
- **THEN** X est dépliée et la nouvelle ligne est affichée directement sous X, avant les sous-lignes qui étaient masquées

#### Scenario: The persisted order lists the new child right after its parent

- **WHEN** l'insertion d'un premier enfant est persistée avec le domaine
- **THEN** l'ordre d'affichage enregistré place l'id du nouvel enfant immédiatement après celui de X, puis les autres sous-lignes de X dans leur ordre

## MODIFIED Requirements

### Requirement: Display a last-child insertion at the end of the parent's block

Le système SHALL, quand un nœud est inséré comme **dernier enfant** d'une ligne X, l'afficher après la dernière ligne affichée du bloc de X (c'est-à-dire après les sous-lignes déjà existantes de X), à une profondeur supérieure d'un niveau à celle de X.

#### Scenario: Adding a task appends it after existing sub-lines

- **WHEN** l'utilisateur ajoute une tâche (« Ajouter une tâche ») à une ligne X dont la sélection couvre le groupe et qui a déjà des sous-lignes affichées
- **THEN** la nouvelle tâche est affichée après la dernière sous-ligne de X, à la profondeur des sous-lignes de X

#### Scenario: Adding a task to an unselected line appends it after existing sub-lines

- **WHEN** l'utilisateur ajoute une tâche (« Ajouter une tâche ») à une ligne X non sélectionnée qui a déjà des sous-lignes affichées
- **THEN** la nouvelle tâche est affichée après la dernière sous-ligne de X, à la profondeur des sous-lignes de X

#### Scenario: Dropping inside a line appends it at the end of its block

- **WHEN** une ligne est déposée « dans » une ligne X lors d'un glisser-déposer
- **THEN** la ligne déposée est affichée en fin de bloc de X, à la profondeur des sous-lignes de X

### Requirement: Display a re-levelled line inside its new block

Le système SHALL, quand la hiérarchie d'une ligne change par un **placement explicite ou un réindent**, l'afficher à la position définie par sa nouvelle place dans l'arbre :

- une ligne **déposée sous** une ligne Y est affichée après le bloc de Y (après ses sous-lignes), à la même profondeur que Y ;
- une ligne **déposée au-dessus** de Y est affichée juste avant la ligne Y ;
- une ligne devenue **dernier enfant** de Y (dépôt « dans » Y, indentation sur son frère précédent) est affichée en fin de bloc de Y ;
- la **désindentation** fait de la ligne la sœur suivante de son ancien parent dans la hiérarchie : elle est affichée **après le bloc de son ancien parent**, donc après les sous-lignes qui y restent, et SHALL NOT rester affichée à l'intérieur de ce bloc.

Une ligne déplacée SHALL emmener tout son sous-arbre, dans le même ordre relatif, et le bloc déplacé SHALL être contigu.

#### Scenario: Outdenting a line displays it after the former parent's block

- **WHEN** l'utilisateur désindente une ligne X dont le parent est Y, par le raccourci `MAJ+Tab` ou par l'action de désindentation du menu
- **THEN** X devient sœur suivante de Y dans la hiérarchie et est affichée après le bloc de Y, donc après les sous-lignes de Y qui restent

#### Scenario: Outdenting the first child does not capture the other children

- **WHEN** Y a pour enfants X puis Z, et l'utilisateur désindente X
- **THEN** l'ordre affiché est : ligne Y, sous-arbre de Z, puis X (et son propre sous-arbre) — Z n'est jamais affiché sous X

#### Scenario: Indenting a line displays it at the end of the previous sibling's block

- **WHEN** l'utilisateur indente une ligne dont le frère précédent est Z
- **THEN** la ligne devient la dernière sous-ligne de Z et est affichée après la dernière ligne du bloc de Z

#### Scenario: Dropping below a line displays the moved line after its block

- **WHEN** une ligne est déposée juste en dessous de la ligne Y
- **THEN** la ligne déplacée est affichée après le bloc de Y (après ses sous-lignes), à la même profondeur que Y

#### Scenario: Dropping above a line displays the moved line just over it

- **WHEN** une ligne est déposée juste au-dessus de la ligne Y
- **THEN** la ligne déplacée est affichée juste avant la ligne Y

#### Scenario: A re-levelled line carries its subtree

- **WHEN** une ligne ayant des sous-lignes change de niveau
- **THEN** toutes ses sous-lignes sont affichées avec elle, à la suite, à leurs profondeurs relatives inchangées
