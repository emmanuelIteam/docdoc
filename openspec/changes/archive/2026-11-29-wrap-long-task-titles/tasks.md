## 1. Repli des titres

- [x] 1.1 Dans `public/style.css`, sur `.title`, ajouter `min-width: 0`, puis `overflow-wrap: break-word` et `overflow-wrap: anywhere`, avec un commentaire expliquant la chaîne : sans `min-width: 0` l'élément flex refuse de rétrécir ; un titre-URL élargit alors la page ; sur mobile le viewport de mise en page s'élargit et `position: sticky` se cale hors de l'écran visible, ce qui fait disparaître la barre.
- [x] 1.2 Vérifier que le repli couvre le texte et les liens de tâche inline (`.title a` : `overflow-wrap` s'hérite) ainsi que le fantôme de glisser, qui clone la ligne.
- [x] 1.3 Vérifier qu'aucun autre conteneur de l'outline ne peut déborder : `.ancestry-label` (ellipse), `.topbar h1` (ellipse), `.title-input` (`overflow-wrap: break-word` déjà présent) ; ne rien changer à ces règles.
- [x] 1.4 Vérifier à 390 px et à 1280 px qu'un titre long se replie sans modifier la puce, l'indentation, la hauteur minimale (2,475 rem sous 640 px), la profondeur ni l'ordre d'affichage.

## 2. Cache PWA

- [x] 2.1 Dans `public/sw.js`, incrémenter `CACHE_VERSION` de `v28` à `v29` (`style.css` est précaché).

## 3. Tests

- [x] 3.1 Dans `test/e2e/reindent.spec.js`, ajouter une fixture dont un titre est une URL d'au moins 100 caractères (par exemple `https://www.wedi.net/fileadmin/...`), placée comme tâche d'un projet pour que la ligne soit visible sous la barre.
- [x] 3.2 Ajouter un cas à 390 px : `document.documentElement.scrollWidth <= window.innerWidth` (tolérance 1 px), le titre occupe plus d'une ligne, et la puce comme l'indentation sont inchangées.
- [x] 3.3 Ajouter un cas de collage : après `window.scrollTo(0, 600)`, `#topbar` a `position: sticky` et `getBoundingClientRect().top` vaut 0 à 1 px près ; la chaîne reflète la première ligne visible et le libellé épinglé n'est pas rogné.
- [x] 3.4 Vérifier que le cas 12.6 (chaîne lisible à 390 px, sans débordement) passe toujours et que les cas desktop (1280 px) sont inchangés.
- [x] 3.5 Lancer la suite avec le navigateur disponible — Chrome, ou Edge via une configuration locale non versionnée si Chrome n'est pas installé, comme pour le change `add-project-button` ; la règle de repli est vérifiée par le cas 15.1 (`overflow-wrap` calculé).

## 4. Spécifications

- [x] 4.1 Reporter les exigences **Replier les longues chaînes des titres** et **Garder la barre épinglée collée malgré un titre long** dans `openspec/specs/project-outliner/spec.md` à l'archivage du changement (delta : `specs/project-outliner/spec.md`).

## 5. Vérifications

- [x] 5.1 Aucun JavaScript n'étant modifié, `node --check` n'est pas concerné ; lancer `npm run test:e2e`.
- [x] 5.2 Recette sur le téléphone : ouvrir le domaine signalé, vérifier que l'URL se replie, que la page ne se dézoome plus (`window.innerWidth` reste proche de 360) et que le nom du domaine comme la hiérarchie restent collés pendant le défilement.
- [x] 5.3 Lancer `openspec validate wrap-long-task-titles --strict` : le changement est valide.


