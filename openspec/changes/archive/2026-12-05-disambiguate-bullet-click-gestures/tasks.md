# Tasks

## 1. Geste de clic côté client (`public/app.js`)

- [x] 1.1 Remplacer la constante `DOUBLE_CLICK_MS = 500` par `COLLAPSE_GESTURE_MS = 1000`, passer la comparaison de `<=` à `<` (une seconde pile est un clic de sélection) et réécrire le commentaire du gestionnaire : double clic rapide (< 1 s, même puce, ≤ 8 px) = pliage ; second clic lent (≥ 1 s) = clic de sélection qui ne plie pas. Vérifier avec `node --check public/app.js` et en relisant le bloc des lignes 594-710 : le chemin lent retombe bien sur le cycle `isHead` / `hadSubtreeSelected`, sans nouvel état.
- [x] 1.2 Vérifier que la remise à zéro de `lastBulletClick` reste complète : clic ailleurs, clic supprimé après glisser tactile, et avant `toggleLineCollapse` (sinon un pliage suivi d'un clic dans la seconde pourrait plier deux fois). Un contrôle visuel du code suffit, `node --check` doit rester vert.

## 2. Page Aide et cache (`server.js`, `rust/src/html.rs`, `public/sw.js`)

- [x] 2.1 Dans `renderGuidePage` (`server.js`) et `render_guide_page` (`rust/src/html.rs`), réécrire à l'identique la section « Replier ou déplier une ligne » : « Double-cliquez rapidement, en moins d'une seconde, sur le bouton de sélection pour replier ou déplier la ligne et ses sous-lignes. Un second clic sur la même puce, une seconde ou plus après le précédent, ne plie pas : il poursuit le cycle de sélection (d'abord la tête seule, puis de nouveau la ligne et ses sous-lignes). » Vérifier que les deux paragraphes sont mot pour mot identiques (`Select-String` sur les deux fichiers ou relecture côte à côte).
- [x] 2.2 Mettre à jour la puce « second clic » de la section « Sélectionner une ligne et ouvrir son menu » dans les deux rendus : « Un clic sélectionne la ligne et ses sous-lignes ; un second clic sur la tête, une seconde ou plus après le précédent, ne sélectionne que celle-ci (un clic plus rapproché plie ou déplie la ligne). » Vérifier l'identité du texte dans `server.js` et `rust/src/html.rs`.
- [x] 2.3 Dans `test/e2e/administration.spec.js` (test `6.0`), ajouter une assertion `toContainText('ne plie pas')` sur la page Aide ; les titres de sections restent inchangés. Vérifier avec `npx playwright test test/e2e/administration.spec.js` (ou la configuration Edge de repli si Chrome est absent).
- [x] 2.4 Incrémenter `CACHE_VERSION` dans `public/sw.js` (valeur courante `v30`, passer à `v31`) puisque `public/app.js` est précaché. Vérifier par relecture du fichier.

## 3. Tests du rythme des clics (`test/e2e/reindent.spec.js`, section 11)

- [x] 3.1 Adapter le test `11.8` (« deux clics espacés ne replient pas ») : la pause passe de 700 ms à 1200 ms, et le test vérifie en plus que la ligne n'est pas repliée, que la tête reste `.selected-head` et que la sous-ligne a perdu `.selected`. Vérifier avec `npx playwright test test/e2e/reindent.spec.js -g "11.8"`.
- [x] 3.2 Ajouter le test `11.9` « deux clics à 600 ms replient » : deux `page.mouse.click` sur le centre de la puce à 600 ms d'intervalle replient la ligne et masquent sa sous-ligne. C'est le garde-fou de l'élargissement du seuil (ce cas ne pliait pas avant). Vérifier avec `-g "11.9"`.
- [x] 3.3 Ajouter le test `11.10` « un second clic lent ré-élargit la sélection sans plier » : clic (groupe), pause de 1200 ms, clic (tête seule), pause de 1200 ms, clic (groupe de nouveau) ; la ligne n'est jamais repliée et la sous-ligne redevient `.selected`. Vérifier avec `-g "11.10"`.
- [x] 3.4 Relancer la section 11 complète (`npx playwright test test/e2e/reindent.spec.js -g "11\."`) puis `npm run test:e2e` en entier ; aucune régression sur les cas tactiles et les autres sections.
- [x] 3.5 Après fusion de `main` (où `place-new-task-by-selection` est archivé), porter la pause de l'utilitaire `selectHeadOnly` de `test/e2e/reindent.spec.js` de 700 ms à 1 200 ms : sans cela, le second clic tombe dans la fenêtre du pliage et le test `10.4` échoue. Vérifier avec `npx playwright test test/e2e/reindent.spec.js -g "10\."`.

## 4. Vérifications d'intégration

- [x] 4.1 Lancer `npm test` (port 3456, sans navigateur) : le serveur Node et les routes ne changent pas, la suite doit rester verte.
- [x] 4.2 Dans `rust/`, lancer `cargo fmt --check` puis `cargo test --locked --all-targets` (toolchain locale du dépôt : `RUSTUP_HOME=.rustup`, `CARGO_HOME=.cargo`, `--offline` si nécessaire) : seule la chaîne d'aide de `html.rs` change, `Cargo.lock` ne doit pas bouger.
- [x] 4.3 Lancer `npx @fission-ai/openspec validate disambiguate-bullet-click-gestures --strict` et corriger tout écart entre les deltas et le comportement livré.
- [x] 4.4 Vérifier que `git status` dans la copie principale ne montre que les artefacts de planification du change, et que le worktree du change ne contient aucun fichier temporaire ni `rust/target/`.

## Workflow follow-up

- Créer le worktree du change avant toute modification de code : `git worktree add -b openspec/disambiguate-bullet-click-gestures .worktrees/disambiguate-bullet-click-gestures main`, puis `npm ci` dans le worktree.
- Le change `place-new-task-by-selection` est fusionné et archivé : sa pause e2e de 700 ms a été portée à 1 200 ms (tâche 3.5).
- Après revue, fusionner la branche dans `main` (`git merge --no-ff`), retirer le worktree et la branche.
- Archiver le change avec `/opsx:archive` une fois toutes les cases cochées et la validation verte.
