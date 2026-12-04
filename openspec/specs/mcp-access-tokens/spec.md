# mcp-access-tokens Specification

## Purpose

Let the account owner issue, use and revoke personal access tokens so an AI agent can reach the MCP endpoint without a browser session, with each token confined to its own account.

## Requirements

### Requirement: Issue a personal access token

Le système SHALL permettre au propriétaire d'un espace de créer un jeton d'accès depuis la page d'administration, avec un libellé de 1 à 60 caractères et 10 jetons actifs au maximum, SHALL générer un secret aléatoire de 32 octets préfixé `docdoc_mcp_`, SHALL ne l'afficher qu'une seule fois dans une réponse `Cache-Control: no-store`, et SHALL ne conserver que son empreinte SHA-256.

#### Scenario: A token is created

- **WHEN** le propriétaire soumet un libellé valide depuis l'administration
- **THEN** un jeton est créé, son secret est affiché une fois avec l'avertissement qu'il ne sera plus visible, et le jeton apparaît dans la liste des jetons actifs

#### Scenario: The secret is never stored in clear

- **WHEN** un jeton vient d'être créé
- **THEN** le stockage du compte ne contient que l'empreinte SHA-256 du secret, jamais le secret lui-même

#### Scenario: The label is required

- **WHEN** le formulaire est soumis avec un libellé vide ou composé uniquement d'espaces
- **THEN** la création est refusée et aucun jeton n'est écrit

#### Scenario: The active token limit is enforced

- **WHEN** le compte a déjà 10 jetons actifs et qu'une création est demandée
- **THEN** la création est refusée et aucun onzième jeton n'est écrit

#### Scenario: Creation requires a session

- **WHEN** une requête de création de jeton est envoyée sans session authentifiée
- **THEN** elle est refusée et aucun jeton n'est créé

### Requirement: Authenticate an MCP request with a bearer token

Le système SHALL authentifier chaque requête MCP par l'en-tête `Authorization: Bearer <jeton>`, SHALL résoudre le compte propriétaire du jeton, et SHALL refuser par `401 Unauthorized` accompagné de `WWW-Authenticate: Bearer` toute requête dont le jeton est absent, mal formé, inconnu ou révoqué, sans indiquer lequel de ces cas s'applique.

#### Scenario: A valid token is accepted

- **WHEN** une requête MCP porte un jeton actif
- **THEN** elle est traitée dans l'espace du compte propriétaire du jeton

#### Scenario: A missing token is refused

- **WHEN** une requête MCP ne porte aucun en-tête d'autorisation
- **THEN** la réponse est `401` avec `WWW-Authenticate: Bearer` et aucun outil n'est exécuté

#### Scenario: A malformed token is refused

- **WHEN** l'en-tête d'autorisation ne suit pas le schéma `Bearer` ou que le secret n'a pas le format attendu
- **THEN** la réponse est `401` et aucun compte n'est résolu

#### Scenario: An unknown or revoked token is refused

- **WHEN** la requête porte un jeton qui n'existe pas ou qui a été révoqué
- **THEN** la réponse est `401` avec le même message qu'un jeton absent

### Requirement: Resolve the token to exactly one account

Le système SHALL résoudre le compte à partir d'un index dont la clé est dérivée de l'empreinte du jeton, SHALL NOT parcourir les comptes pour trouver un propriétaire, et SHALL NOT permettre à un jeton d'atteindre les données d'un autre compte.

#### Scenario: The token resolves without a scan

- **WHEN** un jeton valide est présenté
- **THEN** le compte est retrouvé par une lecture d'index unique, sans énumération des comptes

#### Scenario: Another account's tasks are unreachable

- **WHEN** un jeton du compte A appelle un outil avec le nom ou le slug d'un domaine du compte B
- **THEN** l'appel renvoie `domain_not_found` et aucune donnée du compte B n'est renvoyée

#### Scenario: A token of a missing account is refused

- **WHEN** un jeton pointe vers un compte qui n'existe plus
- **THEN** la requête est refusée par `401`

### Requirement: Record the last use of a token

Le système SHALL enregistrer la date de dernière utilisation d'un jeton, au plus une fois par heure pour un même jeton, SHALL l'afficher dans la liste des jetons de l'administration, et SHALL NOT journaliser le secret ni le contenu des titres des tâches.

#### Scenario: The last use is visible

- **WHEN** un jeton a servi à un appel d'outil
- **THEN** la liste des jetons de l'administration affiche une date de dernière utilisation

#### Scenario: Last-use writes are throttled

- **WHEN** plusieurs appels successifs utilisent le même jeton dans l'heure
- **THEN** la date de dernière utilisation n'est réécrite qu'une fois au plus par heure

#### Scenario: Logs never contain the secret

- **WHEN** un appel d'outil réussit ou échoue
- **THEN** la trace journalisée contient l'identifiant du jeton, le nom de l'outil et le résultat, mais ni le secret ni les titres des tâches

### Requirement: Limit the request rate per token

Le système SHALL limiter les requêtes MCP par jeton à 120 par minute par défaut, valeur réglable par configuration, SHALL répondre `429 Too Many Requests` avec un en-tête `Retry-After` au-delà, et SHALL NOT pénaliser les autres jetons.

#### Scenario: A burst is throttled

- **WHEN** un jeton dépasse la limite de requêtes dans la minute
- **THEN** les requêtes suivantes reçoivent `429` avec `Retry-After`

#### Scenario: The limit recovers

- **WHEN** la fenêtre est écoulée
- **THEN** le même jeton est de nouveau accepté

#### Scenario: Other tokens are unaffected

- **WHEN** un jeton est limité
- **THEN** un autre jeton du même compte continue d'être servi normalement

### Requirement: Revoke a token immediately

Le système SHALL permettre au propriétaire de révoquer un jeton depuis l'administration, SHALL supprimer son enregistrement et son entrée d'index, SHALL rendre le jeton inutilisable dès la réponse, et SHALL laisser les autres jetons du compte intacts.

#### Scenario: A revoked token stops working

- **WHEN** un jeton est révoqué puis présenté à l'endpoint MCP
- **THEN** la requête est refusée par `401`

#### Scenario: Other tokens survive a revocation

- **WHEN** un compte possède deux jetons et que l'un est révoqué
- **THEN** l'autre continue de fonctionner

#### Scenario: Another account's token cannot be revoked

- **WHEN** une session tente de révoquer un jeton qui n'appartient pas à son compte
- **THEN** la révocation est refusée et aucun jeton n'est supprimé

### Requirement: Validate the request origin and host

Le système SHALL refuser par `403 Forbidden` une requête MCP qui porte un en-tête `Origin` absent de la liste des origines autorisées, SHALL refuser une requête dont l'en-tête `Host` n'est pas un hôte autorisé, et SHALL accepter une requête sans en-tête `Origin`, typique d'un client non navigateur.

#### Scenario: An allowed origin is accepted

- **WHEN** une requête porte l'origine publique de l'application
- **THEN** elle est traitée normalement

#### Scenario: A foreign origin is refused

- **WHEN** une requête porte une origine qui n'est pas autorisée
- **THEN** la réponse est `403` et aucun outil n'est exécuté

#### Scenario: A foreign host is refused

- **WHEN** une requête porte un en-tête `Host` qui n'est pas autorisé
- **THEN** la requête est refusée avant tout traitement MCP

#### Scenario: A client without an origin is accepted

- **WHEN** une requête valide est envoyée sans en-tête `Origin`
- **THEN** elle est traitée normalement

### Requirement: Keep tokens out of backups

Le système SHALL exclure du document de sauvegarde les jetons d'accès, leurs empreintes et leurs index, comme il exclut déjà l'adresse email, les passkeys et les index de compte.

#### Scenario: A backup contains no token

- **WHEN** un compte possède un jeton et télécharge sa sauvegarde
- **THEN** le document ne contient ni le jeton, ni son empreinte, ni son entrée d'index

### Requirement: Disable the MCP endpoint by configuration

Le système SHALL permettre de désactiver entièrement l'endpoint MCP par configuration (`MCP_ENABLED=false`), et SHALL alors répondre `404 Not Found` sans révéler l'existence d'un endpoint ni exécuter d'authentification.

#### Scenario: The endpoint is disabled

- **WHEN** `MCP_ENABLED` vaut `false` et qu'une requête cible `/mcp`
- **THEN** la réponse est `404` et aucun jeton n'est vérifié

#### Scenario: The endpoint is enabled by default

- **WHEN** `MCP_ENABLED` n'est pas défini
- **THEN** l'endpoint est servi et applique l'authentification par jeton
