## Why

Sur un téléphone, la barre d'en-tête d'une page de domaine — le nom du domaine et la hiérarchie des tâches mères — cesse de coller dès qu'une ligne de l'outline contient une longue suite de caractères sans espace, typiquement une URL. `.title` (`public/style.css`) est un élément flex sans `min-width: 0` ni `overflow-wrap` : il refuse de descendre sous sa largeur minimale et déborde de la ligne au lieu de se replier. La page devient alors plus large que l'écran ; Chrome Android élargit le viewport de mise en page à la largeur du contenu et dézoome pour le faire tenir — mesuré sur le téléphone de l'utilisateur : `1020 × 1749` au lieu de `360 × 617`, soit la largeur de la ligne d'URL. Dans ce viewport élargi, `position: sticky; top: 0` se cale sur le bord du viewport de mise en page, que le défilement fait sortir de l'écran visible : le bandeau disparaît dès les premiers pixels. Replier la tâche qui porte l'URL fait revenir la largeur à 360 px et rétablit le collage.

C'est aussi un défaut visible sans défiler : les URL sont coupées net au bord droit au lieu de se replier, alors que le champ d'édition (`overflow-wrap: break-word`) se replie déjà. L'affichage et l'édition d'un même titre ne se comportent donc pas de la même façon.

## What Changes

- **Repli des longues chaînes dans le titre** : `.title` reçoit `min-width: 0` et `overflow-wrap: anywhere` (avec `overflow-wrap: break-word` en repli pour les moteurs qui ignorent `anywhere`). Une URL — ou toute suite sans espace — se replie dans la largeur de la ligne au lieu de la faire déborder.
- **La page ne s'élargit plus** : la largeur du document reste celle de la fenêtre (`scrollWidth <= clientWidth`) ; plus de défilement horizontal, donc plus d'élargissement du viewport ni de dézoom sur mobile.
- **Le collage est préservé** : la barre de hiérarchie reste collée en haut pendant le défilement, y compris quand une ligne contient une URL, ce que l'exigence « Keep the domain name and the parent-task hierarchy pinned while scrolling » suppose déjà.
- **Affichage et édition cohérents** : le titre affiché se replie comme le champ d'édition ; la puce, l'indentation, la hauteur minimale et l'anatomie de la ligne épinglée restent inchangées.
- **Hors périmètre** : troncature ou ellipse des titres, `word-break: break-all`, largeur maximale imposée à la page, barre de hiérarchie (son libellé garde son ellipse), nom du domaine (ellipse existante), cibles de minification (défaut distinct), modèle, routes et données.
- **Cache PWA** : `CACHE_VERSION` est incrémenté, `style.css` étant un fichier précaché.

## Capabilities

### New Capabilities

Aucune.

### Modified Capabilities

- `project-outliner` : deux nouvelles exigences — **Replier les longues chaînes des titres** (repli dans la largeur de la ligne, largeur du document stable, invariants de puce, d'indentation, de profondeur, de parent et d'ordre, cohérence avec le champ d'édition) et **Garder la barre épinglée collée malgré un titre long** (collage préservé, nom du domaine affiché, libellé épinglé contenu dans la barre).

## Impact

- **`public/style.css`** : `.title` — `min-width: 0`, `overflow-wrap: break-word` puis `overflow-wrap: anywhere`, avec un commentaire expliquant le lien entre débordement horizontal, viewport élargi et collage.
- **`public/sw.js`** : `CACHE_VERSION` de `v28` à `v29` (`style.css` est précaché).
- **`test/e2e/reindent.spec.js`** : fixture avec un titre-URL d'une centaine de caractères, et cas à 390 px — aucun débordement horizontal, titre replié sur plusieurs lignes, barre collée à `top ≈ 0` après défilement, libellé épinglé non rogné. Le cas 12.6 existant est conservé.
- **`openspec/specs/project-outliner/spec.md`** : exigences reportées à l'archivage du changement.
- **Aucun impact** sur `server.js`, `rust/`, les données, les routes, l'édition, l'indentation, la sélection, le glisser-déposer ou la barre de hiérarchie : le correctif est une règle CSS servie à l'identique par les deux implémentations.
- **Vérification** : `npm run test:e2e` (avec Edge si Chrome n'est pas installé sur la machine, comme pour le change `add-project-button`), puis recette sur le téléphone avec la tâche qui porte l'URL signalée.
- **Retour arrière** : retirer les déclarations ajoutées à `.title` et rétablir `CACHE_VERSION` ; aucune donnée n'est concernée.
