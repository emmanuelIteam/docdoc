# Design

## Context

Voir `proposal.md` pour la motivation et `specs/` pour les exigences. Les contraintes qui façonnent la solution :

- **Un seul processus fait autorité.** La production est servie par le binaire Rust (`rust/`), déployé en une instance (`main.tf` fixe `max_scale = 1`). Chaque compte a un `SharedSpace` en cache (`AppState::space_for`), protégé par un `Mutex` ; les domaines sont des objets JSON S3 (`users/{userId}/domains/{id}.json`) relus au premier accès puis servis depuis le cache. Les sessions et l'OTP vivent aussi en mémoire.
- **Le modèle est un arbre.** `Domain { id, name, slug, order, labels, projects, displayOrder }` ; `Node { id, title, status, collapsed, children, extra }` ; `projects` contient les projets de premier niveau et leurs sous-tâches à toute profondeur ; `displayOrder` est le parcours préfixe, toujours réécrit. Les statuts sont `todo`, `in_progress`, `waiting`, `done`.
- **Aucune API JSON publique existante.** Les routes `/domaine/:slug/api/*` sont authentifiées par cookie de session et renvoient du HTML ou des fragments ; elles ne conviennent pas à un agent distant.
- **Le tableau GTD est une vue de l'arbre.** `html::home_rubrique` décide si une ligne active est listée — `in_progress` (« À faire ») ou `waiting` (« En attente »), et seulement si aucun descendant n'est actif — et `html::home_tasks` applique l'ordre naturel puis l'ordre manuel de la rubrique (`space.home_order`). L'outil MCP doit appliquer exactement cette règle, pas une variante.
- **Le serveur Node de référence n'est pas déployé.** Il reste la référence de développement de l'interface ; l'endpoint MCP est une capacité du serveur Rust de production (voir « Non-Goals »).
- **MCP est un standard daté.** Les clients négocient une révision ; la révision courante (`2026-07-28`) supprime les sessions de protocole, le flux GET et la reprise. Le SDK Rust officiel `rmcp` 3.x implémente cette révision et reste compatible avec `2025-11-25` et antérieures.

## Goals / Non-Goals

**Goals:**

- Un endpoint MCP distant unique (`POST /mcp`) servi par le processus qui possède déjà le cache et les écritures.
- Sept outils read/write bornés, avec des schémas d'entrée explicites et des erreurs stables.
- Une authentification par jeton personnel révocable, distincte de la session navigateur, avec un index de résolution en O(1).
- Des mutations atomiques du point de vue de la mémoire : une écriture S3 en échec ne laisse pas l'arbre en cache modifié.
- Aucun nouveau service, aucun nouveau secret de déploiement, aucun changement du format des objets existants.
- Documentation client et tests de protocole réels (pas seulement des tests de fonctions).

**Non-Goals:**

- Implémenter `/mcp` dans `server.js` : le serveur Node ne sert pas la production ; y ajouter un second mécanisme d'authentification élargirait la surface d'attaque et doublerait la maintenance. Les tests Playwright existants restent inchangés.
- OAuth 2.1 / Dynamic Client Registration : l'application est mono-utilisateur par espace, les jetons personnels couvrent le besoin sans serveur d'autorisation.
- Transport stdio ou SSE historique (`2024-11-05`) : Streamable HTTP est le seul transport des révisions supportées ; un client local peut utiliser un pont stdio générique s'il n'accepte que stdio.
- Outils de suppression, d'archivage, de restauration, de sauvegarde, de gestion des thèmes ou des comptes.
- Notifications serveur→client, ressources, prompts, tâches longues (extension Tasks), pagination par curseur.
- Parité avec une modification de l'interface : la seule surface UI ajoutée est la section d'administration des jetons.

## Decisions

### D1 — Monter MCP dans le processus Rust de production, pas dans un service séparé

Le service MCP est un `Router` axum monté sur `/mcp` dans `build_router`, avec accès à `AppState`.

**Pourquoi :** le cache `SharedSpace` est la source de vérité en mémoire. Un processus séparé qui lirait S3 directement ne verrait pas les mutations de l'interface et pourrait les écraser (perte de mise à jour), ou devrait recharger l'espace à chaque appel sans coordination. Le montage interne réutilise le même `Mutex` par compte que les routes web : les écritures de l'agent et celles de l'utilisateur sont sérialisées, sans verrou distribué.

**Alternatives rejetées :**

- *Serveur MCP Node/TS autonome lisant S3* : duplication du modèle (création, ordre d'affichage, projet par défaut), écritures concurrentes non coordonnées, second format d'authentification à maintenir.
- *Binaire Rust séparé réutilisant la bibliothèque* : même problème de cache ; il faudrait externaliser l'état ou verrouiller S3.
- *API JSON interne + proxy MCP* : deux surfaces à sécuriser, un saut réseau et un déploiement supplémentaire pour aucun gain.

### D2 — Streamable HTTP sans état, un seul endpoint `POST /mcp`

`StreamableHttpService` de `rmcp` est monté comme service Tower sur `/mcp`. Configuration : `legacy_session_mode = false` (les clients antérieurs sont aussi servis sans session), `json_response = true` (réponse JSON pour les outils sans notification), corps limité à 256 Kio. Un `GET`/`DELETE` renvoie 405 pour les clients `2026-07-28`.

**Pourquoi :** la révision `2026-07-28` est sans état ; le mode sans session évite de stocker des sessions MCP dans un processus qui redémarre et qui n'a pas de magasin partagé. Les outils sont des requêtes/réponses simples, donc le JSON évite l'analyse SSE côté client.

### D3 — Utiliser `rmcp` 3.x plutôt qu'une implémentation JSON-RPC maison

`rmcp` fournit la négociation de version, les en-têtes standard (`MCP-Protocol-Version`, `Mcp-Method`, `Mcp-Name`), la validation `Accept`/`Content-Type`, la gestion des erreurs JSON-RPC et le service Streamable HTTP. Les outils sont déclarés par `#[tool_router]` et des structures `schemars`.

**Pourquoi :** la conformité au protocole est le cœur du besoin ; une implémentation maison devrait suivre chaque révision et chaque règle d'en-tête. Le coût est une dépendance et un MSRV plus élevé.

**Conséquences :** `rmcp` 3.12 exige Rust 1.88 et l'édition 2024 pour ses propres crates. `rust/Cargo.toml` passe `rust-version` à `1.88` (la CI utilise `stable`, l'image épingle 1.100) ; `Cargo.lock` est régénéré et commité, car la CI lance `cargo test --locked`. Les dépendances de test activent `client` et `transport-streamable-http-client-reqwest` pour un test d'intégration réel.

**Alternative rejetée :** JSON-RPC écrit à la main (environ 300 lignes) pour éviter la dépendance ; séduisant mais fragile face aux évolutions de spécification et aux clients stricts.

### D4 — Authentification par jeton personnel Bearer, indexé par empreinte

Chaque requête `/mcp` porte `Authorization: Bearer docdoc_mcp_<43 caractères base64url>` (32 octets aléatoires). Le serveur calcule `SHA-256(secret)` (hex), lit l'index `users/by-mcp-token/{hash}.json` → `{ userId, tokenId }`, puis le fichier `users/{userId}/mcp-tokens.json` pour vérifier que l'entrée existe encore. Le compte n'est jamais accepté d'un argument.

**Pourquoi :** les clients MCP distants savent envoyer un en-tête Bearer ; un jeton est révocable, attribuable (libellé, dernière utilisation) et n'expose pas le cookie de session au client. L'index par empreinte donne une résolution O(1) sans parcourir les comptes, comme l'index `users/by-email/` existant. Le secret est à haute entropie : un SHA-256 simple suffit (pas de sel ni de KDF lent).

**Alternatives rejetées :**

- *Réutiliser le cookie de session* : un agent hors navigateur ne peut pas s'authentifier par passkey ; transmettre le cookie à un client tiers est pire.
- *OAuth 2.1* : serveur d'autorisation, métadonnées, DCR, rotation de refresh tokens — disproportionné pour un espace personnel.
- *Mot de passe BASIC* : pas de révocation par appareil, journalisation risquée, un seul secret partagé.
- *mTLS* : gestion de certificats clients lourde côté client MCP.

### D5 — Format et cycle de vie des jetons

`users/{userId}/mcp-tokens.json` :

```json
{
  "version": 1,
  "tokens": [
    {
      "id": "6f1c…",
      "label": "Claude Desktop",
      "hash": "<sha256 hex>",
      "createdAt": "2026-12-04T18:00:00Z",
      "lastUsedAt": "2026-12-04T18:42:00Z"
    }
  ]
}
```

Index : `users/by-mcp-token/{hash}.json` = `{ "userId": "...", "tokenId": "..." }`.

- Maximum 10 jetons actifs par compte ; un 11e est refusé.
- Libellé obligatoire, 1 à 60 caractères, échappé au rendu.
- Création : écrire d'abord l'enregistrement, puis l'index ; si l'index échoue, le jeton est inutilisable (401) et l'enregistrement orphelin est supprimé au mieux. Une réponse d'erreur ne révèle jamais le secret.
- Révocation : retirer l'enregistrement, réécrire la liste (supprimer l'objet si vide), supprimer l'index. Un jeton révoqué ne résout plus.
- `lastUsedAt` : mis à jour au plus une fois par heure et par jeton, en tâche de fond (`tokio::spawn`) pour ne pas ajouter une écriture S3 à chaque appel. Une perte occasionnelle de cette métadonnée est acceptable.
- Les jetons ne sont pas exportés : `backup_document` ne lit que thèmes/domaines/archives/ordre, donc l'exclusion est structurelle ; un test la verrouille.

### D6 — Middleware d'authentification avant le service MCP, identité transmise par les extensions

```
route_layer(from_fn_with_state(state, mcp_auth))
  ├─ MCP_ENABLED=false            → 404
  ├─ Bearer absent/malformé       → 401 + WWW-Authenticate: Bearer
  ├─ hash → index → account       → 401 si inconnu
  ├─ entrée absente de la liste   → 401
  ├─ limite de débit du jeton     → 429 + Retry-After
  ├─ lastUsedAt (≤ 1×/h)          → spawn best-effort
  └─ req.extensions.insert(McpAuth { user_id, token_id, email })
```

`rmcp` injecte les `http::request::Parts` de la requête dans les extensions du message JSON-RPC (`request.extensions_mut().insert(part)`), pour le chemin avec session comme pour le chemin sans état. Un outil lit donc `context.extensions.get::<http::request::Parts>()`, puis `parts.extensions.get::<McpAuth>()`. Si une version future du SDK cessait de transmettre les `Parts`, le repli est un `tower::Layer` qui construit un service MCP par requête en capturant `McpAuth` dans la fabrique.

**Origines et hôtes** : `StreamableHttpServerConfig::with_allowed_origins` et `with_allowed_hosts` sont alimentés par `RP_ORIGIN` (origine complète) et par l'hôte de `RP_ORIGIN`/`RP_ID`, plus `localhost`, `127.0.0.1`, `::1`. En production, `RP_ORIGIN` est obligatoire et HTTPS. Une requête sans `Origin` (client non navigateur) passe ; une origine étrangère reçoit 403 ; un hôte étranger est refusé avant le traitement MCP. En développement sans `RP_ORIGIN`, la validation d'origine reste désactivée (comme aujourd'hui pour WebAuthn), et les hôtes par défaut de `rmcp` (loopback) s'appliquent.

**Limitation de débit** : fenêtre glissante simple en mémoire, par `token_id`, 120 requêtes/minute par défaut (`MCP_RATE_LIMIT_PER_MINUTE`, `0` = illimité). Elle couvre `initialize`, `tools/list` et `tools/call`. Le stockage est un `HashMap<String, VecDeque<Instant>>` derrière un `Mutex` dans `McpLimiter`, purgé paresseusement ; une instance unique suffit, comme les sessions.

### D7 — Contrat des outils

| Outil | Entrée | Sortie | Erreurs |
| --- | --- | --- | --- |
| `list_domains` | `{}` | `{ domains: [{ id, name, slug, order, project_count }] }` | — |
| `list_projects` | `{ domain }` | `{ domain: { id, name, slug }, projects: [{ id, title, status, task_count }] }` | `domain_not_found`, `ambiguous_domain` |
| `list_active_tasks` | `{ domain?, rubrique? }` | `{ rubriques: [{ id, label, tasks: [{ id, title, status, domain, project, path, depth, position }] }], count }` | `invalid_rubrique`, `domain_not_found`, `ambiguous_domain` |
| `create_task` | `{ domain, project, title, parent_task_id? }` | `{ task: { id, title, status, domain, project, parent_id, path, depth } }` | `invalid_title`, `domain_not_found`, `ambiguous_domain`, `project_not_found`, `ambiguous_project`, `parent_task_not_found`, `storage_error` |
| `search_tasks` | `{ keywords, domain?, project?, status?, limit? }` | `{ matches: [{ id, title, status, domain, project, path, depth }], count, truncated }` | `invalid_keywords`, `invalid_status`, `domain_not_found`, `ambiguous_domain`, `project_not_found` |
| `update_task_status` | `{ task_id, status, scope?, domain? }` | `{ task: { id, title, status }, domain, project, updated_count, scope }` | `task_not_found`, `invalid_status`, `domain_not_found`, `ambiguous_domain`, `storage_error` |
| `get_task_tree` | `{ domain, project?, root_task_id?, depth?, max_nodes? }` | `{ roots: [{ id, title, status, collapsed, children }], domain, node_count, truncated }` | `domain_not_found`, `project_not_found`, `task_not_found`, `ambiguous_*` |

Règles transverses :

- **Bornes** : titre ≤ 500 caractères Unicode après `trim`, mots-clés ≤ 200, limite de recherche 20 par défaut / 50 max, profondeur 3 par défaut / 10 max, nœuds 500 par défaut / 2 000 max. `schemars` expose ces bornes ; le code les revérifie (les clients ne sont pas fiables).
- **Résolution du domaine** : correspondance exacte sur `slug`, sinon égalité sur le nom normalisé (NFD, marques combinantes retirées, minuscules, espaces compactés). Zéro → `domain_not_found` ; plusieurs → `ambiguous_domain` avec `[{ id, name, slug }]`. L'identifiant n'est pas accepté (le slug est stable et public dans l'URL).
- **Résolution du projet** : identifiant exact, sinon titre normalisé parmi les nœuds de premier niveau. Plusieurs → `ambiguous_project` avec `[{ id, title }]`. Un projet est toujours un nœud racine de `Domain.projects`.
- **Recherche** : termes séparés par des espaces, tous exigés (ET), sur le titre normalisé uniquement ; filtres domaine/projet/statut optionnels ; parcours déterministe domaines triés (`order`, puis nom), puis préfixe de l'arbre ; `truncated` si au moins une correspondance au-delà de la limite.
- **Liste active** : extraire le calcul du tableau GTD de `html.rs` (`home_rubrique`, `has_active_descendant`, `home_tasks`, `reorder_home_bucket`, `ancestor_chain`) vers un helper partagé, par exemple `space::board_tasks(&Space)`, consommé à la fois par `render_home_board` et par `list_active_tasks`. Le helper renvoie, par rubrique, les tâches listées avec domaine, nœud, ancêtres et position après ordre manuel. `list_active_tasks` ne réimplémente ni la règle « une branche, une carte » ni l'ordre ; il filtre par domaine et par rubrique, puis mappe en JSON. `rubrique` vaut `in_progress` (« À faire ») ou `waiting` (« En attente ») ; absent = les deux, renvoyées dans cet ordre, éventuellement vides. Une tâche renvoyée porte sa `position` (0-based) dans la liste renvoyée pour sa rubrique, filtres appliqués ; l'ordre du tableau reste celui de l'ordre manuel.
- **Mise à jour** : `scope = "head"` par défaut (plus sûr) ; `"subtree"` applique à la descendance à toute profondeur et compte les nœuds modifiés. `domain` facultatif : sans lui, la tâche est cherchée dans tous les domaines du compte (les identifiants sont des UUID, donc unique en pratique) ; avec lui, la recherche est bornée et plus rapide.
- **Arbre** : racine = domaine (tous les projets), projet, ou tâche ; `root_task_id` l'emporte sur `project` ; chaque nœud renvoie `id`, `title`, `status`, `collapsed`, `children` ; les enfants coupés par la profondeur ou le budget de nœuds sont omis et `truncated` vaut `true` ; `roots` est toujours un tableau, `node_count` compte les nœuds effectivement renvoyés.
- **Sortie structurée** : chaque succès renvoie un texte court (résumé lisible) et `structuredContent` ; les schémas d'entrée sont générés par `schemars`, les schémas de sortie ne sont pas déclarés (les clients lisent `structuredContent`, et les tests couvrent la forme des réponses). Chaque échec renvoie `isError: true` et `structuredContent: { code, message, candidates? }`.
- **Aucun argument de compte** ; les schémas sont `additionalProperties: false`, donc `userId`, `account` ou `space` sont rejetés comme arguments inconnus.

### D8 — Lecture : le cache de l'espace, jamais S3

Les lectures (`list_*`, `search_tasks`, `get_task_tree`) prennent le `Mutex` du `SharedSpace` et parcourent les domaines en mémoire. Aucun appel S3, donc latence faible et cohérence avec la page que l'utilisateur vient de modifier. Le prix est qu'une écriture externe au processus (édition manuelle du bucket) n'est pas vue tant que l'espace n'est pas invalidé — c'est déjà le comportement des pages et de l'interface.

### D9 — Écriture : copie par domaine, persistance avant publication

`create_task` et `update_task_status` suivent le même schéma :

1. verrouiller l'espace du compte ;
2. résoudre le domaine, cloner son `Domain` (`Clone`), muter le clone ;
3. recalculer `display_order = ensure_display_order(&clone.projects, …)` ;
4. sérialiser et écrire `users/{userId}/domains/{id}.json` ;
5. seulement en cas de succès, remplacer l'entrée dans `space.domains`, `rebuild_domain_list`, puis répondre ;
6. en cas d'échec, laisser l'espace intact et répondre `storage_error`.

**Pourquoi :** les handlers web mutent l'espace puis persistent et ignorent l'erreur d'écriture (`let _ = …`), ce qui laisse mémoire et stockage diverger. Pour un agent qui enchaîne les appels, une erreur silencieuse produirait des identifiants de tâches inexistantes au prochain redémarrage. Le clonage par domaine est petit (quelques centaines de nœuds) et le verrou est déjà tenu par les handlers web, donc le coût reste négligeable.

**Limite assumée :** le verrou est tenu pendant l'écriture S3, comme dans les handlers existants ; un S3 lent bloque les autres requêtes du même compte, pas des autres comptes.

### D10 — Section d'administration et routes de gestion des jetons

- `GET /administration` : `admin_page` lit en plus `mcp_tokens::list(state.storage, user_id)` et passe les jetons à `html::render_admin_page`. La section `#admin-mcp` suit la section Sauvegarde.
- `POST /api/mcp/tokens` (session obligatoire) : valide le libellé, crée le jeton, stocke `(user_id → (token_id, secret, Instant))` dans un « flash » en mémoire à durée de vie 60 s, puis redirige en 303 vers `/administration?mcp_token=<id>`.
- `GET /administration?mcp_token=<id>` : consomme le flash (une seule fois, lié à l'utilisateur) et rend la page avec le secret en clair, un avertissement et `Cache-Control: no-store`. Flash absent/expiré : message « secret plus disponible, recréez un jeton ». Ce mécanisme évite de mettre le secret dans une URL ou de le stocker durablement.
- `POST /api/mcp/tokens/{id}/revoke` : révoque et redirige vers `/administration#admin-mcp`.
- Un jeton d'un autre compte est un 404 (pas de révélation d'existence).
- Pas de JavaScript requis : formulaires HTML classiques. La protection CSRF repose sur le cookie `SameSite=Lax` existant et sur le fait que les mutations sont des POST same-site ; c'est la posture actuelle de toutes les mutations d'administration.

### D11 — Configuration

| Variable | Défaut | Rôle |
| --- | --- | --- |
| `MCP_ENABLED` | `true` | Désactive la route (404) sans redéploiement. |
| `MCP_RATE_LIMIT_PER_MINUTE` | `120` | Limite par jeton ; `0` = illimité. |
| `MCP_ALLOWED_ORIGINS` | `RP_ORIGIN` | Liste séparée par des virgules ; surcharge la dérivation. |
| `MCP_ALLOWED_HOSTS` | hôte de `RP_ORIGIN`/`RP_ID` + loopback | Hôtes acceptés par la validation `Host`. |

Aucun secret nouveau : les jetons sont générés à la demande et stockés hachés. En production, `RP_ORIGIN` est déjà obligatoire ; l'endpoint hérite donc d'une origine HTTPS connue.

### D12 — Journalisation

Un `tracing::info!` par appel d'outil : `mcp.tool`, `mcp.token_id`, `mcp.user_id`, `mcp.outcome` (`ok`/`error`), `mcp.code`, `mcp.duration_ms`. Les échecs d'authentification journalisent le motif (`missing`, `malformed`, `unknown`, `revoked`, `rate_limited`) et l'adresse IP seulement si elle est déjà disponible pour les autres journaux. Jamais le secret, jamais le titre, jamais le contenu de la requête.

### D13 — Tests

1. **Unitaires (`mcp.rs`, `mcp_auth.rs`, `space.rs`)** : normalisation (accents, casse, espaces), résolution ambiguë, recherche ET et bornes, arbre tronqué, liste active (mère sans descendant actif, branche à une seule carte, `todo`/`done` exclus, ordre manuel, filtres), statuts head/subtree, validation de titre, format et hachage du jeton, limiteur (fenêtre et isolement par jeton).
2. **Routeur (`app.rs`)** : `build_router(test_state())` + `tower::ServiceExt::oneshot` — 401 sans jeton / jeton inconnu / jeton révoqué, 403 origine étrangère, 429 après dépassement, `tools/list` (sept outils, aucun destructif), `tools/call` list-active/create/search/update/tree, confinement entre deux comptes, création de jeton refusée sans session, révocation refusée pour le jeton d'un autre compte, 404 quand `MCP_ENABLED=false`.
3. **Intégration réelle** : démarrer `axum::serve` sur `127.0.0.1:0`, créer un jeton par le chemin de stockage, connecter un client `rmcp` Streamable HTTP avec l'en-tête Bearer, exécuter `initialize` → `tools/list` → `tools/call` et vérifier le cycle create → search → update → tree. Si l'API client de `rmcp` ne permet pas d'ajouter l'en-tête simplement, le test fait les mêmes échanges en JSON-RPC brut avec `reqwest` (déjà utilisé par `storage.rs`), ce qui vérifie au moins le transport et les en-têtes.
4. **Non-régression** : `cargo test`, `cargo fmt --check` ; les suites Playwright Node restent inchangées et doivent rester vertes (aucun asset ni route web modifiés).

### D14 — Documentation

`docs/mcp.md` : présentation, endpoint, création/révocation d'un jeton, tableau des outils avec exemples d'entrée/sortie, codes d'erreur, exemples de configuration (Claude Code en ligne de commande, client JSON `mcpServers`), bonnes pratiques (un jeton par client, révocation, HTTPS, `MCP_ENABLED=false`). Renvois depuis `README.md` et `docs/exploitation.md`.

## Risks / Trade-offs

- **`rmcp` est une grosse dépendance et impose Rust 1.88** → épingler 3.12, mettre à jour `Cargo.lock`, vérifier `cargo test --locked` en CI, garder l'image à 1.100. Si le build devient problématique, repli documenté : implémentation JSON-RPC minimale du seul sous-ensemble utilisé (initialize/list/call), sans changer les specs.
- **Le secret est affiché une seule fois** → un utilisateur qui ferme l'onglet doit recréer un jeton ; la révocation et la liste limitent la gêne. Le flash de 60 s évite de le perdre sur un simple rechargement.
- **Le verrou d'espace est tenu pendant l'écriture S3** → un S3 lent bloque les requêtes du même compte ; c'est déjà le cas des mutations web, et les appels MCP sont bornés (une écriture par mutation).
- **Une écriture S3 réussie mais un crash avant la réponse** laisse la tâche créée sans que l'agent connaisse son identifiant ; l'agent peut la retrouver par `search_tasks`. Aucun doublon n'est créé par le serveur (pas de rejeu automatique).
- **Jetons dans les fichiers de configuration des clients** → un jeton par client, libellé explicite, dernière utilisation visible, révocation immédiate, aucun jeton dans les sauvegardes ni les journaux. Un jeton volé donne accès aux tâches du compte (pas aux passkeys ni à l'email) et peut être révoqué sans changer les passkeys.
- **Validation d'origine désactivée sans `RP_ORIGIN`** (développement) → en production `RP_ORIGIN` est déjà obligatoire ; la documentation rappelle que `MCP_ENABLED=false` coupe l'endpoint.
- **Le client MCP peut être ancien** → `legacy_session_mode = false` sert aussi les révisions antérieures sans session ; les révisions antérieures à `2025-03-26` ne sont pas supportées, ce qui correspond au support de `rmcp` et à l'état du parc.
- **Pas de parité Node** → un développeur qui teste uniquement `npm start` ne voit pas `/mcp` ; `cargo run` est la cible de développement de cette capacité, documentée dans `docs/mcp.md`.

## Migration Plan

1. Mettre à jour `rust/Cargo.toml` et `Cargo.lock` ; vérifier `cargo fmt --check` et `cargo test --locked`.
2. Déployer le binaire : la route `/mcp` est active par défaut, aucun jeton n'existe, donc tout appel reçoit 401.
3. Depuis `/administration`, créer un jeton, copier le secret, configurer le client MCP, vérifier `initialize` et `tools/list`.
4. Surveiller les journaux (`mcp.*`) et la dernière utilisation dans l'administration ; révoquer un jeton suspect.
5. Retour arrière : remettre `MCP_ENABLED=false` (immédiat, sans redéploiement) ou republier l'image précédente ; les fichiers `mcp-tokens.json` et `users/by-mcp-token/*` restent inertes et peuvent être supprimés sans migration. Aucun objet existant n'est modifié.

## Open Questions

Aucune question bloquante. Deux points sont volontairement différés, sans effet sur les specs ni sur le découpage :

- Faut-il un jour un pont stdio packagé (`docdoc-mcp-stdio`) pour les clients qui n'acceptent que stdio ? Un pont générique suffit aujourd'hui ; à décider si un tel client est réellement utilisé.
- Faut-il exposer un outil `get_task` (tâche seule, sans arbre) ? `search_tasks` et `get_task_tree` couvrent le besoin ; à ajouter seulement si les agents le réclament.
