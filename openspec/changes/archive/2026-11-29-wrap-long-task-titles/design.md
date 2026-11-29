## Context

Une ligne de l'outline est un `<li class="line">` plat, `display: flex`, qui porte sa profondeur dans `--depth` et son parent dans `data-parent`. Son titre `.title` est un élément flex (`flex: 1 1 auto`, `min-width` implicite `auto`) sans `overflow-wrap`. Le champ d'édition qui le remplace, `.title-input`, déclare déjà `overflow-wrap: break-word`.

La barre de hiérarchie (`#topbar.topbar-sticky`) est `position: sticky; top: 0` dans `.content` ; ses ancêtres `.content`, `.shell` et `body` sont mesurés `overflow: visible`, et `.content` fait toute la hauteur de la page (2943 px sur le domaine signalé). Le collage est donc correctement calculé : le relevé sur le téléphone donne `HEADER#topbar.topbar topbar-sticky`, `position: sticky`, `top: 0px`.

Le défaut vient d'ailleurs. Sur le même téléphone, la page du domaine mesure `viewport = 1020 × 1749` alors que la page GTD mesure `360 × 617`, et `1020 px` correspond à la largeur de la ligne qui contient l'URL. Chrome Android élargit le viewport de mise en page à la largeur du contenu insécable et dézoome pour le faire tenir ; dans ce viewport élargi, `position: sticky; top: 0` se cale sur un bord que le défilement fait sortir de l'écran visible. Replier la tâche qui porte l'URL ramène la largeur à 360 px et le collage réapparaît. La cause est donc **la largeur de la page**, pas la règle de collage.

## Goals / Non-Goals

**Goals :**

- Replier une longue suite sans espace (URL) dans la largeur de la ligne, sans la couper.
- Garantir que la largeur du document reste celle de la fenêtre, à toute largeur et avec n'importe quel titre.
- Préserver le collage de la barre de hiérarchie sur une page qui contient un titre-URL.
- Aligner l'affichage sur le comportement du champ d'édition, qui se replie déjà.
- Aucun changement de modèle, de route, de donnée, ni de l'anatomie de la ligne.

**Non-Goals :**

- Tronquer ou ellipser les titres (le contenu doit rester lisible).
- Changer la barre de hiérarchie, son anatomie ou son ellipse de libellé.
- Changer le nom du domaine (`h1`, ellipse existante) ou la barre d'étiquettes.
- Corriger les cibles navigateur de la minification (`@media (width<=640px)`, repli `100vh`) : défaut distinct, hors de ce changement.
- Ajouter du JavaScript ou une quelconque détection de largeur.

## Decisions

### 1. Le repli se fait dans le titre, pas dans la page

`.title` est un élément flex ; sa largeur minimale implicite (`min-width: auto`) vaut la largeur de son contenu le plus long. Une URL de 120 caractères impose donc une largeur minimale d'environ 1000 px : l'élément refuse de rétrécir et peint hors de la ligne, ce qui élargit le document. `min-width: 0` autorise l'élément à rétrécir jusqu'à l'espace disponible, et `overflow-wrap` autorise la coupure de la chaîne à cet endroit.

*Alternatives écartées :*

- **`overflow: hidden` ou `overflow-x: clip` sur `#outline`, `.content` ou `body`** : masque l'URL au lieu de la rendre lisible, et ne corrige pas le calcul de largeur de la ligne.
- **`max-width` ou `width` imposés à la page** : recadre sans replier ; le titre resterait tronqué et le débordement réapparaîtrait à la première largeur différente.
- **`word-break: break-all`** : coupe tous les mots, y compris les mots ordinaires, au lieu de ne couper que les chaînes qui ne tiennent pas.

### 2. `anywhere` plutôt que `break-word`, avec `break-word` en repli

`overflow-wrap: break-word` ne se déclenche que si la ligne déborde, mais **ne réduit pas la taille min-content** de l'élément : avec `min-width: auto`, l'élément flex resterait dimensionné par l'URL. `overflow-wrap: anywhere` réduit cette taille minimale et rend le rétrécissement effectif. On déclare donc les deux, dans cet ordre :

```css
min-width: 0;
overflow-wrap: break-word;
overflow-wrap: anywhere;
```

Les moteurs qui connaissent `anywhere` prennent la seconde ; les autres gardent `break-word`, qui suffit dès lors que `min-width: 0` a laissé la ligne rétrécir. L'application utilise déjà `anywhere` pour les cartes GTD et la chaîne des tâches mères de l'accueil : la règle est cohérente avec l'existant.

### 3. L'anatomie de la ligne ne bouge pas

Le repli ne fait grandir que la **hauteur** de la ligne concernée : `.line` utilise `min-height` (et non `height`), donc une ligne dont le titre tient sur deux lignes grandit sans être rognée. La puce, le pas d'indentation, `--depth`, `data-parent`, l'ordre d'affichage et la ligne épinglée (`--pin-row`, `--pin-fraction`) ne sont pas touchés. Le fantôme de glisser, qui clone la ligne, hérite du repli.

Le libellé de la barre de hiérarchie (`.ancestry-label`) garde son ellipse sur une ligne : un maillon est court par nature, et le repli n'a pas à faire grandir la barre. Le nom du domaine (`h1`) garde la sienne.

### 4. Un test qui reproduit la cause, pas le symptôme

Le cas 12.6 existant vérifie que le `h1` est visible et que la chaîne a le bon texte ; `toBeVisible()` passe même hors écran, il ne prouve donc pas le collage. Le nouveau cas, à 390 px, avec un titre-URL d'une centaine de caractères :

- `document.documentElement.scrollWidth <= window.innerWidth` (la page ne s'élargit pas) ;
- le titre se replie : sa hauteur rendue dépasse celle d'une ligne (`scrollHeight` > hauteur d'une ligne, ou `getClientRects().length > 1`) ;
- après `window.scrollTo(0, 600)`, `#topbar.getBoundingClientRect().top` vaut 0 à 1 px près (la barre est collée).

Le contrôle de largeur est le vrai garde-fou : c'est lui qui aurait attrapé la régression, quel que soit le moteur.

### 5. Deux implémentations, une seule feuille

Le correctif est une règle de `public/style.css`, servie à l'identique par `server.js` et par le binaire Rust. Aucun code serveur n'est dupliqué ni modifié. `style.css` étant précaché, `CACHE_VERSION` doit être incrémenté pour que les clients équipés voient la nouvelle règle.

## Risks / Trade-offs

- **Une URL devient une ligne de plusieurs lignes de haut** → c'est le contenu qui le veut ; la hauteur minimale des lignes et l'espacement compact restent inchangés, seule la ligne concernée grandit.
- **`anywhere` peut couper un mot long au milieu** → uniquement lorsqu'il ne tient pas dans la largeur disponible ; les cartes GTD et la chaîne de l'accueil appliquent déjà ce compromis.
- **Moteurs sans `anywhere`** (Safari < 15.4) → `break-word` + `min-width: 0` replient quand même la chaîne ; le rendu est équivalent pour le cas signalé.
- **Un futur titre sans espace dans un autre conteneur** (carte GTD, barre de hiérarchie) → ces surfaces ont déjà leur règle (`anywhere` ou ellipse) ; le test e2e cible l'outline, là où le défaut a été observé.
- **Cache PWA** → `CACHE_VERSION` incrémenté ; sans cela, un client équipé garderait l'ancienne feuille et le symptôme resterait visible.

## Migration Plan

Aucune migration de données. Déployer `public/style.css` avec un `CACHE_VERSION` incrémenté. Retour arrière : retirer `min-width` et les deux `overflow-wrap` de `.title`, puis rétablir `CACHE_VERSION` ; aucune donnée n'est concernée.

## Open Questions

Aucune question bloquante.
