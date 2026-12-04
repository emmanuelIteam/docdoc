# mcp-task-access Specification

## Purpose

Expose the account's tasks to an AI agent through a standard MCP endpoint, with a small set of read and write tools that stay confined to the account's own space.

## Requirements

### Requirement: Serve a stateless MCP endpoint

Le système SHALL servir un endpoint MCP en Streamable HTTP sur `POST /mcp`, conforme à la révision `2026-07-28` du protocole et compatible avec les clients des révisions antérieures en mode sans session, et SHALL répondre en `application/json` pour les appels d'outils simples. L'endpoint SHALL NOT exiger de session HTTP ni de cookie, et SHALL refuser les méthodes autres que `POST` sur cette route.

#### Scenario: A client initializes the session

- **WHEN** un client envoie une requête `initialize` conforme sur `POST /mcp`
- **THEN** la réponse annonce le nom et la version du serveur, la capacité `tools`, et une version de protocole supportée

#### Scenario: Tools are discovered

- **WHEN** un client authentifié envoie `tools/list`
- **THEN** la réponse liste exactement les sept outils exposés, avec leurs schémas d'entrée et leurs descriptions

#### Scenario: A legacy client works without a session

- **WHEN** un client négocie une révision antérieure à `2026-07-28` et n'envoie aucun identifiant de session
- **THEN** l'appel est servi sans état et produit le même résultat qu'un client courant

#### Scenario: A GET request is refused

- **WHEN** une requête `GET /mcp` authentifiée est reçue
- **THEN** la réponse est `405 Method Not Allowed` et aucun flux n'est ouvert

### Requirement: List the account's domains and projects

Le système SHALL exposer `list_domains`, qui renvoie les domaines du compte du jeton avec leur identifiant, leur nom, leur slug, leur ordre et le nombre de projets de premier niveau, et `list_projects`, qui renvoie, pour un domaine donné, ses projets de premier niveau avec leur identifiant, leur titre, leur statut et le nombre de tâches descendantes.

#### Scenario: Domains are listed

- **WHEN** un client appelle `list_domains` avec un jeton valide
- **THEN** chaque domaine du compte est renvoyé avec `id`, `name`, `slug`, `order` et `project_count`, dans l'ordre d'affichage

#### Scenario: Projects are listed

- **WHEN** un client appelle `list_projects` pour un domaine qui contient trois projets
- **THEN** les trois projets de premier niveau sont renvoyés avec leur identifiant et leur titre, sans leurs sous-tâches

#### Scenario: An empty account returns empty lists

- **WHEN** le compte du jeton n'a aucun domaine
- **THEN** `list_domains` renvoie une liste vide et aucun domaine n'est inventé

### Requirement: List the active GTD tasks

Le système SHALL exposer `list_active_tasks`, qui renvoie les deux rubriques GTD — « À faire » (`in_progress`) et « En attente » (`waiting`) — avec les tâches listées sur le tableau, leur identifiant, leur titre, leur domaine, leur projet, leur chemin, leur profondeur et leur position, une branche n'étant représentée que par sa ligne active la plus profonde, dans l'ordre manuel du compte. Un filtre facultatif de domaine et de rubrique restreint le résultat.

#### Scenario: Both rubriques are returned

- **WHEN** un client appelle `list_active_tasks` sans filtre sur un compte qui a des tâches dans les deux rubriques
- **THEN** la réponse contient les rubriques `in_progress` et `waiting`, chacune avec son libellé « À faire » ou « En attente » et ses tâches ordonnées

#### Scenario: One rubrique can be requested

- **WHEN** un client appelle `list_active_tasks` avec la rubrique `waiting`
- **THEN** seule la rubrique « En attente » est renvoyée

#### Scenario: A parent without an active descendant is listed

- **WHEN** une tâche mère est `in_progress` et que toutes ses sous-tâches sont `todo` ou `done`
- **THEN** elle figure dans « À faire » avec son identifiant et son chemin

#### Scenario: An active branch produces a single task

- **WHEN** une tâche mère et sa sous-tâche sont toutes deux `in_progress` et que la sous-tâche n'a aucun enfant actif
- **THEN** seule la sous-tâche est listée, et son chemin contient la tâche mère

#### Scenario: Todo and done tasks are absent

- **WHEN** un compte contient des tâches `todo` et `done` à côté de tâches actives
- **THEN** seules les tâches `in_progress` et `waiting` listées sur le tableau apparaissent

#### Scenario: The domain filter restricts the list

- **WHEN** un client appelle `list_active_tasks` avec le slug ou le nom d'un domaine
- **THEN** seules les tâches listées de ce domaine apparaissent, dans les deux rubriques

#### Scenario: The manual order gives the positions

- **WHEN** une carte a été déplacée en tête de la rubrique « En attente »
- **THEN** cette tâche est renvoyée en position 0 de la rubrique, avant les autres

#### Scenario: An empty board returns empty rubriques

- **WHEN** aucune tâche n'est listée sur le tableau
- **THEN** les deux rubriques sont renvoyées avec des listes vides et aucun libellé n'est inventé

#### Scenario: An unknown domain is refused

- **WHEN** un client appelle `list_active_tasks` avec un domaine absent de son compte
- **THEN** l'appel renvoie une erreur `domain_not_found` et aucune tâche

#### Scenario: An unknown rubrique is refused

- **WHEN** un client appelle `list_active_tasks` avec une rubrique autre que `in_progress` ou `waiting`
- **THEN** l'appel renvoie une erreur `invalid_rubrique` et aucune tâche

### Requirement: Create a task under a project

Le système SHALL exposer `create_task`, qui accepte un domaine, un projet, un titre obligatoire et une tâche parente facultative, crée une tâche au statut `todo` à la fin des enfants du projet ou de la tâche parente, la persiste, puis renvoie son identifiant, son titre, son statut, son domaine, son projet, sa profondeur et son chemin.

#### Scenario: A task is created under a project

- **WHEN** un client appelle `create_task` avec un domaine, un projet et un titre « Réparer la porte »
- **THEN** une tâche « Réparer la porte », au statut `todo`, est ajoutée comme dernière enfant du projet, et la réponse contient son identifiant et son chemin

#### Scenario: The task is persisted

- **WHEN** une tâche est créée par `create_task` puis que l'outline du domaine est relu
- **THEN** la tâche créée figure dans l'outline avec le même identifiant

#### Scenario: A subtask is created under a task

- **WHEN** `create_task` reçoit une tâche parente existante du projet
- **THEN** la nouvelle tâche devient la dernière enfant de cette tâche parente, à une profondeur supérieure d'un niveau

#### Scenario: A missing project is refused

- **WHEN** `create_task` désigne un projet qui n'existe pas dans le domaine
- **THEN** l'appel renvoie une erreur `project_not_found` et aucune tâche n'est créée

#### Scenario: An empty title is refused

- **WHEN** `create_task` reçoit un titre vide ou composé uniquement d'espaces
- **THEN** l'appel renvoie une erreur `invalid_title` et aucune tâche n'est créée

### Requirement: Search tasks by keywords

Le système SHALL exposer `search_tasks`, qui recherche des mots-clés dans les titres des tâches du compte, sans tenir compte de la casse ni des accents, en exigeant la présence de chaque mot, avec des filtres facultatifs de domaine, de projet et de statut, et renvoie au plus la limite demandée (20 par défaut, 50 au maximum) avec, pour chaque résultat, l'identifiant, le titre, le statut, le domaine, le projet, la profondeur et le chemin.

#### Scenario: Keywords match a title

- **WHEN** un client recherche « porte garage »
- **THEN** les tâches dont le titre contient « porte » et « garage » sont renvoyées, avec leurs identifiants

#### Scenario: Case and accents are ignored

- **WHEN** un client recherche « reparer » et qu'une tâche s'intitule « Réparer la porte »
- **THEN** la tâche est renvoyée

#### Scenario: All words must be present

- **WHEN** un client recherche « porte garage » et qu'une tâche ne contient que « porte »
- **THEN** la tâche n'est pas renvoyée

#### Scenario: Results are filtered by domain and status

- **WHEN** un client recherche un mot avec un domaine et un statut
- **THEN** seules les tâches de ce domaine et de ce statut sont renvoyées

#### Scenario: The limit is applied

- **WHEN** plus de tâches correspondent que la limite demandée
- **THEN** la réponse contient au plus cette limite de résultats et l'indicateur `truncated` vaut `true`

#### Scenario: No keyword match returns an empty result

- **WHEN** aucun titre ne contient les mots recherchés
- **THEN** la réponse contient une liste vide et `truncated` vaut `false`

### Requirement: Update a task's status

Le système SHALL exposer `update_task_status`, qui accepte un identifiant de tâche, un statut parmi `todo`, `in_progress`, `waiting` et `done`, et une portée `head` (défaut) ou `subtree`, applique le statut, le persiste et renvoie la tâche mise à jour ainsi que le nombre de tâches modifiées.

#### Scenario: A task is marked done

- **WHEN** un client passe une tâche à `done`
- **THEN** la tâche et elle seule porte le statut `done`, et le changement survit à une relecture

#### Scenario: A task is marked in progress

- **WHEN** un client passe une tâche à `in_progress`
- **THEN** la tâche porte le statut `in_progress`

#### Scenario: The waiting sub-state is accepted

- **WHEN** un client passe une tâche à `waiting`
- **THEN** la tâche porte le statut `waiting`

#### Scenario: A subtree status cascades

- **WHEN** un client passe une tâche à `done` avec la portée `subtree`
- **THEN** la tâche et tous ses descendants, à toute profondeur, portent le statut `done`, et le nombre de tâches modifiées est renvoyé

#### Scenario: An invalid status is refused

- **WHEN** un client envoie un statut hors des quatre valeurs admises
- **THEN** l'appel renvoie une erreur `invalid_status` et aucune tâche n'est modifiée

#### Scenario: An unknown task is refused

- **WHEN** un client envoie un identifiant de tâche qui n'existe pas dans son espace
- **THEN** l'appel renvoie une erreur `task_not_found` et aucune tâche n'est modifiée

### Requirement: Explore the task tree

Le système SHALL exposer `get_task_tree`, qui renvoie l'arborescence d'un domaine, d'un projet ou d'une tâche, avec pour chaque nœud son identifiant, son titre, son statut, son état de repli et ses enfants, une profondeur de 3 par défaut (10 au maximum) et un nombre de nœuds de 500 par défaut (2 000 au maximum), et qui signale une troncature.

#### Scenario: A domain tree is returned

- **WHEN** un client appelle `get_task_tree` sans racine pour un domaine
- **THEN** l'arbre complet des projets du domaine est renvoyé, avec l'identifiant et le statut de chaque nœud

#### Scenario: The depth is bounded

- **WHEN** un client demande une profondeur supérieure à la limite ou une profondeur valide
- **THEN** la réponse s'arrête à la profondeur demandée, plafonnée à 10, et les nœuds coupés n'ont pas d'enfants

#### Scenario: A project subtree is returned

- **WHEN** un client appelle `get_task_tree` avec un projet
- **THEN** l'arbre renvoyé commence à ce projet et ne contient aucun autre projet

#### Scenario: A task subtree is returned

- **WHEN** un client appelle `get_task_tree` avec une tâche
- **THEN** l'arbre renvoyé commence à cette tâche et contient ses descendants

#### Scenario: A large tree is truncated

- **WHEN** le nombre de nœuds dépasse la limite demandée
- **THEN** la réponse contient au plus cette limite de nœuds et l'indicateur `truncated` vaut `true`

### Requirement: Resolve names unambiguously

Le système SHALL résoudre un domaine par son slug exact puis par son nom, sans tenir compte de la casse ni des accents, un projet ou une tâche parente par son identifiant ou par son titre, sans tenir compte de la casse ni des accents, et SHALL refuser une référence ambiguë en renvoyant les candidats.

#### Scenario: A domain is resolved by slug

- **WHEN** un outil reçoit le slug d'un domaine du compte
- **THEN** le domaine correspondant est utilisé

#### Scenario: A domain is resolved by name

- **WHEN** un outil reçoit le nom d'un domaine du compte, avec une casse ou des accents différents
- **THEN** le domaine correspondant est utilisé

#### Scenario: An ambiguous name is refused

- **WHEN** un outil reçoit un nom qui correspond à plusieurs domaines du compte
- **THEN** l'appel renvoie une erreur `ambiguous_domain` avec la liste des candidats et n'écrit rien

#### Scenario: An unknown domain is refused

- **WHEN** un outil reçoit un domaine qui n'existe pas dans le compte du jeton
- **THEN** l'appel renvoie une erreur `domain_not_found` et ne révèle aucun domaine d'un autre compte

### Requirement: Report tool failures as tool results

Le système SHALL renvoyer chaque échec d'outil comme un résultat MCP en erreur (`isError: true`) dont le contenu structuré porte un code stable, un message lisible et, le cas échéant, les candidats, et SHALL NOT interrompre la connexion ni laisser une écriture partielle.

#### Scenario: A validation failure is reported

- **WHEN** un outil reçoit un argument invalide
- **THEN** le résultat est marqué en erreur, porte un code stable, et l'arbre des tâches reste inchangé

#### Scenario: A storage failure leaves the tree unchanged

- **WHEN** l'écriture d'un domaine échoue pendant une création ou un changement de statut
- **THEN** le résultat porte l'erreur `storage_error` et l'arbre en mémoire reste celui d'avant l'appel

### Requirement: Confine every tool to the token's account

Le système SHALL NOT accepter d'identifiant de compte, d'espace ou de propriétaire dans les arguments d'un outil, SHALL résoudre le compte à partir du jeton authentifié, et SHALL borner les entrées : titre de 500 caractères au plus, mots-clés de 200 caractères au plus, limite de 50 résultats, profondeur de 10 et 2 000 nœuds.

#### Scenario: A client-supplied account is ignored

- **WHEN** un appel d'outil contient un champ `userId`, `account` ou `space`
- **THEN** le champ est refusé comme argument inconnu et le compte du jeton reste le seul utilisé

#### Scenario: An oversized title is refused

- **WHEN** un client envoie un titre de plus de 500 caractères
- **THEN** l'appel renvoie une erreur `invalid_title` et aucune tâche n'est créée

#### Scenario: No destructive tool is exposed

- **WHEN** un client demande la liste des outils
- **THEN** aucun outil de suppression, d'archivage, de restauration, de sauvegarde ou de gestion de compte n'y figure
