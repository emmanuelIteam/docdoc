## Why

L'action « + » du menu d'une ligne (« Ajouter une tâche ») insère aujourd'hui la nouvelle sous-tâche en **dernier enfant** du parent, quelle que soit la sélection. Or le clic porte sur une ligne dont l'état de sélection exprime deux intentions différentes : quand la sélection couvre la tâche mère **et** ses sous-tâches (le groupe), la nouvelle tâche complète le groupe et doit apparaître à sa fin ; quand **seule la tâche mère** est sélectionnée, la nouvelle tâche doit apparaître **juste sous elle**, en tête de la liste de ses sous-tâches — c'est là que le regard et le curseur la cherchent, et c'est la position qu'Entrée donne déjà à une ligne sœur. Aujourd'hui, ce second cas la place après toutes les sous-lignes existantes, parfois très loin de la ligne sur laquelle l'utilisateur vient de cliquer, et il faut ensuite la faire glisser pour la remonter.

## What Changes

- **La place de la nouvelle sous-tâche suit la sélection vive**, au moment du clic sur « + » :
  - tête sélectionnée avec au moins une de ses sous-lignes (groupe) → la nouvelle tâche est insérée **à la fin** de la liste des sous-tâches ;
  - tête seule sélectionnée, aucune sous-ligne sélectionnée → la nouvelle tâche est insérée **au début** de la liste des sous-tâches, donc immédiatement sous la tâche mère ;
  - ligne non sélectionnée (menu atteint au survol) → la nouvelle tâche reste insérée **à la fin**, comportement actuel conservé.
- **`POST /domaine/:slug/api/nodes` accepte `position: "head"` avec un `parentId`** : le nouveau nœud devient alors le **premier enfant** du parent. Sans `position`, ou avec `position: "tail"`, il reste le **dernier enfant**. `position: "head"` sans `parentId` garde son sens actuel : un projet inséré en tête de l'outline.
- **Aide** : la section « Ajouter une sous-tâche » de la page Aide explique la place de la nouvelle ligne selon la sélection.
- **Aucune rupture de données** : la hiérarchie porte toujours l'ordre, l'ordre d'affichage persisté reste le parcours préfixe de l'arbre, et aucun domaine enregistré n'est migré. L'outil MCP `create_task` n'est pas concerné : il n'a pas de sélection et continue d'ajouter la tâche en fin d'enfants.
- **Les deux serveurs restent interchangeables** : la règle est portée à l'identique par `server.js` et par `rust/`, avec le même couple `parentId` + `position` sur la route.

## Capabilities

### New Capabilities

- (aucune)

### Modified Capabilities

- `node-management` : la création d'un enfant depuis le menu d'une ligne choisit sa place parmi les sous-tâches d'après la sélection (tête seule → premier enfant ; groupe → dernier enfant ; ligne non sélectionnée → dernier enfant).
- `outline-display-order` : un nœud inséré comme **premier enfant** d'une ligne est affiché directement sous elle, avant ses sous-lignes existantes (nouvelle exigence), et l'exigence d'insertion en dernier enfant devient conditionnelle à une insertion en fin de groupe.
- `user-guide` : la page Aide documente la place de la nouvelle sous-tâche selon la sélection.

## Impact

- **`public/app.js`** : le gestionnaire de `.menu-item.add-child` résout la position depuis la sélection (`.selected-head` et `subtreeRows`, comme la portée des statuts) et la transmet à `createLine`, qui l'ajoute au corps JSON du POST ; `position` reste absente pour le bouton `#add-project`.
- **`server.js`** : `createNode(domain, parentId, { first })` et lecture de `position` dans `POST /domaine/:slug/api/nodes` ; section « Ajouter une sous-tâche » de `renderGuidePage`.
- **`rust/src/model.rs`** : insertion en première position dans les enfants (`create_node_at`, `create_node` déléguant à l'identique pour ses appelants existants).
- **`rust/src/app.rs`** : `create_node_route` lit `position` pour un `parentId` fourni ; section correspondante dans `render_guide_page` (`rust/src/html.rs`).
- **`public/sw.js`** : incrément de `CACHE_VERSION` (`app.js` est précaché).
- **Tests** : cas Node dans `test/passkey-flow.js` (premier enfant via `position: "head"`, dernier enfant par défaut), cas Rust dans `mod http_tests` (`app.rs`) et tests unitaires de `model.rs`, section 10 de `test/e2e/reindent.spec.js` (clic « + » avec sélection de groupe et avec tête seule), et assertion sur le nouveau texte de la page Aide dans `test/e2e/administration.spec.js`.
- **Aucune nouvelle dépendance, aucune nouvelle route, aucune migration** : la route de création existante gagne une valeur de paramètre déjà présente, et les clients qui n'envoient pas `position` gardent le comportement actuel.
