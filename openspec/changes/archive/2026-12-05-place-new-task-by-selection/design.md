## Context

La sélection n'existe que dans le DOM : `public/app.js` pose les classes `.selected` sur les lignes du groupe et `.selected-head` sur la tête, et aucun état n'est envoyé au serveur. Le fragment d'outline renvoyé par une création remplace `#outline` (`swapOutlineHtml`) et efface donc la sélection.

La route de création `POST /domaine/:slug/api/nodes` accepte déjà un `parentId` (action « + ») et un `position: "head"` (bouton `#add-project` de l'en-tête, sans parent). Côté serveur, `createNode` ajoute toujours l'enfant en dernier (`children.push`) et `createProjectAtHead` insère le projet en tête (`projects.unshift`). `persistDomain` / `refresh_display_order` réécrivent l'ordre d'affichage en parcours préfixe à chaque mutation : la place dans `children` suffit à déterminer la position affichée et persistée.

Le seul précédent de « portée lue depuis la sélection » est la portée des statuts : `renderLine` pose un `hx-vals` calculé par `window.outlineSubtreeHasSelected` (`public/app.js`), qui teste si une sous-ligne de la tête est `.selected`. Le clic sur « + » est déjà piloté par le client (il lui faut `X-New-Node-Id` pour ouvrir le titre) : il peut donc résoudre la position avant l'envoi, sans que le serveur ait à connaître la sélection.

## Goals / Non-Goals

**Goals:**

- La position de la nouvelle sous-tâche est décidée au moment du clic, à partir de la sélection réelle de la ligne cliquée, et transportée par la route existante.
- Le serveur reste sans état de sélection : il applique un `position` explicite et retombe sur le comportement actuel quand il est absent.
- Les deux implémentations (`server.js`, `rust/`) acceptent le même couple `parentId` + `position` et produisent le même balisage et le même ordre persisté.

**Non-Goals:**

- Restaurer la sélection après le remplacement de l'outline : la création ouvre le champ de titre de la nouvelle ligne, comme aujourd'hui.
- Changer le comportement d'Entrée, du glisser-déposer, du bouton `#add-project` ou de l'outil MCP `create_task`.
- Ajouter un état de sélection persisté, un nouvel attribut de nœud ou un champ à `displayOrder`.
- Décider la place autrement que par la sélection (par exemple toujours en tête, ou selon la position du curseur).

## Decisions

### 1. La position est résolue dans le client, au clic, depuis la sélection vive

Le gestionnaire de `.menu-item.add-child` calcule, avant l'appel à `createLine` :

```js
const headOnly =
  line.classList.contains('selected-head') &&
  !subtreeRows(line).some((row) => row.classList.contains('selected'));
```

`subtreeRows` est déjà le helper qui décrit le bloc affiché d'une ligne ; c'est la même source que la portée des statuts. La condition exige **les deux** termes : une ligne survolée mais non sélectionnée n'est pas `.selected-head`, donc elle reste dans le cas « non sélectionnée » même si, par construction, aucune de ses sous-lignes n'est sélectionnée. Sans ce premier terme, `!subtreeRows(...).some(selected)` serait vrai pour toute ligne non sélectionnée et déplacerait le comportement par défaut.

`createLine` reçoit `position` et l'ajoute au corps JSON dans le seul cas `parentId` fourni : `{ parentId }` ou `{ parentId, position: 'head' }`. Le chemin `#add-project` continue d'envoyer `{ position: 'head' }` sans `parentId`.

*Alternatives écartées :*

- **Faire lire la sélection par le serveur** (en-tête ou champ supplémentaire) : le serveur ne peut pas connaître le DOM ; il faudrait inventer un protocole de sélection pour une décision qui tient en une expression côté client.
- **Ajouter une route dédiée `POST …/nodes/first`** : elle dupliquerait la résolution du domaine, la persistance, le calcul de `reveal` et le rendu du fragment pour la seule différence d'index d'insertion.
- **Décider du `position` à partir de `data-depth` ou du nombre d'enfants** : la sélection est la seule information demandée par la spécification ; la déduire du nombre d'enfants donnerait un résultat différent de l'attendu.

### 2. La route existante gagne `position: "head"` pour un enfant

| `parentId` | `position` | Effet |
| --- | --- | --- |
| fourni | `head` | enfant inséré en **première** position (`children.unshift`), donc juste sous le parent |
| fourni | absent ou `tail` | enfant ajouté en **dernière** position (`children.push`, inchangé) |
| absent | `head` | projet inséré en tête de l'outline (inchangé) |
| absent | absent ou `tail` | projet ajouté en fin de liste (inchangé) |

Ce tableau étend celui du change `add-project-button` sans en changer les lignes existantes : un client antérieur qui n'envoie jamais `position` avec un `parentId` garde exactement le comportement actuel, et un serveur antérieur qui recevrait `position` avec un `parentId` l'ignorerait (il ajoute en fin) — le décalage entre les deux versions d'un déploiement ne produit donc jamais un ordre incohérent, seulement l'ancienne place.

Le nœud créé garde son titre par défaut `Nouvelle tâche`, son statut `todo`, `collapsed: false`, et la réponse conserve `X-New-Node-Id` ainsi que l'expansion du parent : rien ne change pour le client au-delà de la position.

*Alternatives écartées :*

- **Un booléen `first: true`** dans le corps : moins lisible que le `position` déjà employé par la même route, et deux vocabularies pour une seule notion.
- **Un entier d'index** : ouvre une surface d'API inutile (insertion arbitraire) que ni la spécification ni l'interface ne demandent.

### 3. Un helper d'insertion par langage, sans dupliquer la construction du nœud

- `server.js` : `createNode(domain, parentId, { first = false } = {})` ; `first` n'a d'effet qu'avec un `parentId` (`children.unshift` au lieu de `children.push`). `ensureDefaultProject` continue d'appeler `createNode(domain, null)`.
- `rust/src/model.rs` : `create_node_at(domain: &mut Domain, parent_id: Option<&str>, first: bool) -> Option<Node>` porte l'insertion ; `create_node(domain, parent_id)` délègue avec `first: false` pour ne pas toucher ses appelants (`create_node_route`, `ensure_default_project`). Dans les deux cas, l'ordre d'affichage est recalculé par le parcours préfixe (`persistDomain` / `refresh_display_order`), donc l'id du nouvel enfant se retrouve immédiatement après celui de son parent.

*Alternatives écartées :*

- **Construire le nœud deux fois** (une fonction « premier enfant », une fonction « dernier enfant ») : dupliquerait le titre par défaut, le statut, le repli et la mise à jour de l'ordre — exactement le genre de duplication qui a déjà divergé entre les deux serveurs.
- **Insérer puis déplacer le nœud** : deux écritures persistées et un rendu intermédiaire pour un seul index.

### 4. Le repli du parent et la révélation restent inchangés

La route déplie déjà le parent quand un enfant est créé (`parent.collapsed = false`), avant de rendre le fragment. Un premier enfant inséré sous une ligne repliée est donc visible, directement sous elle, avant les sous-lignes qui étaient masquées. Le client retrouve la nouvelle ligne par `X-New-Node-Id` et ouvre son titre avec tout le texte sélectionné : la position d'insertion ne change rien à ce chemin.

### 5. L'aide décrit la règle, pas l'implémentation

La section « Ajouter une sous-tâche » des deux pages d'aide (`renderGuidePage` dans `server.js`, `render_guide_page` dans `rust/src/html.rs`) gagne la phrase qui distingue les deux sélections. Le titre de section et l'ordre des sections restent identiques : le test `6.0` de `test/e2e/administration.spec.js` continue de passer, et seule une assertion de contenu y est ajoutée.

## Risks / Trade-offs

- **Une ligne survolée n'est pas sélectionnée** → elle garde l'insertion en fin, comportement actuel. C'est le repli le moins surprenant : sans sélection, il n'y a pas d'intention de place, et rien ne change pour un utilisateur qui n'a jamais utilisé la sélection.
- **La paire demandée est contre-intuitive** (groupe → fin, tête seule → tête) → elle est écrite telle quelle dans les spécifications et répétée dans l'aide, avec un scénario de test par cas. Si l'intention était l'inverse, seule la condition `headOnly` du client et les scénarios changeraient, pas le transport ni le modèle.
- **Le fragment remplace la sélection, qui n'est pas restaurée** → l'utilisateur nomme la nouvelle ligne immédiatement ; la sélection de la mère, elle, était de toute façon invalidée par l'insertion. Aucune régression par rapport à aujourd'hui.
- **Deux serveurs à faire évoluer** → la route et le helper sont testés des deux côtés (cas Node dans `test/passkey-flow.js`, cas Rust dans `mod http_tests` et tests unitaires de `model.rs`), et le e2e Playwright couvre le comportement perçu sur `server.js`.
- **Cache du service worker** → `public/app.js` est précaché : `CACHE_VERSION` est incrémenté, sinon une installation existante continuerait d'envoyer l'ancien corps sans `position`.
