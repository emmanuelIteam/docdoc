# Serveur MCP

docdoc expose un serveur MCP (Model Context Protocol) qui permet à un agent IA de lire et de manipuler un compte : créer un domaine, créer un projet, créer une tâche, en retrouver une par mots-clés, changer son état, lister les tâches actives du tableau GTD et explorer l'arborescence.

Le serveur est servi par l'implémentation Rust de production (`rust/`), dans le même processus que l'application : les écritures de l'agent et celles de l'interface partagent le même cache et sont sérialisées.

## Endpoint

| Élément | Valeur |
| --- | --- |
| URL | `https://docdoc.re/mcp` (ou `http://localhost:3000/mcp` en local) |
| Transport | Streamable HTTP, sans session (révision MCP `2026-07-28`, compatible avec les révisions antérieures) |
| Authentification | `Authorization: Bearer docdoc_mcp_…` |
| Méthodes | `POST` ; `GET` et `DELETE` répondent `405` |
| Réponses | `application/json` pour les outils sans notification |

L'endpoint est aussi protégé par la validation d'origine et d'hôte (protection contre le rebinding DNS) et par une limite de 120 requêtes par minute et par jeton (`429` avec `Retry-After`). `MCP_ENABLED=false` le désactive entièrement (`404`).

## Créer un jeton

1. Ouvrir **Administration → Accès agent (MCP)**.
2. Saisir un libellé (par exemple « Claude Desktop »), puis **Créer un jeton**.
3. Copier le secret affiché : il n'est plus jamais visible ensuite. Seule son empreinte SHA-256 est conservée.
4. Pour révoquer un accès, utiliser **Révoquer** sur la ligne du jeton. L'effet est immédiat.

Un compte peut avoir 10 jetons actifs. Les jetons ne figurent ni dans la sauvegarde JSON, ni dans les URL, ni dans les journaux.

## Configurer un client

### Claude Code

```bash
claude mcp add --transport http docdoc https://docdoc.re/mcp \
  --header "Authorization: Bearer docdoc_mcp_…"
```

### Client JSON (`mcpServers`)

```json
{
  "mcpServers": {
    "docdoc": {
      "type": "http",
      "url": "https://docdoc.re/mcp",
      "headers": {
        "Authorization": "Bearer docdoc_mcp_…"
      }
    }
  }
}
```

En local, remplacer l'URL par `http://localhost:3000/mcp` après avoir lancé `cargo run`. Le client doit accepter `application/json` et `text/event-stream`.

## Outils

Les identifiants de domaine sont des slugs (`maison`) ou des noms ; les identifiants de projet et de tâche sont des UUID renvoyés par les outils de lecture. Les statuts sont `todo` (« En projet »), `in_progress` (« En cours » sur un domaine, « À faire » sur le tableau GTD), `waiting` (« En attente ») et `done` (« Terminé »).

### `list_domains`

Aucun argument. Renvoie les domaines du compte, dans l'ordre d'affichage.

```json
{ "domains": [{ "id": "…", "name": "Maison", "slug": "maison", "order": 0, "project_count": 3 }] }
```

### `list_projects`

`{ "domain": "maison" }` — renvoie les projets de premier niveau.

```json
{ "domain": { "id": "…", "name": "Maison", "slug": "maison" },
  "projects": [{ "id": "…", "title": "Cuisine", "status": "todo", "task_count": 4 }] }
```

### `list_active_tasks`

`{ "domain": "maison", "rubrique": "waiting" }` — les deux champs sont facultatifs ; `rubrique` vaut `in_progress` (« À faire ») ou `waiting` (« En attente »), absent = les deux. La règle du tableau GTD s'applique : une branche n'est représentée que par sa ligne active la plus profonde, et l'ordre manuel du compte est respecté.

```json
{ "rubriques": [
    { "id": "in_progress", "label": "À faire", "tasks": [
      { "id": "…", "title": "Réparer la porte", "status": "in_progress",
        "domain": { "id": "…", "name": "Maison", "slug": "maison" },
        "project": { "id": "…", "title": "Cuisine" },
        "path": [{ "id": "…", "title": "Cuisine" }], "depth": 1, "position": 0 }
    ] },
    { "id": "waiting", "label": "En attente", "tasks": [] }
  ], "count": 1 }
```

### `create_domain`

`{ "name": "Cuisine" }` — crée un domaine vide, avec un identifiant neuf, un slug unique et l'ordre suivant. Un nom déjà porté par un domaine du compte (à la casse et aux accents près) est refusé : `duplicate_domain`. Le domaine créé n'a aucun projet ; `create_project` en ajoute un, et l'interface ajoute sa ligne « Nouveau projet » si le domaine est ouvert avant.

```json
{ "domain": { "id": "…", "name": "Cuisine", "slug": "cuisine", "order": 2, "project_count": 0 } }
```

### `create_project`

`{ "domain": "cuisine", "title": "Plan d'assemblage" }` — crée un projet de premier niveau au statut `todo`, à la fin des projets du domaine. Un titre déjà porté par un projet du domaine est refusé : `duplicate_project`.

```json
{ "project": { "id": "…", "title": "Plan d'assemblage", "status": "todo",
  "domain": { "id": "…", "name": "Cuisine", "slug": "cuisine" },
  "path": [{ "id": "…", "title": "Plan d'assemblage" }], "depth": 0 } }
```

Cycle complet pour ouvrir un espace de travail : `create_domain` → `create_project` → `create_task` avec le titre du projet créé.

### `create_task`

`{ "domain": "maison", "project": "Cuisine", "title": "Purger le radiateur" }` — `parent_task_id` est facultatif pour créer une sous-tâche. La tâche est créée au statut `todo`, en fin d'enfants, et persiste immédiatement.

```json
{ "task": { "id": "…", "title": "Purger le radiateur", "status": "todo",
  "domain": { "id": "…", "name": "Maison", "slug": "maison" },
  "project": { "id": "…", "title": "Cuisine" },
  "path": [{ "id": "…", "title": "Cuisine" }], "depth": 1 } }
```

Le projet doit exister : `create_task` ne crée jamais de projet ni de domaine implicitement. Utiliser `list_projects` pour obtenir son identifiant ou son titre exact, ou `create_project` pour l'ouvrir.

### `search_tasks`

`{ "keywords": "reparer porte", "domain": "maison", "status": "in_progress", "limit": 20 }` — recherche insensible à la casse et aux accents, tous les mots devant figurer dans le titre. `domain`, `project`, `status` et `limit` sont facultatifs (limite 20 par défaut, 50 au maximum).

```json
{ "matches": [{ "id": "…", "title": "Réparer la porte", "status": "in_progress",
  "domain": { "id": "…", "name": "Maison", "slug": "maison" },
  "project": { "id": "…", "title": "Cuisine" },
  "path": [{ "id": "…", "title": "Cuisine" }], "depth": 1 }],
  "count": 1, "truncated": false }
```

### `update_task_status`

`{ "task_id": "…", "status": "done" }` — `scope` vaut `head` (défaut, la tâche seule) ou `subtree` (elle et tous ses descendants). `domain` est facultatif ; sans lui, la tâche est cherchée dans tous les domaines du compte.

```json
{ "task": { "id": "…", "title": "Réparer la porte", "status": "done",
  "domain": { "id": "…", "name": "Maison", "slug": "maison" },
  "project": { "id": "…", "title": "Cuisine" },
  "path": [{ "id": "…", "title": "Cuisine" }], "depth": 1 },
  "updated_count": 1, "scope": "head" }
```

### `get_task_tree`

`{ "domain": "maison", "project": "Cuisine", "depth": 3 }` — `project` et `root_task_id` sont facultatifs et mutuellement prioritaires (`root_task_id` gagne) ; `depth` va de 1 à 10 (3 par défaut), `max_nodes` de 1 à 2 000 (500 par défaut).

```json
{ "domain": { "id": "…", "name": "Maison", "slug": "maison" },
  "roots": [{ "id": "…", "title": "Cuisine", "status": "todo", "collapsed": false,
    "children": [{ "id": "…", "title": "Réparer la porte", "status": "done",
      "collapsed": false, "children": [] }] }],
  "node_count": 2, "truncated": false }
```

## Erreurs

Un échec d'outil est un résultat MCP marqué `isError: true`, avec un contenu structuré :

```json
{ "code": "domain_not_found", "message": "Aucun domaine « cave » dans cet espace." }
```

| Code | Cause |
| --- | --- |
| `invalid_argument` | Argument mal formé, portée inconnue, filtre de projet sans domaine. |
| `invalid_title` | Titre vide ou de plus de 500 caractères. |
| `invalid_name` | Nom de domaine vide ou de plus de 500 caractères. |
| `invalid_keywords` | Mots-clés vides ou de plus de 200 caractères. |
| `invalid_status` | Statut hors `todo`, `in_progress`, `waiting`, `done`. |
| `invalid_rubrique` | Rubrique hors `in_progress` ou `waiting`. |
| `domain_not_found` | Aucun domaine de ce nom dans le compte. |
| `duplicate_domain` | Un domaine du compte porte déjà ce nom. |
| `duplicate_project` | Un projet du domaine porte déjà ce titre. |
| `ambiguous_domain` | Plusieurs domaines portent ce nom ; `candidates` les liste. |
| `project_not_found` | Aucun projet de ce nom dans le domaine. |
| `ambiguous_project` | Plusieurs projets portent ce titre ; `candidates` les liste. |
| `task_not_found` | Aucune tâche de cet identifiant. |
| `parent_task_not_found` | La tâche parente n'appartient pas au projet. |
| `storage_error` | L'écriture du domaine a échoué ; l'arbre en mémoire reste inchangé. |
| `unauthorized` | Jeton absent au moment de l'appel (le middleware répond normalement `401`). |

## Sécurité

- Un jeton est lié à un seul compte ; aucun argument `userId`, `account` ou `space` n'est accepté.
- Aucun outil destructif : pas de suppression, d'archivage, de restauration, de sauvegarde ni de gestion de compte.
- Les mutations suivent une copie par domaine : le domaine est écrit avant d'être publié dans le cache, donc une erreur S3 ne laisse pas la mémoire dans un état partiel.
- Les appels sont journalisés (`mcp.tool`, `mcp.token_id`, `mcp.user_id`, `mcp.outcome`, `mcp.code`, `mcp.duration_ms`) sans le secret ni les titres.
- En production, `RP_ORIGIN` doit être l'origine HTTPS publique ; l'endpoint hérite de la terminaison TLS du proxy.

## Vérifier localement

```bash
cd rust
cargo run
```

Créer un jeton depuis `http://localhost:3000/administration`, puis :

```bash
MCP_URL=http://localhost:3000/mcp MCP_TOKEN=docdoc_mcp_… node scripts/mcp-smoke.mjs
```

Le script (`scripts/mcp-smoke.mjs`, sans dépendance npm) initialise la session, vérifie la présence des neuf outils, puis exécute le cycle `list_domains` → `list_projects` → `create_task` → `search_tasks` → `list_active_tasks` → `update_task_status` → `get_task_tree`. Il crée une vraie tâche `[smoke]` dans le premier domaine et premier projet trouvés ; la supprimer ensuite depuis l'interface.
