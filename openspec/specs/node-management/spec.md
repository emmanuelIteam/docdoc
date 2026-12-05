# node-management Specification

## Purpose
TBD - created by archiving change add-projects-outliner. Update Purpose after archive.

## Requirements

### Requirement: Create a node

The system SHALL allow the user to create a new project as a level-1 line by adding a sibling to an existing level-1 line, and a new task or subtask as a child of an existing line, and SHALL reveal the newly created line immediately. When a child is created from the line's context menu, the system SHALL open the new line in edit mode with its default title `Nouvelle tâche` selected, so that typing replaces it. The place of that new child among the head line's sub-tasks SHALL follow the line's live selection: when the head line is selected together with at least one of its sub-lines, the child SHALL be inserted as the **last** sub-task, after every existing sub-line; when the head line alone is selected and none of its sub-lines is selected, the child SHALL be inserted as the **first** sub-task, immediately after the head line and before its existing sub-lines; when the line is not selected, the child SHALL be inserted as the **last** sub-task, as before. A domain SHALL already hold a default project when it is created (see "Keep at least one project line"). The system SHALL also allow the user to create a new project from the add control of the domain page. That new level-1 line SHALL be inserted at the head of the outline — before every other line, including the sub-lines of the former first project — and at the head of the persisted display order. It SHALL be opened in edit mode with its whole default title `Nouveau projet` selected, so that the first keystroke replaces it, and it SHALL be brought into view when the page is scrolled. A single activation of the control SHALL create at most one project.

#### Scenario: Create a new project

- **WHEN** the user creates a new project
- **THEN** a new level-1 line is added to the outline

#### Scenario: Create a project from a root line

- **WHEN** the user presses Enter on a level-1 line
- **THEN** a new level-1 line is inserted right after it, at the same level

#### Scenario: Create a project from the domain page

- **WHEN** the user activates the add control of a domain page
- **THEN** a new level-1 line titled `Nouveau projet` is inserted before every other line of the outline

#### Scenario: The new project is inserted above a project that has sub-lines

- **WHEN** the first line of the domain has sub-lines and the user activates the add control
- **THEN** the new level-1 line appears above the former first project and above all of its sub-lines

#### Scenario: The new project opens its title for naming

- **WHEN** the add control of a domain page has created a project
- **THEN** that line is opened in edit mode with its whole default title selected, so that typing replaces `Nouveau projet`

#### Scenario: The head position persists after a reload

- **WHEN** a project created from the domain page has been named, and the page is reloaded
- **THEN** that project is still the first line of the outline, before the projects and sub-lines that preceded it

#### Scenario: A double activation creates a single project

- **WHEN** the user activates the add control twice before the first creation has completed
- **THEN** exactly one project is created

#### Scenario: Create a child node

- **WHEN** the user invokes the add-child action on a line
- **THEN** a new line is inserted nested beneath that line

#### Scenario: Creating a child node reveals it

- **WHEN** a child node is created under an expanded line
- **THEN** the new child line is displayed immediately

#### Scenario: Creating a child from the context menu opens its title for naming

- **WHEN** a line is selected, its context menu is open, and the user clicks the "+" action
- **THEN** a child line titled `Nouvelle tâche` is created, opened in edit mode with the whole title selected, so typing replaces the default title

#### Scenario: Creating a child under a collapsed line reveals it

- **WHEN** the user clicks the "+" action on a collapsed line
- **THEN** that line is expanded and the new child line is displayed immediately

#### Scenario: Adding a task to a group selection appends it after the sub-tasks

- **WHEN** a line X is selected with at least one of its sub-lines, X already has sub-lines, and the user clicks the "+" action of X
- **THEN** the new child is inserted as the last sub-task of X, after every existing sub-line of X

#### Scenario: Adding a task to a head-only selection inserts it first

- **WHEN** a line X is selected alone — none of its sub-lines is selected — X already has sub-lines, and the user clicks the "+" action of X
- **THEN** the new child is inserted as the first sub-task of X, displayed immediately under X and before its existing sub-lines

#### Scenario: Adding a task to an unselected line appends it

- **WHEN** a line X is not selected, X already has sub-lines, and the user clicks the "+" action of X
- **THEN** the new child is inserted as the last sub-task of X, as before this change

#### Scenario: The head-only insertion is persisted

- **WHEN** a sub-task inserted first under a head-only selection has been named, and the page is reloaded
- **THEN** that line is still the first sub-task of X, before the sub-lines that preceded it

### Requirement: Rename a node

The system SHALL allow the user to edit the title of an existing node. A click on an inline task link inside the title SHALL follow the link and SHALL NOT open the rename field; renaming SHALL remain available by clicking the title outside the link, by clicking the line's free space, or from the line's context menu. Editing SHALL be a continuous, anchored mode: the edited line SHALL remain identifiable for the whole edit through a persistent visual state distinct from hover and from selection. The line SHALL keep at least the height of its displayed title and SHALL NOT collapse a title that wraps over several lines into a single line: the edit field SHALL wrap the text as the title did, and the lines below SHALL NOT move when the field opens or closes, except that a title whose source is longer than its displayed label may grow. The caret SHALL stay on the visual line the user clicked. Leaving the field without a structural action SHALL update the line in place, without re-rendering the outline and without moving the other lines; saving SHALL be allowed to complete in the background. A commit SHALL NOT replace an edit field opened later: a field already open SHALL keep its content and its focus even when an earlier edit's save completes after it opened. On a touch device, the on-screen keyboard appearing or disappearing SHALL move the edited line at most once, and only when the line is not visible above the keyboard: a line already visible SHALL stay where it is, and a line hidden by the keyboard SHALL be brought just above it in a single continuous movement. Closing the field SHALL NOT scroll the page back to its previous position.

#### Scenario: Edit a node title

- **WHEN** the user edits the title of a node
- **THEN** the node title is updated and displayed with the new text

#### Scenario: Caret opens at the click position

- **WHEN** the user clicks a line's title outside an inline task link to rename it
- **THEN** the edit field opens with the caret at the position of the click within the title, and the title is not selected

#### Scenario: Clicking a task link follows it

- **WHEN** the user clicks an inline task link inside a title
- **THEN** the browser follows the link and no rename field is opened

#### Scenario: A link-only title can still be renamed

- **WHEN** the user clicks the free space of a line whose whole title is an inline task link
- **THEN** the rename field opens on the source title so the label or the link can be edited

#### Scenario: The edited line stays marked

- **WHEN** a line's title is opened for editing
- **THEN** the line displays a persistent editing state, distinct from hover and from selection, until the field closes

#### Scenario: A wrapped title keeps its height while edited

- **WHEN** a line whose displayed title wraps over two lines is opened for editing
- **THEN** the line keeps at least the height of its displayed title, the edit field wraps the text over the same lines, and the lines below do not move

#### Scenario: Committing a title does not re-render the outline

- **WHEN** the user changes a line's title and leaves the edit field without pressing `Enter` or `Tab`
- **THEN** the line shows the new title in place, the other lines keep their position, and the outline is not re-rendered

#### Scenario: A newly opened field is never replaced by an earlier save

- **WHEN** the user edits line A, changes its title, then opens line B before A's save completes
- **THEN** B's field stays open with its content and its focus

#### Scenario: An already visible line does not move when the keyboard opens

- **WHEN** on a touch device the user opens the title of a line that is already fully visible above the on-screen keyboard
- **THEN** the line stays at the same position on screen

#### Scenario: A line hidden by the keyboard is revealed once

- **WHEN** on a touch device the user opens the title of a line that the on-screen keyboard would hide
- **THEN** the line is brought just above the keyboard in a single continuous movement, and does not move again once the keyboard is fully open

#### Scenario: Closing the field does not scroll the page back

- **WHEN** the user closes the edit field
- **THEN** the page keeps its current scroll position and the line stays where it is

### Requirement: Reindent a node
The system SHALL allow the user to move a node up or down one level in the hierarchy, through the line's indent/outdent context-menu actions as well as through the keyboard shortcuts `Tab` (indent) and `Shift+Tab` (outdent) applied to the current line. Reindenting SHALL keep the outline a depth-first traversal of the tree: indenting a node SHALL make it the last child of its previous sibling and display it at the end of that sibling's block, never above that sibling; outdenting a node SHALL make it the next sibling of its former parent and display it **after that former parent's block** — after the lines that remain its sub-lines — so that those sub-lines are never displayed under the outdented node.

#### Scenario: Indent a node
- **WHEN** the user indents a node
- **THEN** the node becomes a child of the previous sibling (or its parent)

#### Scenario: Outdent a node
- **WHEN** the user outdents a node
- **THEN** the node moves up one level and becomes a sibling of its former parent

#### Scenario: Outdenting a line displays it after its former parent's block
- **WHEN** the user outdents a line that has following siblings under its former parent, with `Shift+Tab` or with the line's outdent menu action
- **THEN** the line is outdented one level and is displayed after the former parent's block, after those siblings and their sub-trees: it is not left between the former parent and its remaining sub-lines

#### Scenario: Indenting a line leaves it where it is under a leaf previous sibling
- **WHEN** the user indents a line whose previous sibling has no sub-line
- **THEN** the line becomes that sibling's child, is indented one level, and stays displayed at the same position

#### Scenario: Reindenting keeps the line on its line
- **WHEN** the outline shows a task A on line 1 with two sub-tasks B1 on line 2 and B2 on line 3, the caret is on line 3, and the user presses `Shift+Tab` and then `Tab`
- **THEN** B2 loses one level and then gains it back, while remaining on line 3 after each of the two keystrokes

#### Scenario: Tab indents the line being edited
- **WHEN** the user is editing a line's title and presses Tab
- **THEN** that line is indented one level, the browser's default focus move is prevented, and the edit field stays open on that same line

#### Scenario: Shift+Tab outdents the line being edited
- **WHEN** the user is editing a line's title and presses Shift+Tab
- **THEN** that line is outdented one level, the browser's default focus move is prevented, and the edit field stays open on that same line

#### Scenario: Tab indents a selected line
- **WHEN** a line is selected and is not being edited, and the user presses Tab
- **THEN** that line is indented one level and stays selected

#### Scenario: Shift+Tab outdents a selected line
- **WHEN** a line is selected and is not being edited, and the user presses Shift+Tab
- **THEN** that line is outdented one level and stays selected

#### Scenario: The typed title survives a keyboard reindent
- **WHEN** the user presses Tab or Shift+Tab while a line's title has been modified in the edit field but not yet committed
- **THEN** the modified title is saved, and the edit field reopens on the same line with the caret at the same position

#### Scenario: Keyboard reindent can be repeated
- **WHEN** the user presses Tab twice in a row on the same line, having a previous sibling whose own previous sibling also exists
- **THEN** the line is indented two levels, and the editing or selection context is still active on that line

#### Scenario: Indenting the first child does nothing
- **WHEN** the user presses Tab on a line that has no previous sibling
- **THEN** nothing happens: no request is sent, the hierarchy is unchanged, and the line stays in its current editing or selection state

#### Scenario: Outdenting a top-level line does nothing
- **WHEN** the user presses Shift+Tab on a line that is already at the top level
- **THEN** nothing happens: no request is sent, the hierarchy is unchanged, and the line stays in its current editing or selection state

#### Scenario: Tab keeps its normal meaning outside an outline line
- **WHEN** the user presses Tab while the focus is in a field that is not an outline line (such as a sidebar or theme form field), or presses Tab with Ctrl, Alt, or Meta held
- **THEN** the browser's normal tab navigation applies and no line is reindented

### Requirement: Delete a node
The system SHALL allow the user to delete a node together with all of its descendants.

#### Scenario: Delete a node removes its subtree
- **WHEN** the user deletes a node
- **THEN** that node and all of its descendants are removed from the outline

### Requirement: Move a node to a new parent or sibling position
The system SHALL move a node together with its entire descendant subtree when the user drops it onto another node (as that node's last child), above or below another node (as its immediate previous or next sibling), or onto the outline root (as a top-level project), and SHALL reject any move that would place a node inside itself or inside one of its own descendants.

#### Scenario: Move a node onto another node as its last child
- **WHEN** a node is dropped onto another node
- **THEN** the node becomes the last child of that node

#### Scenario: Move a node above another node as its previous sibling
- **WHEN** a node is dropped just above another node
- **THEN** the node is inserted immediately before that node at the same level

#### Scenario: Move a node below another node as its next sibling
- **WHEN** a node is dropped just below another node
- **THEN** the node is inserted immediately after that node at the same level

#### Scenario: Moving a node carries its whole subtree
- **WHEN** a node that has descendants is moved
- **THEN** all of its descendants move with it, unchanged, at every depth

#### Scenario: Move a node to the root level
- **WHEN** a node is dropped onto the outline's root area
- **THEN** the node becomes a top-level project

#### Scenario: A root project can be moved into another project
- **WHEN** a project is dropped onto another project
- **THEN** it becomes a subtask of that project

#### Scenario: A node cannot be moved inside itself or a descendant
- **WHEN** the user tries to move a node onto itself or onto one of its descendants
- **THEN** the move is rejected and the tree is unchanged

### Requirement: Scope node operations to the active domain
The system SHALL scope create, rename, reindent, delete, and move operations to the outline of the active domain, accessed through domain-scoped routes under `/domaine/:slug/...`, so that an operation never affects another domain.

#### Scenario: Create within the active domain
- **WHEN** the user creates a project or task on a domain page
- **THEN** it is added to that domain's outline and persisted in that domain's file

#### Scenario: Rename within the active domain
- **WHEN** the user renames a node on a domain page
- **THEN** the node's title is updated in that domain's outline only

#### Scenario: Delete within the active domain
- **WHEN** the user deletes a node on a domain page
- **THEN** the node is removed from that domain's outline only

#### Scenario: Move within the active domain
- **WHEN** the user moves a node on a domain page
- **THEN** the node is reordered within that domain's outline only

### Requirement: Insert a sibling line when pressing Enter

Le système SHALL, quand l'utilisateur appuie sur Entrée pendant l'édition en ligne du titre d'une ligne avec le curseur en fin de texte, enregistrer la modification éventuelle du titre, créer une nouvelle ligne **au même niveau** que la ligne éditée, l'afficher **après le bloc affiché de la ligne éditée** — donc après ses sous-lignes lorsqu'elle en a, directement sous elle lorsqu'elle n'en a pas — puis ouvrir cette nouvelle ligne en édition avec son texte d'attente sélectionné afin que l'utilisateur puisse continuer à saisir.

#### Scenario: Entrée en fin de ligne avec sous-lignes dépliées
- **WHEN** l'utilisateur place le curseur en fin de texte d'une ligne X qui a des sous-lignes dépliées et appuie sur Entrée
- **THEN** une nouvelle ligne de même niveau que X est créée et affichée après les sous-lignes de X

#### Scenario: Entrée en fin de ligne avec sous-lignes repliées
- **WHEN** l'utilisateur appuie sur Entrée en fin de texte d'une ligne X repliée qui a des sous-lignes
- **THEN** la nouvelle ligne est affichée juste sous la ligne X, au même niveau, et les sous-lignes de X restent repliées ; si X est ensuite dépliée, elles s'affichent entre X et la nouvelle ligne

#### Scenario: Entrée en fin de ligne sans sous-ligne
- **WHEN** l'utilisateur appuie sur Entrée en fin de texte d'une ligne sans sous-ligne
- **THEN** la nouvelle ligne est affichée juste sous cette ligne, au même niveau

#### Scenario: La saisie se poursuit sur la nouvelle ligne
- **WHEN** la nouvelle ligne est créée
- **THEN** elle est ouverte en édition avec son texte d'attente sélectionné, et un nouvel appui sur Entrée crée la ligne suivante juste en dessous d'elle

#### Scenario: Entrée au milieu du texte conserve la création au même niveau
- **WHEN** l'utilisateur appuie sur Entrée alors que le curseur n'est pas en fin de texte
- **THEN** une ligne de même niveau est créée et affichée après le bloc de la ligne éditée (aucun découpage du titre)

#### Scenario: La modification du titre est enregistrée avant la création
- **WHEN** l'utilisateur modifie le texte de la ligne puis appuie sur Entrée
- **THEN** le titre modifié est enregistré et la nouvelle ligne est créée après le bloc de la ligne éditée

### Requirement: Keep at least one project line

The system SHALL never render a domain with an empty outline: a domain SHALL always contain at least one level-1 project line. A newly created domain SHALL start with one line titled "Nouveau projet". When the user deletes the last remaining project line, a new line titled "Nouveau projet" SHALL replace it. When a domain whose stored outline is empty is first rendered, a default project line SHALL be created and persisted.

#### Scenario: A new domain starts with a default project

- **WHEN** a domain is created
- **THEN** its outline contains one level-1 line titled "Nouveau projet"

#### Scenario: Deleting the last project replaces it

- **WHEN** the user deletes the only remaining project line of a domain
- **THEN** the outline shows a new level-1 line titled "Nouveau projet"

#### Scenario: An empty stored domain is materialized on first render

- **WHEN** a domain whose stored outline has no project line is first displayed
- **THEN** a level-1 line titled "Nouveau projet" is created, persisted, and displayed

#### Scenario: An empty outline is never rendered

- **WHEN** any domain page or outline fragment is rendered
- **THEN** the outline contains at least one level-1 line
