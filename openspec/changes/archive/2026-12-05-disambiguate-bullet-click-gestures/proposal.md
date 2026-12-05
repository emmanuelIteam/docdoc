## Why

La puce d'une ligne porte deux gestes qui sont, physiquement, le même : deux clics
rapprochés. Aujourd'hui le pliage est reconnu sous 500 ms ; un second clic destiné
à réduire la sélection tombe donc souvent dans cette fenêtre et la ligne se replie
au lieu de passer en sélection « tête seule ». Le geste voulu échoue par
intermittence, sans que l'utilisateur puisse le prévoir.

L'utilisateur a choisi de garder les deux gestes sur la puce et de les distinguer
par le rythme : un **double clic rapide** (moins d'une seconde entre les deux
clics) plie ou déplie, un **second clic lent** (une seconde ou plus après le
précédent) reste un clic de sélection et réduit la sélection à la tête (ou la
ré-élargit au groupe).

## What Changes

- **La fenêtre du geste de pliage passe de 500 ms à moins d'une seconde** : deux
  clics sur la même puce, à moins de 1 000 ms d'intervalle et à moins de 8 px l'un
  de l'autre, plient ou déplient la ligne ; le second clic est consommé par le
  pliage et ne fait pas avancer la sélection (comportement inchangé, seuil élargi).
- **Un second clic à une seconde ou plus est un clic de sélection** : il applique
  le cycle groupe ⇄ tête seule et ne plie jamais la ligne. Le cycle documenté
  reste : premier clic → la ligne et ses sous-lignes ; clic suivant → la tête
  seule ; clic suivant → de nouveau le groupe.
- **La page Aide explique le rythme** dans les deux serveurs : double-clic rapide
  pour plier/déplier, second clic après une pause d'au moins une seconde pour ne
  garder que la tête.
- **Aucun nouveau contrôle, aucun changement de mise en page** : la puce reste le
  seul bouton de la ligne ; aucune action de menu, aucun chevron n'est ajouté.
- **Aucun changement de route, de modèle ou de donnée** : `POST
  /api/nodes/:id/toggle` et le drapeau `collapsed` sont inchangés ; seul le seuil
  de reconnaissance du geste côté client change.

## Capabilities

### New Capabilities

- (aucune)

### Modified Capabilities

- `project-outliner` : l'exigence « Toggle collapse on double-click » précise que
  le double-clic reconnu est un double-clic **rapide** (moins d'une seconde), et
  une exigence ajoutée fixe qu'un second clic à une seconde ou plus est un clic
  de sélection qui réduit la sélection à la tête sans replier la ligne.
- `user-guide` : une exigence ajoutée documente le rythme dans la page Aide —
  double-clic rapide pour plier/déplier, second clic lent pour réduire la
  sélection à la tête puis la ré-élargir.

## Impact

- **`public/app.js`** : la constante du geste (`DOUBLE_CLICK_MS = 500`) devient
  une fenêtre d'une seconde (comparaison stricte `< 1000`) et le commentaire
  explique le rythme retenu ; le reste du gestionnaire de clic (cycle de
  sélection, remise à zéro du clic précédent) est inchangé.
- **`server.js`** et **`rust/src/html.rs`** : le paragraphe « Replier ou déplier
  une ligne » de la page Aide gagne la règle du rythme, avec le même texte dans
  les deux rendus.
- **`public/sw.js`** : `CACHE_VERSION` incrémenté (v30 → v31) puisque
  `public/app.js` est précaché.
- **Tests** : `test/e2e/reindent.spec.js` (section 11) — le cas « deux clics
  espacés ne replient pas » passe à plus d'une seconde et vérifie en plus que la
  sélection se réduit à la tête ; un nouveau cas vérifie qu'une paire à ~600 ms
  plie désormais (elle ne pliait pas avec l'ancien seuil) ; `test/e2e/administration.spec.js`
  (6.0) vérifie la phrase du rythme dans la page Aide.
- **Intégration avec `place-new-task-by-selection`, fusionné entre-temps sur
  `main`** : son utilitaire e2e `selectHeadOnly` attendait 700 ms pour obtenir la
  tête seule. Cette pause passe à 1 200 ms dans ce change, sinon la nouvelle
  fenêtre ferait replier la ligne au lieu de réduire la sélection.
- **Aucune nouvelle dépendance, aucune migration** : les domaines enregistrés et
  les deux serveurs restent interchangeables.
