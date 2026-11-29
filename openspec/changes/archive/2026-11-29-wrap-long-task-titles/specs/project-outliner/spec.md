## ADDED Requirements

### Requirement: Replier les longues chaînes des titres

Le système SHALL replier dans la largeur de la ligne le texte d'un titre contenant une suite sans espace (une URL, par exemple) au lieu de le laisser déborder. Après repli, `scrollWidth` SHALL rester inférieur ou égal à `clientWidth` sur `document.documentElement` : la page SHALL NE PAS offrir de défilement horizontal. Seule la hauteur de la ligne SHALL augmenter ; sa puce, son indentation, sa profondeur, son parent et sa place dans l'ordre restent inchangés.

#### Scenario: Une URL se replie dans la ligne

- **WHEN** un titre de l'outline contient une suite d'au moins 100 caractères sans espace
- **THEN** le texte se replie dans la largeur de la ligne, chaque caractère reste visible et la ligne grandit en hauteur au lieu de déborder

#### Scenario: La page ne s'élargit pas

- **WHEN** la fenêtre fait 390 px de large et qu'une ligne contient une URL
- **THEN** `document.documentElement.scrollWidth` est inférieur ou égal à `document.documentElement.clientWidth` à 1 px près, et la page n'offre aucun défilement horizontal

#### Scenario: L'édition et l'affichage s'accordent

- **WHEN** le même titre long est édité puis affiché
- **THEN** le champ d'édition et le titre affiché se replient tous deux dans la largeur de la ligne

#### Scenario: L'anatomie et l'ordre sont inchangés

- **WHEN** un titre long se replie
- **THEN** la puce, l'indentation, la profondeur, le parent et la place de la ligne dans l'ordre restent identiques, et seule la hauteur de cette ligne augmente

### Requirement: Garder la barre épinglée collée malgré un titre long

Sur la page d'un domaine dont une ligne contient une longue suite sans espace, la barre d'en-tête SHALL rester collée en haut de la fenêtre pendant tout le défilement et le nom du domaine SHALL rester affiché. Le libellé de chaque ligne épinglée SHALL rester contenu dans la barre ; une ellipse est admise sur un libellé trop long.

#### Scenario: Le collage est préservé avec une URL dans l'outline

- **WHEN** l'utilisateur fait défiler une page dont une ligne contient une URL
- **THEN** la barre d'en-tête reste à `top: 0`, le nom du domaine reste affiché et la chaîne des tâches mères reste lisible

#### Scenario: Un libellé épinglé reste contenu dans la barre

- **WHEN** un libellé épinglé ne tient pas dans la largeur de la barre
- **THEN** il est tronqué avec une ellipse à l'intérieur de la barre, sans déborder ni élargir la page
