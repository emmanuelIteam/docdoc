# Tasks

## 1. Dépendances et squelette

- [ ] 1.1 Ajouter `rmcp` 3.12 aux dépendances Rust (`server`, `macros`, `schemars`, `transport-streamable-http-server`) et les fonctionnalités client (`client`, `transport-streamable-http-client-reqwest`) aux dépendances de test ; passer `rust-version` à `1.88` ; vérifier `cargo check` puis `cargo test --locked` après régénération de `Cargo.lock`.
- [ ] 1.2 Déclarer `pub mod mcp;` et `pub mod mcp_auth;` dans `rust/src/lib.rs`, créer les fichiers avec un test trivial, et vérifier que `cargo test` les exécute.
- [ ] 1.3 Ajouter à `Config` les champs `mcp_enabled` (défaut `true`), `mcp_rate_limit_per_minute` (défaut `120`, `0` = illimité), `mcp_allowed_origins` (défaut `RP_ORIGIN`) et `mcp_allowed_hosts` (hôte de `RP_ORIGIN`/`RP_ID` + loopback) avec leur lecture d'environnement ; vérifier par des tests unitaires de `config.rs` que les défauts et les surcharges sont corrects.

## 2. Jetons d'accès et authentification

- [ ] 2.1 Ajouter à `storage.rs` les constructeurs `mcp_tokens_key(user_id)` (`users/{userId}/mcp-tokens.json`) et `mcp_token_index_key(hash)` (`users/by-mcp-token/{hash}.json`) ; vérifier par des tests unitaires que les clés sont exactes et confinées au préfixe du compte pour le premier, globals pour le second.
- [ ] 2.2 Implémenter la génération d'un jeton (`docdoc_mcp_` + 32 octets base64url), la validation de format (longueur, alphabet, préfixe) et le hachage SHA-256 hex ; vérifier par des tests unitaires : deux générations diffèrent, un jeton valide est accepté, un jeton tronqué ou mal préfixé est refusé, le hash est stable.
- [ ] 2.3 Implémenter la persistance des jetons (`load`, `create`, `revoke`, `list`, 10 actifs maximum, libellé 1–60 caractères) et l'index de résolution, en écrivant l'enregistrement avant l'index et en nettoyant un index orphelin ; vérifier par des tests avec le stockage mémoire : création, lecture, limite, révocation, suppression de l'index, absence du secret en clair dans l'objet stocké.
- [ ] 2.4 Implémenter la résolution `hash → { userId, tokenId } → enregistrement`, avec refus si le compte, l'enregistrement ou l'index manque ; vérifier par des tests : jeton d'un compte A résolu vers A, jeton inconnu → aucun compte, index orphelin → refus.
- [ ] 2.5 Implémenter la mise à jour paresseuse de `lastUsedAt` (au plus une fois par heure, en tâche de fond, sans échec bloquant) ; vérifier par un test avec une horloge injectée ou un seuil manipulé que deux appels rapprochés n'écrivent qu'une fois.
- [ ] 2.6 Implémenter `McpLimiter` (fenêtre glissante par `token_id`, 120/minute par défaut, purge paresseuse, `0` = illimité) ; vérifier par des tests : dépassement → refus avec délai d'attente, retour à la normale après la fenêtre, isolement entre deux jetons.
- [ ] 2.7 Implémenter le middleware `mcp_auth` (404 si désactivé, 401 + `WWW-Authenticate` si absent/mal formé/inconnu/révoqué, 403 origine, 429 limite, insertion de `McpAuth` dans les extensions) ; vérifier par des tests de routeur `tower::oneshot` couvrant chaque code de réponse.

## 3. Outils MCP

- [ ] 3.1 Construire `McpServer` (`#[tool_router]`, état `AppState`) et les outils `list_domains` et `list_projects` ; vérifier par des tests de routeur que les domaines et projets du compte sont renvoyés avec leurs identifiants et que ceux d'un autre compte sont absents.
- [ ] 3.2 Implémenter la normalisation des noms (NFD, marques combinantes, minuscules, espaces compactés) et les résolveurs domaine (`slug` puis nom) et projet (identifiant puis titre), avec erreurs `domain_not_found`, `ambiguous_domain`, `project_not_found`, `ambiguous_project` et candidats ; vérifier par des tests unitaires, dont deux domaines homonymes et deux projets homonymes.
- [ ] 3.3 Implémenter `create_task` en copie-par-domaine (titre 1–500 caractères, projet obligatoire, parent facultatif, statut `todo`, ajout en fin d'enfants, `display_order` recalculé, écriture S3 avant publication en mémoire) ; vérifier par des tests : création racine, sous-tâche, titre vide, projet inconnu, échec d'écriture simulé laissant l'arbre inchangé.
- [ ] 3.4 Implémenter `search_tasks` (mots en ET, insensible casse/accents, filtres domaine/projet/statut, limite 20 par défaut et 50 maximum, ordre déterministe, `count` et `truncated`) ; vérifier par des tests : accents, casse, mot manquant, filtre domaine, filtre statut, troncature et aucun résultat.
- [ ] 3.5 Implémenter `update_task_status` (quatre statuts, portée `head` par défaut ou `subtree`, domaine facultatif, `updated_count`, écriture avant publication) ; vérifier par des tests : `done` sur la tête seule, `in_progress`, `waiting`, cascade `subtree` à deux profondeurs, statut invalide, tâche inconnue, échec d'écriture sans modification mémoire.
- [ ] 3.6 Implémenter `get_task_tree` (racine domaine/projet/tâche, profondeur 3→10, nœuds 500→2 000, enfants coupés omis, `node_count` et `truncated`) ; vérifier par des tests : arbre complet, profondeur limitée, racine projet, racine tâche, troncature par budget.
- [ ] 3.7 Extraire le calcul des cartes GTD de `html.rs` (`home_rubrique`, `has_active_descendant`, `home_tasks`, `reorder_home_bucket`, `ancestor_chain`) en helper partagé `space::board_tasks`, faire consommer ce helper par `render_home_board`, puis implémenter `list_active_tasks` (rubriques « À faire » et « En attente », filtres domaine/rubrique, une branche une carte, ordre manuel, `position`) ; vérifier par des tests : mère sans descendant actif listée, branche à une seule carte, `todo`/`done` exclus, filtre de domaine, `rubrique` invalide, tableau vide, ordre manuel reflété dans les positions — et par la suite GTD existante de `html.rs`, inchangée.
- [ ] 3.8 Déclarer les schémas d'entrée/sortie `schemars` (`additionalProperties: false`, bornes documentées) et mapper chaque échec en `CallToolResult` `isError: true` avec `{ code, message, candidates? }` ; vérifier par un test `tools/list` que les sept outils et aucun outil destructif sont exposés, et par des tests d'appel que chaque code d'erreur est atteignable.
- [ ] 3.9 Vérifier que chaque outil retrouve `McpAuth` via les `http::request::Parts` injectées par `rmcp` et n'utilise que le compte du jeton ; vérifier par un test de routeur avec deux jetons et deux comptes : chaque appel ne voit que son espace, et un champ `userId`/`account`/`space` est refusé.

## 4. Administration des jetons

- [ ] 4.1 Ajouter à `html.rs` la section `#admin-mcp` (titre, explication, URL `/mcp`, formulaire de création, état vide, tableau libellé/création/dernière utilisation, bouton de révocation, extrait de configuration client), rendue après Sauvegarde et réutilisant les classes de formulaire et de tableau existantes ; vérifier par un test de routeur que la page contient la section, l'URL et l'extrait, y compris sans jeton.
- [ ] 4.2 Charger la liste des jetons dans `admin_page` et l'afficher sans jamais montrer de secret ni d'empreinte ; vérifier par un test de routeur que seuls libellé et dates apparaissent.
- [ ] 4.3 Ajouter `POST /api/mcp/tokens` (session obligatoire, libellé validé, 10 maximum, flash en mémoire de 60 s lié à l'utilisateur, redirection 303 vers `/administration?mcp_token=<id>`) et la consommation unique du flash dans `GET /administration`, la réponse qui affiche le secret portant `Cache-Control: no-store` ; vérifier par des tests : création, affichage unique, seconde lecture sans secret, libellé vide refusé, 11e jeton refusé, création sans session refusée.
- [ ] 4.4 Ajouter `POST /api/mcp/tokens/{id}/revoke` (suppression de l'enregistrement et de l'index, 404 si le jeton appartient à un autre compte, redirection vers `#admin-mcp`) ; vérifier par un test de routeur que le jeton révoqué reçoit 401 sur `/mcp` et que l'autre jeton du compte fonctionne encore.

## 5. Montage, configuration et documentation

- [ ] 5.1 Monter `/mcp` dans `build_router` derrière `mcp_auth`, avec `StreamableHttpServerConfig` sans session (`legacy_session_mode = false`, `json_response = true`, corps 256 Kio), origines/hôtes issus de la configuration et `MCP_ENABLED=false` → 404 ; vérifier par des tests de routeur : `POST` initialise, `GET` → 405, désactivation → 404, origine étrangère → 403.
- [ ] 5.2 Ajouter les champs de journalisation `mcp.tool`, `mcp.token_id`, `mcp.user_id`, `mcp.outcome`, `mcp.code`, `mcp.duration_ms` sans secret ni titre ; vérifier par relecture du code et par un test qui capture les traces d'un appel réussi et d'un échec.
- [ ] 5.3 Rédiger `docs/mcp.md` (endpoint, création/révocation d'un jeton, tableau des sept outils avec exemples, codes d'erreur, configuration Claude Code et client JSON, bonnes pratiques, `MCP_ENABLED=false`) et ajouter les renvois dans `README.md` et `docs/exploitation.md` ; vérifier que chaque commande et chaque extrait du document correspond au comportement testé.

## 6. Vérification d'intégration

- [ ] 6.1 Ajouter un test d'intégration qui démarre le routeur sur `127.0.0.1:0`, crée un jeton, se connecte en Streamable HTTP avec `Authorization: Bearer`, puis exécute `initialize`, `tools/list` et le cycle `create_task` → `search_tasks` → `list_active_tasks` → `update_task_status` → `get_task_tree` ; vérifier que le test passe avec un vrai client `rmcp` (ou, à défaut, des échanges JSON-RPC bruts avec `reqwest`) et sans accès réseau sortant.
- [ ] 6.2 Ajouter `scripts/mcp-smoke.mjs` (client HTTP minimal, sans dépendance npm) qui se connecte à un serveur lancé par `cargo run`, liste les sept outils et exécute le cycle complet, `list_active_tasks` comprise, avec un jeton fourni par variable d'environnement ; vérifier le script contre un serveur local et documenter son usage dans `docs/mcp.md`.
- [ ] 6.3 Exécuter `cargo fmt --check`, `cargo test --locked`, `cargo clippy --all-targets` (facultatif, sans nouveau avertissement bloquant), `npx @fission-ai/openspec validate add-mcp-task-server`, et vérifier que `git diff --stat` ne touche ni `server.js`, ni `public/`, ni `test/e2e/` ; consigner les résultats.
- [ ] 6.4 Mettre à jour `proposal.md` et `design.md` si l'implémentation a dû s'écarter d'une décision (API `rmcp`, format du flash, noms de modules) ; vérifier que les specs n'ont pas besoin d'être ajustées et que la validation reste verte.

## Workflow follow-up

- Archiver le changement après revue, avec `/opsx:archive`, quand toutes les tâches sont cochées et la validation verte.
- Vérifier que la spec archivée contient bien les quatre deltas (`mcp-task-access`, `mcp-access-tokens`, `space-administration`, `user-space`).
