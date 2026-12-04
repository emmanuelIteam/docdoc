# AGENTS.md

Instructions destinées aux agents de codage (DSH, Copilot, Claude Code, Codex…)
qui modifient ce dépôt. Le [README](README.md), [rust/README.md](rust/README.md)
et `docs/` restent les références d'installation et d'exploitation ; ce fichier
décrit **comment travailler** : isolement des changes OpenSpec, commandes,
conventions et vérifications.

## 1. Le projet en bref

docdoc est un outliner de gestion de projets personnels, servi en production par
le portage Rust.

- **Production** : serveur Rust dans [`rust/`](rust/README.md) — axum, rendu HTML
  côté serveur, fragments htmx, WebAuthn natif, client S3 SigV4.
- **Référence de développement** : implémentation Node.js à la racine
  (`server.js`, `storage.js`, `accounts.js`, …) ; c'est elle que pilotent
  `npm test` et `npm run test:e2e`.
- **Partagé** : `public/` (mêmes assets servis par les deux serveurs), `data/`
  (import historique), mêmes objets S3 et même format de compte.

Les deux serveurs doivent rester interchangeables : même balisage (ids, classes,
attributs `hx-*`), mêmes clés S3, même `publicKey` base64url du COSE. Une
évolution visible se fait dans les deux implémentations, ou fait l'objet d'un
change OpenSpec qui assume et documente l'écart.

## 2. Règle principale : un worktree git par change OpenSpec

**Dès que tu commences à modifier des fichiers pour implémenter un change
OpenSpec, crée d'abord son worktree git et travaille dedans.** La rédaction des
artefacts de planification (`proposal.md`, `design.md`, `tasks.md`, specs du
delta) se fait sur `main`, avant le worktree. Une fois le worktree créé, plus
aucune modification du change ne se fait dans la copie principale : code, tests,
documentation, cases cochées de `tasks.md` et ajustements éventuels des artefacts
vivent sur la branche du worktree.

### Création

Depuis la copie principale, sur `main` propre :

```bash
git worktree add -b openspec/<change> .worktrees/<change> main
cd .worktrees/<change>
npm ci            # node_modules n'est pas copié dans un worktree
```

- `<change>` est le nom du dossier dans `openspec/changes/` (kebab-case).
- Le worktree vit dans `.worktrees/<change>`, ignoré par git : il ne doit jamais
  apparaître dans un commit.
- Sous un agent sandboxé (DSH en `workspace-write`), le worktree doit rester
  **dans le dépôt** : une création hors du workspace (`../docdoc-<change>`) est
  refusée par le bac à sable.

### Pendant l'implémentation

- Toutes les modifications du change se font dans `.worktrees/<change>` : passer
  ce répertoire en `workdir` de chaque commande, ou utiliser des chemins absolus
  dans le dépôt.
- `main` reste sur la branche `main`, propre, sans fichier du change.
- La progression (cases de `tasks.md` cochées, commits) vit sur la branche du
  worktree ; elle arrive dans `main` avec la fusion. C'est normal que la copie
  principale paraisse en retard.
- Un seul worktree et une seule branche par change ; ne jamais mélanger deux
  changes dans le même worktree.

### Si le travail a déjà commencé dans la copie principale

Ne jamais jeter le travail en cours : le basculer sur la branche du change avant
de créer le worktree.

```bash
git switch -c openspec/<change>          # dans la copie principale
git add -A                               # uniquement les fichiers du change
git commit -m "wip(<change>): travail en cours"
git switch main
git worktree add .worktrees/<change> openspec/<change>
```

Si des modifications étrangères au change traînent dans l'arbre, les committer à
part ou les remiser (`git stash push -u`) avant de changer de branche.

### Reprise d'un change

```bash
git worktree list
```

Si `.worktrees/<change>` existe, y travailler directement (et ne pas en créer un
second, `git worktree add` échouerait de toute façon). Sinon, appliquer la
procédure de récupération ci-dessus.

### Fin de change

Dans le worktree, vérifier puis committer :

```bash
cd .worktrees/<change>
cargo fmt --check
cargo test --locked --all-targets        # adapter à la zone touchée (voir §6)
npx @fission-ai/openspec validate <change> --strict
git add -A
git commit -m "feat(<change>): résumé"
```

Puis, depuis la copie principale, fusionner et nettoyer :

```bash
cd ../..
git switch main
git merge --no-ff openspec/<change>
git worktree remove .worktrees/<change>
git branch -d openspec/<change>
```

L'archivage OpenSpec (`/opsx:archive`) se fait ensuite sur `main`, après revue,
avec le reste du dépôt à jour.

### Interdits

- Modifier un fichier du change dans la copie principale pendant que le worktree
  existe.
- `rm -rf .worktrees/...` : utiliser `git worktree remove` (puis
  `git worktree prune` si une entrée est restée).
- Committer `.worktrees/`, `rust/target/`, `rust/target-linux/`, `test-results/`
  ou un fichier temporaire.

## 3. Workflow OpenSpec

- `openspec/specs/<capacité>/spec.md` : comportement de référence, stable.
- `openspec/changes/<change>/` : un change actif, avec `proposal.md`,
  `design.md`, `tasks.md` et les deltas `specs/<capacité>/spec.md` (sections
  `ADDED` / `MODIFIED` / `REMOVED` / `RENAMED`).
- `openspec/changes/archive/AAAA-MM-JJ-<change>/` : changes archivés, en lecture
  seule. Ne jamais modifier une spec archivée.
- Ne pas éditer `openspec/specs/` à la main pendant un change : la synchro se
  fait à l'archivage, ou explicitement avec `/opsx:sync`.
- Avant d'implémenter, lire `proposal.md`, `design.md`, les specs du delta et
  `tasks.md`. Cocher chaque case `- [ ]` → `- [x]` dès que la tâche est
  terminée, dans le worktree.
- Valider avec `npx @fission-ai/openspec validate <change> --strict`.
- CLI utile : `npx @fission-ai/openspec list --json`,
  `... status --change <change> --json`,
  `... instructions apply --change <change> --json`.
  Sous PowerShell, le shim `node_modules/.bin/openspec.ps1` est bloqué par
  l'ExecutionPolicy : toujours passer par `npx @fission-ai/openspec`.
- Les procédures de workflow du dépôt sont dans `.github/prompts/opsx-*.prompt.md`
  et `.github/skills/openspec-*`.
- Archiver seulement quand toutes les tâches sont cochées et la validation verte.
- Un change à la fois : ne pas mêler deux changes dans une même branche.

## 4. Commandes

Le README donne les commandes en Bash. Sous PowerShell, remplacer `cp` par
`Copy-Item`, `rm` par `Remove-Item`, et `VAR=valeur commande` par
`$env:VAR='valeur'; commande`.

| Besoin | Commande |
| --- | --- |
| Installer les dépendances | `npm ci` (ou `npm install` pour les mettre à jour) |
| Dépendances locales (S3, mail) | `docker compose up -d minio mailpit` |
| Lancer le serveur Node | `npm start` (port 3000) |
| Lancer le serveur Rust | `cd rust && cargo run` (port 3000) |
| Tests d'accès Node | `npm test` (port 3456, sans navigateur) |
| Tests navigateur | `npm run test:e2e` (Chrome installé, port 3499, `E2E_PORT` pour changer) |
| Tests Rust | `cd rust && cargo test` |
| Format Rust | `cd rust && cargo fmt --check` |
| Lint Rust | `cd rust && cargo clippy --all-targets` (facultatif) |
| Validation OpenSpec | `npx @fission-ai/openspec validate <change> --strict` |
| Minification des assets | `node scripts/build-assets.js` (image de release) |

CI : `.github/workflows/rust.yml` exécute `cargo fmt --check` puis
`cargo test --locked --all-targets`. Après une modification de `Cargo.toml`,
régénérer `Cargo.lock` (`cargo test`) avant de repasser en `--locked`.

## 5. Conventions techniques

### Rust

- `cargo fmt` obligatoire ; pas de nouveau avertissement clippy bloquant.
- Tests unitaires dans le module (`#[cfg(test)]`) ; tests de routeur avec
  `tower::oneshot` (voir `rust/src/app.rs`).
- Pas de `unwrap()` sur une entrée réseau ou utilisateur : propager les `Result`
  et réutiliser les codes HTTP existants.
- Toute dépendance ajoutée met à jour `Cargo.lock` et reste justifiée.

### HTML et front-end

- Le serveur Rust doit rendre le même balisage que le serveur Node :
  `public/app.js` s'appuie sur les ids, classes et attributs `hx-*` produits par
  les deux.
- `public/` est servi tel quel en développement ; seule l'image de release le
  minifie. Aucun build à lancer après une modification d'asset.
- Si un fichier précaché change (`style.css`, `app.js`, `pwa.js`, `auth.js`,
  `simplewebauthn.js`, `htmx.min.js`, `manifest.webmanifest`, `offline.html`, une
  icône), incrémenter `CACHE_VERSION` dans `public/sw.js`.

### Données

- Clés S3 stables : `users/{userId}/domains/*.json`, `archive/`, `themes.json`,
  `home-order.json`, `account.json`. Le format doit rester lisible par Node et
  par Rust.
- Écrire dans S3 **avant** de publier le changement en mémoire (`space.rs`), pour
  que l'état en mémoire ne diverge jamais du stockage.
- Sessions et codes OTP vivent en mémoire : un seul processus
  (`main.tf` fixe `max_scale = 1`). Ne pas introduire d'état partagé implicite.

### Documentation

- En français, dans `README.md`, `docs/` ou `rust/README.md` ; pas de site séparé.
- Quand une commande ou un réglage change, mettre à jour le document qui le
  porte.

### Sécurité

- Ne jamais committer `.env` ni `secrets.yaml` (déchiffré) ; seul
  `secrets.sops.yaml` est versionné, chiffré.
- Pas de secret, de jeton ni de titre de tâche dans les journaux.

## 6. Définition de « terminé »

- Les tâches du change sont cochées dans `tasks.md`.
- `cd rust && cargo fmt --check` et `cargo test --locked --all-targets` verts si
  `rust/` est touché.
- `npm test` vert si le serveur Node, le modèle partagé ou `public/` change ;
  `npm run test:e2e` vert si l'interface ou le front change.
- `npx @fission-ai/openspec validate <change> --strict` vert.
- Documentation et procédures à jour.
- Aucun fichier temporaire ni artefact de build dans le diff : `*.exe`,
  `*.pdb`, `.tmp-*`, `dev-codes.txt`, captures d'écran, `rust/target-linux/`.
- `git status` dans la copie principale ne montre que ce qui est attendu, et
  aucun fichier du change.

## 7. Git

- Committer dans la branche du worktree, un commit par tâche ou par ensemble
  cohérent ; message clair, en français (l'historique mélange français et
  anglais, rester lisible).
- Ne pas pousser sans demande explicite ; ne pas réécrire l'historique d'une
  branche déjà poussée.
- Ne pas committer `node_modules/`, `rust/target/`, `rust/target-linux/`,
  `.worktrees/`, `test-results/`, `playwright-report/`.
- `git worktree list` pour retrouver les worktrees ; `git worktree remove` pour
  les supprimer proprement.

## 8. Pièges connus

- **Ports MinIO** : `19000`/`19001`, et toujours `127.0.0.1` — un agent
  d'interception répond sur `9000`, et `localhost` peut résoudre en `::1`.
- **WebAuthn** : rester sur la même origine (`localhost` ou `127.0.0.1`, jamais
  en alternance) ; en production, `RP_ID`, `RP_ORIGIN` et `SESSION_SECRET` sont
  obligatoires.
- **`EADDRINUSE` sur 3000** : `npm start`, `cargo run` et le service `web` de
  Compose se disputent le port.
- **Ancienne version servie** : service worker et cache précaché ; incrémenter
  `CACHE_VERSION` ou mettre à jour le service worker dans les DevTools.
- **Worktree** : `node_modules` absent (`npm ci`) et première compilation Rust
  longue (`rust/target` repart de zéro) ; `git worktree add` échoue si le
  répertoire existe déjà.
- **Bac à sable DSH** : les écritures sont limitées au dépôt ; c'est pourquoi les
  worktrees vivent dans `.worktrees/`.
