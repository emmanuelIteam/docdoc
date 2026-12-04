# Tasks

## 1. Créer un domaine

- [ ] 1.1 Ajouter `CreateDomainArgs` (nom obligatoire, 500 caractères au plus) et la fonction `create_domain` : validation, refus `invalid_name` et `duplicate_domain` (nom normalisé), construction par `model::make_domain`, publication par `publish_domain` ; vérifier par des tests unitaires (création, slug, ordre, doublon à la casse et aux accents près, nom vide) lancés avec `cargo test mcp::tests::create_domain`
- [ ] 1.2 Enregistrer l'outil `create_domain` dans `#[tool_router]` avec sa description et son schéma `schemars` ; vérifier que `tools/list` renvoie `create_domain` avec ses champs par le test de routeur MCP
- [ ] 1.3 Couvrir l'échec d'écriture avec la panne injectée de test : le résultat porte `storage_error` et `list_domains` ne montre pas le domaine ; vérifier `cargo test mcp::tests::create_domain_storage_error`

## 2. Créer un projet

- [ ] 2.1 Ajouter `CreateProjectArgs` et `create_project` : résolution du domaine, refus `domain_not_found`, `invalid_title` et `duplicate_project` (titre normalisé à la racine), ajout du nœud `todo` à la fin des projets du clone de domaine, publication ; vérifier `cargo test mcp::tests::create_project`
- [ ] 2.2 Enregistrer l'outil `create_project` dans le routeur avec sa description et son schéma ; vérifier par `tools/list` puis par un test qui crée un projet et appelle `create_task` sur son titre, avec le chemin du projet dans la réponse
- [ ] 2.3 Couvrir l'échec d'écriture : l'outline en mémoire est identique à celui d'avant l'appel et le code est `storage_error` ; vérifier `cargo test mcp::tests::create_project_storage_error`

## 3. Liste d'outils, documentation et vérification manuelle

- [ ] 3.1 Mettre à jour le test qui énumère les outils exposés pour exiger les neuf noms, `create_domain` et `create_project` compris ; vérifier `cargo test` du module concerné
- [ ] 3.2 Documenter les deux outils dans `docs/mcp.md` (tableau des neuf outils, arguments, réponse, codes d'erreur, exemple de cycle domaine → projet → tâches) et vérifier que chaque exemple correspond au schéma déclaré
- [ ] 3.3 Ajouter `create_domain` et `create_project` à la liste vérifiée par `scripts/mcp-smoke.mjs`, sans écriture supplémentaire, et vérifier le script sur un serveur local avec un jeton

## 4. Vérification d'ensemble

- [ ] 4.1 `cargo fmt --check` puis `cargo test --locked --all-targets` verts (conteneur Linux si l'exécution est bloquée sur l'hôte)
- [ ] 4.2 `openspec validate add-mcp-create-tools --strict` vert

## Workflow follow-up

- Archiver le change une fois les tâches cochées et la revue faite.
- Reconstruire et redéployer le binaire Rust pour que les deux outils apparaissent dans `tools/list`.
