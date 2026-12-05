# Tasks

## 1. Modèle et route Node (`server.js`)

- [x] 1.1 Dans `server.js`, étendre `createNode(domain, parentId, { first = false } = {})` : avec `parentId` et `first`, insérer le nœud en tête de `children` (`unshift`), sinon conserver `push` ; documenter que `first` est sans effet sans parent. Vérifier avec `node --check server.js` et en relisant les deux appelants existants (`ensureDefaultProject` et la route de création).
- [x] 1.2 Dans `POST /domaine/:slug/api/nodes`, lire `position` et appliquer le tableau du design : `parentId` + `head` → premier enfant ; `parentId` seul ou `tail` → dernier enfant ; sans parent + `head` → `createProjectAtHead` (inchangé). Vérifier que la réponse conserve `X-New-Node-Id`, le parent déplié et la persistance du domaine.
- [x] 1.3 Dans `test/passkey-flow.js`, ajouter les cas : un POST `{ parentId, position: 'head' }` place le nouvel id avant les enfants existants et le déclare avec `data-parent` ; un POST `{ parentId }` le place après eux ; les lignes sont relues dans l'ordre affiché (`outlineLines`). Vérifié avec `node test/passkey-flow.js` (44 vérifications vertes, port 3456, sans navigateur).

## 2. Modèle et route Rust (`rust/src/model.rs`, `rust/src/app.rs`)

- [x] 2.1 Dans `rust/src/model.rs`, ajouter `create_node_at(domain, parent_id, first: bool)` et faire déléguer `create_node` avec `first: false` pour ne pas modifier ses appelants. Test unitaire `create_at_head_inserts_the_first_child` ajouté (premier enfant avant les enfants existants, ordre persisté après le parent, ajout par défaut conservé, `first` sans effet sans parent), vérifié par compilation de la cible de test ; l'exécution est couverte par 2.3.
- [x] 2.2 Dans `rust/src/app.rs`, `create_node_route` applique le même tableau que Node à partir de `boundary_params` (`position` lu en JSON ou en formulaire). Cas `create_child_route_honours_the_head_position` ajouté dans `mod http_tests` (`X-New-Node-Id`, fragment où la nouvelle ligne suit immédiatement son parent, ordre conservé après `GET`, ajout par défaut). Vérifié par compilation de la cible de test ; l'exécution est couverte par 2.3.
- [x] 2.3 Lancer `cd rust && cargo fmt --check` puis `cargo test --locked --all-targets` (toolchain locale du dépôt : `RUSTUP_HOME=.rustup`, `CARGO_HOME=.cargo`, `--offline` si nécessaire). `Cargo.lock` ne doit pas changer : aucune dépendance n'est ajoutée. **Vérifié par la CI GitHub (workflow « Rust », run n° 23, commit `cba720b`) : `Format` et `Tests` verts sur `ubuntu-latest`, `Cargo.lock` inchangé. En local, `cargo fmt --check` est vert et `cargo test` reste bloqué par Smart App Control (`os error 4551`) sur les binaires de test non signés.**

## 3. Client et cache (`public/app.js`, `public/sw.js`)

- [x] 3.1 Dans le gestionnaire délégué `.menu-item.add-child`, calculer `headOnly` comme dans le design (`selected-head` **et** aucune sous-ligne `.selected` via `subtreeRows`), puis appeler `createLine({ parentId, position: headOnly ? 'head' : null })`. Vérifié avec `node --check public/app.js` et par les cas e2e 10.3/10.4.
- [x] 3.2 Dans `createLine`, n'ajouter `position` au corps JSON que si `parentId` est fourni et `position` non nul ; le chemin `#add-project` continue d'envoyer `{ position: 'head' }` sans parent. Vérifié par les cas e2e 14.1 à 14.4, verts.
- [x] 3.3 Incrémenter `CACHE_VERSION` dans `public/sw.js` (valeur courante `v30`, passer à `v31`) puisque `public/app.js` est précaché. Vérifié par relecture du fichier.
- [x] 3.4 Dans `test/e2e/reindent.spec.js` (section 10), ajouter deux cas sur `LINES_FIXTURE` : sélection de groupe (`a` + `b1` + `b2`) puis clic sur « Ajouter une tâche » de `a` → le nouvel id est le dernier enfant de `a` (`rowIds` = `a, b1, b2, nouveau`) ; tête seule (premier clic sur la puce, pause > 500 ms pour éviter le repli, second clic) puis clic sur « Ajouter une tâche » de `a` → le nouvel id suit immédiatement `a` (`rowIds` = `a, nouveau, b1, b2`, `data-parent="a"`, `data-depth="1"`), et la place survit au rechargement. Vérifié : suite Playwright complète verte (143 tests, Edge en repli de Chrome absent).

## 4. Aide (`server.js`, `rust/src/html.rs`)

- [x] 4.1 Compléter la section « Ajouter une sous-tâche » de `renderGuidePage` (`server.js`) et de `render_guide_page` (`rust/src/html.rs`) avec la règle de place : en fin des sous-tâches quand la tâche mère et ses sous-tâches sont sélectionnées, juste sous la tâche mère quand seule la tâche mère est sélectionnée. Phrase identique dans les deux rendus, vérifiée par le test e2e 6.0.
- [x] 4.2 Dans `test/e2e/administration.spec.js` (test `6.0`), ajouter une assertion `toContainText` sur cette règle ; la liste des titres de sections reste inchangée. Vérifié : test 6.0 vert.
- [x] 4.3 Relire `docs/mcp.md` : `create_task` continue d'ajouter la tâche en fin d'enfants et n'a pas de sélection ; aucune modification n'y est attendue, le documenter dans le compte rendu de la tâche. Fait : `docs/mcp.md` inchangé, la phrase « en fin d'enfants » reste exacte pour l'outil MCP.

## 5. Vérifications d'intégration

- [x] 5.1 Lancer `npx @fission-ai/openspec validate place-new-task-by-selection --strict` et corriger tout écart entre les deltas et le comportement livré. `validate` est vert ; `--strict` ne remonte que l'avertissement préexistant de longueur sur l'exigence « Create a node », identique sur la spec actuelle de `main` et non corrigeable sans la scinder hors du périmètre de ce change.
- [x] 5.2 Relancer les suites complètes touchées (`npm test`, `npm run test:e2e`, `cd rust && cargo fmt --check && cargo test --locked --all-targets`) et vérifier que `git status` dans la copie principale ne montre que les artefacts de planification du change. **Vérifié : `node test/passkey-flow.js` 44/44, suite Playwright complète 143/143 (Edge en repli de Chrome absent), `cargo fmt --check` vert et `cargo test --locked --all-targets` vert en CI (run n° 23) ; le `git status` de la copie principale ne montre aucun fichier du change.**

## Workflow follow-up

- Créer le worktree du change avant toute modification de code : `git worktree add -b openspec/place-new-task-by-selection .worktrees/place-new-task-by-selection main`, puis `npm ci` dans le worktree.
- Après revue, fusionner la branche dans `main` (`git merge --no-ff`), retirer le worktree et la branche.
- Archiver le change avec `/opsx:archive` une fois toutes les cases cochées et la validation verte.
