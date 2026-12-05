# Spec Delta

## ADDED Requirements

### Requirement: Document the click rhythm that separates collapse from selection

Le système SHALL préciser dans la page « Aide » le rythme qui sépare les deux gestes de la puce : un double-clic rapide — moins d'une seconde entre les deux clics — replie ou déplie la ligne, tandis qu'un second clic survenant une seconde ou plus après le précédent ne plie pas et poursuit le cycle de sélection (tête seule, puis de nouveau la ligne et ses sous-lignes).

#### Scenario: Le guide explique le double-clic rapide
- **WHEN** la page « Aide » est rendue
- **THEN** elle indique qu'un double-clic rapide sur le bouton de sélection, en moins d'une seconde, replie ou déplie la ligne et ses sous-lignes

#### Scenario: Le guide explique le second clic lent
- **WHEN** la page « Aide » est rendue
- **THEN** elle indique qu'un second clic une seconde ou plus après le précédent ne plie pas, mais poursuit le cycle de sélection — la tête seule, puis de nouveau le groupe
