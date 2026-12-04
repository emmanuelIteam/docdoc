# Proposal

## Why

Le serveur MCP de docdoc sait créer des tâches, mais seulement dans un projet qui existe déjà : un agent ne peut pas ouvrir un domaine ni un projet. Concrètement, demander à un agent « crée un domaine cuisine avec son plan d'action » oblige à deux manipulations dans l'interface avant que la moindre tâche puisse être écrite, ce qui interrompt le travail et laisse la création de la structure à l'utilisateur.

## What Changes

- Nouvel outil `create_domain` : crée un domaine vide (identifiant neuf, slug unique généré, ordre suivant) et renvoie son identifiant, son nom, son slug et son ordre.
- Nouvel outil `create_project` : crée un projet de premier niveau à la fin des projets d'un domaine existant et renvoie son identifiant, son titre, son statut, son domaine et son chemin.
- Refus des doublons : un domaine dont le nom normalisé existe déjà, ou un projet dont le titre normalisé existe déjà à la racine du domaine, est refusé (`duplicate_domain`, `duplicate_project`) pour que la résolution par nom reste non ambiguë.
- Règles partagées : mêmes bornes que les outils existants (nom de domaine et titre de projet de 500 caractères au plus), mêmes codes d'erreur, même écriture « stockage puis mémoire » — un échec d'écriture ne modifie pas l'espace en mémoire.
- La liste d'outils passe de sept à neuf ; `docs/mcp.md` et le script de vérification manuelle sont mis à jour.
- **BREAKING** : aucun. Les sept outils existants gardent leurs schémas et leurs réponses.

## Capabilities

### New Capabilities

Aucune : les deux outils complètent une capacité existante.

### Modified Capabilities

- `mcp-task-access` : le nombre d'outils exposés passe de sept à neuf, et deux exigences s'ajoutent (création d'un domaine, création d'un projet), avec leurs bornes et leurs règles de doublon.

## Impact

- `rust/src/mcp.rs` : deux outils, leurs schémas d'entrée, leurs fonctions, leur enregistrement dans le routeur, leurs tests unitaires ; réutilisation de `publish_domain`, `resolve_domain`, `model::make_domain` et des bornes existantes.
- `rust/src/space.rs` et `rust/src/model.rs` : inchangés si `make_domain` et `publish_domain` suffisent, sinon helpers minimaux.
- `openspec/specs/mcp-task-access/spec.md` : delta de synchronisation.
- `docs/mcp.md` : tableau des outils et exemples.
- `scripts/mcp-smoke.mjs` : vérification de la présence des neuf outils.
- Pas de changement de schéma de stockage, d'API HTTP, de dépendance ni de configuration : la nouvelle structure est écrite dans le même objet de domaine que l'interface.
