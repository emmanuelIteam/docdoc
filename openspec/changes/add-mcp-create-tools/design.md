# Design

## Context

Voir `proposal.md` — Why. Le serveur MCP vit dans `rust/src/mcp.rs` : un routeur `#[tool_router]` enregistre des fonctions pures (`fn(&Space, &Args)`) pour les lectures et des fonctions asynchrones (`async fn(&AppState, &mut Space, &Args)`) pour les écritures. Toutes les écritures suivent la même séquence : cloner le domaine, muter le clone, appeler `publish_domain` — qui sérialise, écrit dans S3, puis seulement ensuite remplace le domaine en mémoire et reconstruit la liste d'affichage. Les noms sont résolus par `resolve_domain` (slug exact puis nom normalisé) et `resolve_project` (identifiant puis titre normalisé), et une référence ambiguë est refusée avec ses candidats.

L'interface HTTP crée un domaine avec `model::make_domain` (identifiant neuf, slug unique via `slugify`, ordre suivant) et y ajoute d'emblée une ligne « Nouveau projet » ; la page du domaine ajoute cette ligne à la volée si le domaine est vide (`ensure_default_project`). Ces helpers sont réutilisables tels quels.

## Goals / Non-Goals

**Goals:**

- Deux outils qui complètent la chaîne domaine → projet → tâche sans quitter l'agent.
- Mêmes bornes, mêmes codes d'erreur et même garantie de persistance que les outils existants.
- Aucun changement de format de stockage, d'API HTTP ni de schéma d'outil existant.

**Non-Goals:**

- Pas de renommage, déplacement, archivage ou suppression d'un domaine ou d'un projet : la surface reste sans outil destructif.
- Pas de création de domaine avec un premier projet en un appel, ni de projet sous une tâche (les sous-tâches passent par `create_task`).
- Pas de gestion de thèmes, d'étiquettes ni d'ordre manuel.

## Decisions

### D1 — Noms d'outils `create_domain` et `create_project`

Les outils existants portent des noms anglais (`create_task`, `list_domains`), et le nom d'outil est un contrat public recopié dans l'historique des sessions et les règles de permission. Le nom français « create_domaine » demandé est donc normalisé en `create_domain`, avec le même radical que `list_domains`.

Alternative écartée : garder `create_domaine` — incohérent avec `list_domains`/`create_task` et avec la convention de nommage des outils.

### D2 — `create_domain` crée un domaine vide

L'outil n'ajoute pas la ligne « Nouveau projet » que pose l'interface. Un agent qui crée un domaine pour y placer un projet nommé se retrouverait sinon avec une ligne parasite à côté. Le comportement de la page domaine reste inchangé : ouvrir un domaine resté vide dans l'interface y ajoute toujours le projet par défaut.

Alternative écartée : reproduire le placeholder de l'interface — oblige à un renommage ultérieur que l'agent ne peut pas faire (pas d'outil de renommage) et fausse `project_count`.

Alternative écartée : accepter un titre de premier projet dans `create_domain` — duplique `create_project`, complique le schéma d'entrée et la gestion d'erreur pour un gain d'un appel.

### D3 — Refus des doublons de nom normalisé

`resolve_domain` et `resolve_project` refusent une référence ambiguë ; laisser créer deux domaines « Cuisine » ou deux projets « Plan » rendrait l'appel suivant par nom impossible, avec un `ambiguous_*` que l'agent ne peut pas résoudre (pas d'outil de renommage). Les créations refusent donc un nom ou un titre normalisé déjà présent (`duplicate_domain`, `duplicate_project`), à la casse et aux accents près, comme le fait déjà la recherche.

Alternative écartée : autoriser les doublons comme l'interface — cohérent avec l'utilisateur, mais piège l'agent et produit un identifiant utile seulement en identifiant brut.

### D4 — Réutiliser `publish_domain`, y compris pour un domaine neuf

`publish_domain` écrit d'abord dans S3 puis publie en mémoire : c'est exactement la garantie demandée par la spec (« un échec d'écriture ne modifie pas l'espace »). Il accepte un `Domain` absent de `space.domains` : l'insertion en mémoire se fait après l'écriture réussie, sans code de stockage supplémentaire. `create_project` clone le domaine, ajoute le nœud (comme `create_task`), puis publie.

Alternative écartée : écrire un `persist_domain` spécifique pour le domaine neuf — duplique la sérialisation et la reconstruction de liste, avec un risque de divergence.

### D5 — Projet ajouté en fin de liste, bornes à 500 caractères

`create_project` ajoute le projet à la fin des projets, comme `create_node` sans parent, plutôt qu'en tête comme le fait le bouton de la page domaine : un agent construit une liste dans l'ordre de ses appels, et l'insertion en fin est la moins surprenante. Le nom de domaine et le titre de projet réutilisent la borne de 500 caractères des titres de tâche ; une borne plus stricte pour les noms de domaine n'apporterait rien.

Alternative écartée : insertion en tête — inverse l'ordre de deux projets créés successivement.

### D6 — Formes de réponse alignées sur les outils existants

`create_domain` renvoie `{ "domain": { id, name, slug, order, project_count } }` via le résumé de domaine existant ; `create_project` renvoie `{ "project": { id, title, status, domain, depth, path } }` construit comme la réponse de `create_task`. Un client réutilise ainsi les mêmes champs pour enchaîner création du projet puis des tâches.

## Risks / Trade-offs

- [Surface d'écriture élargie] → aucune opération destructive n'est ajoutée, les bornes et les refus de doublon limitent les écritures accidentelles ; les appels restent soumis au jeton et au débit existants.
- [Refus des doublons plus strict que l'interface] → l'utilisateur peut toujours créer un doublon depuis l'administration ; l'agent reçoit un code explicite et peut proposer un titre voisin.
- [Domaine créé sans projet donc invisible sur le tableau GTD] → comportement attendu : le tableau ne liste que `in_progress` et `waiting` ; la page domaine ajoute sa ligne par défaut comme avant.
- [Slug d'un domaine archivé] → `slugify` ne compare que les domaines actifs, comme l'interface ; recréer un nom archivé produit le même slug qu'avant l'archivage, ce qui reste cohérent.
- [Deux outils de plus dans le contexte du modèle] → deux schémas d'entrée courts ; le prompt système n'est pas modifié.

## Migration Plan

Aucune migration de données : les objets de domaine gardent leur format et les nouveaux domaines sont des objets ordinaires. Le déploiement consiste à reconstruire le binaire Rust ; la liste d'outils annoncée passe de sept à neuf au redémarrage suivant, sans configuration ni variable d'environnement nouvelle. Retour arrière : redéployer la version précédente ; les domaines et projets créés par les nouveaux outils restent des données valides pour l'interface.
