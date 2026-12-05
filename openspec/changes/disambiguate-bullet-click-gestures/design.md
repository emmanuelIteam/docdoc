# Design

## Context

Voir `proposal.md` (Why). L'état actuel utile :

- `public/app.js` reconnaît le geste de pliage à partir de **deux `click`** sur la
  puce (pas de `dblclick` natif) : même ligne, même endroit à 8 px près, moins de
  500 ms d'intervalle (`DOUBLE_CLICK_MS`), puis `POST /api/nodes/:id/toggle`. Le
  second clic est consommé : il ne fait pas avancer le cycle de sélection.
- Le même gestionnaire de `click` porte le cycle de sélection groupe ⇄ tête seule
  (~lignes 613-710). Rien n'est persisté : l'état est porté par les classes
  `.selected` / `.selected-head`.
- La page Aide des deux serveurs (`server.js`, `rust/src/html.rs`) documente
  aujourd'hui « double-cliquez sur le bouton de sélection » sans parler du rythme.
- Le seuil de 500 ms vient du change archivé
  `2026-11-03-show-collapsed-subtasks-indicator` ; son design assume qu'un
  « double-clic très lent » reste deux clics de sélection.

## Goals / Non-Goals

**Goals:**

- Rendre prévisible la réduction de la sélection : un second clic volontaire
  (une seconde ou plus après le précédent) réduit ou ré-élargit la sélection et
  ne plie jamais.
- Garder le double-clic rapide comme geste de pliage, sans ajouter de contrôle,
  sans changer la mise en page et sans toucher au serveur.
- Rendre la règle explicite dans la spec et dans la page Aide, et la couvrir par
  des tests e2e qui pilotent le temps réel.

**Non-Goals:**

- Supprimer l'ambiguïté structurelle entre les deux gestes : ils restent deux
  clics sur la même cible, distingués par le rythme (décision du propriétaire).
- Séparer les gestes en déplaçant le pliage vers un chevron ou une action du menu,
  ni déplacer la réduction vers le menu.
- Changer la route `toggle`, le drapeau `collapsed`, le modèle ou les données.
- Ajouter un retour visuel pendant la fenêtre d'attente.

## Decisions

**1. Garder les deux gestes sur la puce et élargir la fenêtre du geste rapide à
moins d'une seconde.**

C'est la décision du propriétaire : double clic rapide (< 1 s) = pliage, second
clic lent (≥ 1 s) = clic de sélection. Le changement tient dans la constante et
la comparaison, sans nouveau contrôle ni décalage du titre.

- *Alternatives écartées :*
  - **Chevron ▸/▾ dédié** : geste direct et sans ambiguïté, mais réintroduit un
    contrôle retiré en 2026-09-01 pour alléger la ligne et demande de lui
    réserver une place horizontale.
  - **Action « Replier/Déplier » du menu** : zéro mise en page, mais le pliage
    passe à deux étapes (sélectionner puis menu) et devient moins direct.
  - **Déplacer la réduction vers le menu** : conserve le double-clic de pliage,
    mais fait perdre le cycle de clic sur la puce, documenté et utilisé pour la
    portée des statuts.
  - **Seuil plus court (250 ms)** : aggrave exactement le problème signalé.

**2. La frontière est stricte : `< 1 000 ms` plie, `≥ 1 000 ms` sélectionne.**

`DOUBLE_CLICK_MS` devient `COLLAPSE_GESTURE_MS = 1000` et la comparaison passe de
`<=` à `<`. Une seconde pile est donc un clic de sélection, conformément à la
formulation retenue (« moins d'une seconde » pour plier, « une seconde ou plus »
pour sélectionner). L'écart spatial de 8 px et la remise à zéro du clic précédent
(clic ailleurs, clic supprimé après un glisser, pliage déjà déclenché) sont
inchangés.

**3. Conserver la détection par deux `click`, pas par `dblclick` natif.**

Le premier clic change le glyphe de la puce (point → poignée) et masque l'anneau
d'une ligne repliée ; certains moteurs n'émettent alors pas de `dblclick`, et un
double-tap tactile ne l'émet pas de façon fiable. Deux `click` sur la même puce
restent le seul signal fiable des deux gestes, y compris pour la branche lente qui
n'est justement pas un `dblclick`.

**4. Ne rien changer au cycle de sélection ni à la portée des statuts.**

Le clic lent emprunte le chemin de sélection existant : `isHead` et
`hadSubtreeSelected` suffisent, la portée du statut reste dérivée des classes au
moment de la requête. Aucun état supplémentaire n'est mémorisé.

**5. Un seul texte d'aide, dupliqué à l'identique dans les deux serveurs.**

La section « Replier ou déplier une ligne » et la puce de la section
« Sélectionner une ligne et ouvrir son menu » expliquent le rythme. Le texte est
identique dans `server.js` et `rust/src/html.rs`, comme les autres sections de la
page Aide.

## Risks / Trade-offs

- **Ambiguïté résiduelle entre ~300 ms et 1 s** : un second clic à 600 ms destiné
  à réduire la sélection plie encore. → C'est le compromis accepté ; la fenêtre
  est une constante unique, facile à ajuster, et la page Aide enseigne le rythme
  (double-clic franc pour plier, pause d'une seconde pour réduire).
- **Un double-clic volontairement lent (> 1 s) ne plie plus** : il réduit la
  sélection. → C'est la règle demandée ; le pliage reste un geste rapide, comme un
  double-clic système.
- **Double-tap tactile** : deux taps à moins d'une seconde plient, ce qui allonge
  la fenêtre par rapport à aujourd'hui (500 ms) ; un tap lent sélectionne. → Même
  règle et même documentation ; l'anneau des lignes repliées rend l'état lisible.
- **Tests e2e plus lents** : deux attentes d'environ 1,2 s par cas lent. → Coût
  borné à la section 11 ; les cas rapides restent à 120 ms et 600 ms.
- **Instruction devenue fausse dans le change en cours
  `place-new-task-by-selection`** : sa tâche 3.4 prescrit une pause « > 500 ms »
  pour obtenir la tête seule. → Ne pas modifier ce change ici ; à l'implémentation,
  utiliser une pause d'au moins une seconde, et le signaler dans le compte rendu.

## Migration Plan

Changement client uniquement, sans donnée ni route : la nouvelle version de
`public/app.js` est servie dès le déploiement ; `CACHE_VERSION` passe de `v30` à
`v31` pour que les PWA installées récupèrent le nouveau seuil (sinon l'ancien
`app.js` précaché garde le comportement à 500 ms). Retour arrière : ramener la
constante à 500 ms et la comparaison à `<=`, sans autre effet.

## Open Questions

Aucune.
