## MODIFIED Requirements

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
