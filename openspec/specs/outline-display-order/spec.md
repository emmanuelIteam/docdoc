# outline-display-order Specification

## Purpose
L'ordre vertical des lignes de l'outline : un parcours préfixe de l'arbre des tâches, persisté sous forme de liste plate pour rester lisible par les sauvegardes et les anciens serveurs.

## Requirements

### Requirement: Display the outline as a depth-first sequence of depth-annotated lines

Le système SHALL rendre l'outline d'un domaine comme une **suite plate** de lignes, chaque ligne portant explicitement sa profondeur hiérarchique (`data-depth`) et l'identifiant de son parent (`data-parent`, vide pour un projet racine). La position verticale d'une ligne SHALL être celle du **parcours préfixe de l'arbre** : chaque ligne est immédiatement suivie de ses sous-lignes, et le bloc d'une ligne se termine à la première ligne suivante de profondeur inférieure ou égale. Chaque ligne SHALL être visuellement indentée d'un niveau par profondeur. Sur un écran de 640 px de large ou moins, les lignes de premier rang SHALL pouvoir être désindentées de 1 rem, comme décrit par l'exigence **Réduire la marge gauche des lignes de premier rang sur écran étroit** de la capacité `project-outliner` : toutes les autres lignes restent indentées de *n* niveaux par rapport au bord de l'outline. Une ligne SHALL NOT être affichée entre une tâche et ses propres sous-tâches : les sous-lignes d'une ligne sont donc toujours contiguës et identifiables à la fois par la **chaîne des parents** (`data-parent`) et par l'ordre d'affichage.

#### Scenario: Each rendered line carries its depth
- **WHEN** une ligne de l'outline est rendue
- **THEN** l'élément de cette ligne porte sa profondeur hiérarchique (0 pour un projet de niveau 1, 1 pour une tâche, etc.)

#### Scenario: Each rendered line carries its parent
- **WHEN** une ligne de l'outline est rendue
- **THEN** l'élément de cette ligne porte l'identifiant de son parent (`data-parent`, vide pour un projet racine)

#### Scenario: Indentation follows the depth
- **WHEN** une ligne de profondeur *n* est affichée
- **THEN** elle est indentée de *n* niveaux par rapport au bord de l'outline, quel que soit son emplacement dans le document — sauf, sur un écran de 640 px de large ou moins, les lignes de premier rang, désindentées de 1 rem

#### Scenario: A line's sub-lines immediately follow it
- **WHEN** une ligne X a des sous-lignes affichées
- **THEN** sa ligne est immédiatement suivie de la première de ses sous-lignes, et celles-ci forment une plage contiguë qui s'achève à la première ligne de profondeur inférieure ou égale à celle de X

#### Scenario: A task's sub-lines are never displayed under another task
- **WHEN** l'outline affiche une ligne X puis, plus bas, une ligne dont la chaîne des parents ne contient pas la ligne la plus proche de profondeur inférieure
- **THEN** ce cas ne se produit pas : la ligne la plus proche de profondeur inférieure est toujours son parent réel

### Requirement: Display a newly inserted sibling after the reference line's block

Le système SHALL, quand un nœud est inséré comme **frère suivant** d'une ligne X, l'afficher **après la dernière ligne du bloc affiché de X** — donc après ses sous-lignes lorsqu'elle en a, directement sous elle lorsqu'elle n'en a pas — à la même profondeur que X. La nouvelle ligne SHALL NOT être affichée entre X et ses sous-lignes.

#### Scenario: Insert below a leaf line
- **WHEN** une ligne X sans sous-ligne et un nœud est inséré comme frère suivant de X
- **THEN** la nouvelle ligne est affichée directement sous la ligne X, même profondeur

#### Scenario: Insert below a line that has expanded sub-lines
- **WHEN** une ligne X possède des sous-lignes dépliées et qu'un nœud est inséré comme frère suivant de X
- **THEN** l'ordre affiché est : ligne X, sous-lignes de X, puis la nouvelle ligne (même profondeur que X)

#### Scenario: Insert below a line whose sub-lines are collapsed
- **WHEN** une ligne X possède des sous-lignes repliées et qu'un nœud est inséré comme frère suivant de X
- **THEN** la nouvelle ligne est affichée directement sous la ligne X, même profondeur, et les sous-lignes de X restent repliées ; si X est ensuite dépliée, ses sous-lignes s'affichent entre X et la nouvelle ligne

#### Scenario: The inserted line carries the following lines down
- **WHEN** une ligne est insérée comme frère suivant d'une ligne X qui a des sous-lignes
- **THEN** les sous-lignes de X ne changent ni de parent ni d'ordre : seule la nouvelle ligne, elle-même, est insérée après elles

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

### Requirement: Persist and repair the outline display order

Le système SHALL persister avec chaque domaine l'ordre d'affichage de ses lignes (liste d'ids de nœuds) et SHALL le **réécrire depuis l'arbre** à chaque mutation et avant chaque écriture, sous la forme du parcours préfixe. Cet ordre persisté SHALL NOT pouvoir placer une ligne entre une tâche et ses sous-tâches. Un document persisté dont l'ordre est absent, incomplet, contient des doublons ou des ids inconnus, ou est entrelacé SHALL être affiché dans le parcours préfixe de l'arbre ; aucune ligne existante ne SHALL disparaître de l'affichage à cause d'un ordre incomplet, et aucune sous-ligne d'une tâche ne SHALL être affichée sous une autre tâche.

#### Scenario: A document without a display order is displayed in canonical order
- **WHEN** un domaine persisté avant cette évolution (sans ordre d'affichage) est chargé
- **THEN** ses lignes sont affichées dans l'ordre hiérarchique canonique, chaque sous-ligne sous son parent

#### Scenario: An interleaved stored order is repaired
- **WHEN** un domaine persisté contient un ordre d'affichage qui place une ligne entre une tâche et ses sous-lignes
- **THEN** le rendu affiche les sous-lignes de cette tâche juste après elle, et l'ordre réécrit à la prochaine écriture est le parcours préfixe

#### Scenario: An order entry for a deleted node is ignored
- **WHEN** l'ordre d'affichage référence un id de nœud qui n'existe plus dans l'outline
- **THEN** cette entrée est ignorée et le rendu ne comporte pas de ligne vide

#### Scenario: A node missing from the display order is still displayed
- **WHEN** un nœud de l'outline est absent de l'ordre d'affichage enregistré
- **THEN** il est tout de même affiché, à sa place dans le parcours de l'arbre, et jamais masqué

#### Scenario: The display order survives re-renders
- **WHEN** l'outline est re-rendue après une action sur une ligne (statut, repli, renommage, révélation d'une ancre)
- **THEN** l'ordre d'affichage des lignes reste identique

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
