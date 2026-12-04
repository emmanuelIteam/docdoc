# Spec Delta

## MODIFIED Requirements

### Requirement: Serve a stateless MCP endpoint

Le système SHALL servir un endpoint MCP en Streamable HTTP sur `POST /mcp`, conforme à la révision `2026-07-28` du protocole et compatible avec les clients des révisions antérieures en mode sans session, et SHALL répondre en `application/json` pour les appels d'outils simples. L'endpoint SHALL NOT exiger de session HTTP ni de cookie, et SHALL refuser les méthodes autres que `POST` sur cette route.

#### Scenario: A client initializes the session

- **WHEN** un client envoie une requête `initialize` conforme sur `POST /mcp`
- **THEN** la réponse annonce le nom et la version du serveur, la capacité `tools`, et une version de protocole supportée

#### Scenario: Tools are discovered

- **WHEN** un client authentifié envoie `tools/list`
- **THEN** la réponse liste exactement les neuf outils exposés, avec leurs schémas d'entrée et leurs descriptions

#### Scenario: A legacy client works without a session

- **WHEN** un client négocie une révision antérieure à `2026-07-28` et n'envoie aucun identifiant de session
- **THEN** l'appel est servi sans état et produit le même résultat qu'un client courant

#### Scenario: A GET request is refused

- **WHEN** une requête `GET /mcp` authentifiée est reçue
- **THEN** la réponse est `405 Method Not Allowed` et aucun flux n'est ouvert

### Requirement: Confine every tool to the token's account

Le système SHALL NOT accepter d'identifiant de compte, d'espace ou de propriétaire dans les arguments d'un outil, SHALL résoudre le compte à partir du jeton authentifié, et SHALL borner les entrées : nom de domaine, titre de projet et titre de tâche de 500 caractères au plus, mots-clés de 200 caractères au plus, limite de 50 résultats, profondeur de 10 et 2 000 nœuds.

#### Scenario: A client-supplied account is ignored

- **WHEN** un appel d'outil contient un champ `userId`, `account` ou `space`
- **THEN** le champ est refusé comme argument inconnu et le compte du jeton reste le seul utilisé

#### Scenario: An oversized title is refused

- **WHEN** un client envoie un titre de plus de 500 caractères
- **THEN** l'appel renvoie une erreur `invalid_title` et aucune tâche n'est créée

#### Scenario: No destructive tool is exposed

- **WHEN** un client demande la liste des outils
- **THEN** aucun outil de suppression, d'archivage, de restauration, de sauvegarde ou de gestion de compte n'y figure

## ADDED Requirements

### Requirement: Create a domain

Le système SHALL exposer `create_domain`, qui accepte un nom obligatoire de 500 caractères au plus, crée un domaine vide doté d'un identifiant neuf, d'un slug unique et de l'ordre suivant, le persiste, puis renvoie son identifiant, son nom, son slug, son ordre et un nombre de projets nul ; il SHALL refuser un nom vide (`invalid_name`) ou déjà porté par un domaine du compte (`duplicate_domain`) sans rien écrire.

#### Scenario: A domain is created

- **WHEN** un client appelle `create_domain` avec le nom « Cuisine » sur un compte sans domaine de ce nom
- **THEN** un domaine « Cuisine » est créé avec un identifiant neuf, le slug `cuisine` et l'ordre suivant, et la réponse porte `id`, `name`, `slug`, `order` et `project_count` à zéro

#### Scenario: The domain is persisted

- **WHEN** un domaine est créé par `create_domain` puis que `list_domains` est appelé
- **THEN** le domaine créé figure dans la liste avec le même identifiant et zéro projet

#### Scenario: The slug stays unique

- **WHEN** un domaine nommé « Cuisine » existe déjà dans un autre compte ou sous un autre identifiant
- **THEN** le nouveau domaine reçoit un slug distinct de tous les slugs du compte

#### Scenario: An empty name is refused

- **WHEN** `create_domain` reçoit un nom vide ou composé uniquement d'espaces
- **THEN** l'appel renvoie une erreur `invalid_name` et aucun domaine n'est créé

#### Scenario: A duplicate name is refused

- **WHEN** `create_domain` reçoit un nom qui correspond déjà à un domaine du compte, à la casse ou aux accents près
- **THEN** l'appel renvoie une erreur `duplicate_domain` et aucun domaine n'est créé

#### Scenario: A storage failure leaves the space unchanged

- **WHEN** l'écriture du nouveau domaine échoue
- **THEN** l'appel renvoie une erreur `storage_error` et le domaine n'apparaît ni en mémoire ni dans `list_domains`

### Requirement: Create a project

Le système SHALL exposer `create_project`, qui accepte un domaine (slug ou nom) et un titre obligatoire de 500 caractères au plus, crée un projet de premier niveau au statut `todo` à la fin des projets du domaine, le persiste, puis renvoie son identifiant, son titre, son statut, son domaine, sa profondeur et son chemin ; il SHALL refuser un domaine inconnu (`domain_not_found`), un titre vide ou trop long (`invalid_title`) ou déjà porté par un projet du domaine (`duplicate_project`).

#### Scenario: A project is created

- **WHEN** un client appelle `create_project` avec un domaine et le titre « Plan d'assemblage »
- **THEN** un projet « Plan d'assemblage » au statut `todo` est ajouté comme dernier projet du domaine, et la réponse contient son identifiant, sa profondeur et son chemin

#### Scenario: The project is persisted

- **WHEN** un projet est créé puis que `list_projects` est appelé pour le domaine
- **THEN** le projet créé figure dans la liste avec le même identifiant

#### Scenario: The new project accepts tasks

- **WHEN** un client appelle `create_task` avec le titre du projet créé juste avant
- **THEN** la tâche est ajoutée sous ce projet et la réponse porte le chemin du projet

#### Scenario: An unknown domain is refused

- **WHEN** `create_project` désigne un domaine absent du compte du jeton
- **THEN** l'appel renvoie une erreur `domain_not_found` et aucun projet n'est créé

#### Scenario: A duplicate project title is refused

- **WHEN** `create_project` reçoit un titre déjà porté par un projet de premier niveau du domaine, à la casse ou aux accents près
- **THEN** l'appel renvoie une erreur `duplicate_project` et aucun projet n'est créé

#### Scenario: An invalid title is refused

- **WHEN** `create_project` reçoit un titre vide ou de plus de 500 caractères
- **THEN** l'appel renvoie une erreur `invalid_title` et aucun projet n'est créé

#### Scenario: A storage failure leaves the outline unchanged

- **WHEN** l'écriture du domaine échoue pendant `create_project`
- **THEN** l'appel renvoie une erreur `storage_error` et l'outline en mémoire reste celui d'avant l'appel
