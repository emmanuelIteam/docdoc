# Proposal

## Why

Un agent IA ne peut aujourd'hui manipuler les tâches de docdoc qu'en imitant un navigateur : copier un identifiant depuis une page, coller une URL, ou passer par une sauvegarde JSON. Il n'existe aucune interface stable, documentée et révocable pour créer une tâche, en retrouver une par mots-clés, changer son état ou parcourir l'outline. Le protocole MCP (Model Context Protocol) est le standard que les clients agents savent déjà brancher ; l'exposer permet à un assistant de travailler sur les tâches réelles tout en gardant le contrôle : un jeton propre à l'agent, révocable depuis l'administration, et un accès confiné à l'espace du compte propriétaire.

La production est servie par le serveur Rust (`rust/`, axum) : c'est donc lui qui doit porter l'endpoint, dans le même processus que les données en cache, pour que les écritures de l'agent et celles de l'interface restent cohérentes.

## What Changes

- **Nouvel endpoint MCP `POST /mcp`** sur le serveur Rust, en Streamable HTTP sans état (spécification MCP `2026-07-28`, compatible avec les clients antérieurs en mode sans session). Un seul point d'entrée, réponses JSON pour les outils simples.
- **Sept outils** exposés, tous limités à l'espace du compte du jeton :
  - `list_domains` — domaines du compte (identifiant, nom, slug, nombre de projets) ;
  - `list_projects` — projets de premier niveau d'un domaine, avec leurs identifiants ;
  - `list_active_tasks` — tâches du tableau GTD : « À faire » (`in_progress`) et « En attente » (`waiting`), une branche n'étant représentée que par sa ligne active la plus profonde, avec domaine, projet, chemin et position, filtres optionnels de domaine et de rubrique ;
  - `create_task` — crée une tâche sous un projet (ou sous une tâche parente), avec un titre, un statut initial `todo` ; renvoie son identifiant et son chemin ;
  - `search_tasks` — recherche par mots-clés dans les titres (insensible à la casse et aux accents, mots en ET), filtres optionnels domaine, projet et statut, résultats bornés avec identifiants et chemin ;
  - `update_task_status` — passe une tâche à `todo`, `in_progress`, `waiting` ou `done`, sur sa tête seule (défaut) ou sur tout son sous-arbre ;
  - `get_task_tree` — explore l'arborescence d'un domaine, d'un projet ou d'une tâche, avec profondeur et nombre de nœuds bornés.
- **Jetons d'accès personnels** : création et révocation depuis une nouvelle section « Accès agent (MCP) » de la page Administration ; le secret n'est affiché qu'une fois, seule son empreinte SHA-256 est stockée. En-tête `Authorization: Bearer docdoc_mcp_…`.
- **Sécurité par défaut** : l'endpoint refuse toute requête sans jeton valide (401), vérifie l'origine et l'hôte (protection DNS rebinding), limite le débit par jeton (429), n'accepte aucun identifiant de compte fourni par le client, ne propose aucun outil destructif (pas de suppression, archivage, restauration ni sauvegarde) et journalise les appels sans le secret ni les titres.
- **Aucune rupture** : les pages, routes, assets, formats de données et sauvegardes existants sont inchangés ; les jetons ne figurent pas dans une sauvegarde. Le serveur Node de référence n'expose pas `/mcp` (voir « Impact »).
- **Documentation** : `docs/mcp.md` décrit l'endpoint, les outils, les erreurs et la configuration des clients (Claude Code, Cursor, etc.), avec un renvoi depuis le README et la page d'administration.

## Capabilities

### New Capabilities

- `mcp-task-access` : l'endpoint MCP et ses outils — résolution d'un domaine, d'un projet et d'une tâche dans l'espace du compte, liste des tâches actives du tableau GTD, création, recherche par mots-clés, changement d'état, exploration de l'arbre, contrat de résultats et d'erreurs, bornes et portée.
- `mcp-access-tokens` : le cycle de vie des jetons d'agent — génération, stockage de l'empreinte, index de résolution, authentification Bearer, dernière utilisation, révocation, limitation de débit, refus et journalisation.

### Modified Capabilities

- `space-administration` : la page gagne une section « Accès agent (MCP) » après Sauvegarde — création d'un jeton, affichage unique du secret, liste des jetons et révocation.
- `user-space` : l'espace d'un compte peut être résolu depuis un jeton d'accès valide, pas seulement depuis la session ; les mêmes règles de confinement et de refus s'appliquent.

## Impact

- **`rust/Cargo.toml`, `rust/Cargo.lock`** : ajout de `rmcp` 3.x (`server`, `macros`, `schemars`, `transport-streamable-http-server`, plus le client HTTP en dépendances de test). `rmcp` exige Rust 1.88 : `rust-version` passe de 1.85 à 1.88 (la CI utilise `stable`, l'image épingle 1.100).
- **`rust/src/mcp.rs`** (nouveau) : serveur MCP, schémas des sept outils, résolution des noms, liste des tâches actives, recherche, arbre borné, conversion des erreurs en résultats d'outil.
- **`rust/src/mcp_auth.rs`** (nouveau) : jetons (génération, hachage, index, lecture/écriture, révocation), middleware Bearer, limitation de débit, extension `McpAuth`.
- **`rust/src/mcp_tokens.rs`** (nouveau, si séparé de `mcp_auth.rs`) : persistance `users/{userId}/mcp-tokens.json` et index `users/by-mcp-token/{sha256}.json`.
- **`rust/src/storage.rs`** : deux constructeurs de clés (`mcp_tokens_key`, `mcp_token_index_key`), sans changement de format existant.
- **`rust/src/app.rs`** : montage de `/mcp` (middleware d'authentification, configuration `allowed_hosts`/`allowed_origins`, mode sans session), routes `POST /api/mcp/tokens` et `POST /api/mcp/tokens/{id}/revoke`, passage des jetons à la page d'administration.
- **`rust/src/html.rs`** : section « Accès agent (MCP) » (formulaire, secret affiché une fois, tableau des jetons, extrait de configuration client) ; extraction du calcul des cartes GTD (`home_rubrique`, `home_tasks`) vers un helper partagé pour que la page GTD et l'outil `list_active_tasks` appliquent exactement la même règle.
- **`rust/src/config.rs`** : `MCP_ENABLED` (défaut `true`), `MCP_RATE_LIMIT_PER_MINUTE` (défaut 120), origines et hôtes autorisés dérivés de `RP_ORIGIN`/`RP_ID`, avec surcharges facultatives `MCP_ALLOWED_ORIGINS` et `MCP_ALLOWED_HOSTS`.
- **`rust/src/lib.rs`** : déclaration des nouveaux modules.
- **`docs/mcp.md`** (nouveau), `README.md`, `docs/exploitation.md` : endpoint, outils, jetons, variables, exemples de configuration.
- **Node** : inchangé. Le serveur Node reste la référence de développement de l'interface ; l'endpoint MCP est une capacité du serveur de production Rust, et exposer un second mécanisme d'authentification dans un serveur qui ne sert pas la production élargirait inutilement la surface d'attaque. Les tests Playwright existants ne sont pas concernés.
- **Tests** : tests unitaires du modèle MCP (résolution, recherche, bornes, statuts), tests de routeur Rust (401/403/429, confinement entre comptes, révocation, création de jeton réservée à la session), test d'intégration avec un vrai client Streamable HTTP `rmcp`, script de vérification manuelle contre `cargo run`.
- **Exploitation** : aucun conteneur ni service supplémentaire, aucun changement de schéma S3 existant ; les nouvelles clés sont créées à la première utilisation. Retour arrière : retirer la route et la section ; les objets `mcp-tokens` restent inertes et supprimables.
