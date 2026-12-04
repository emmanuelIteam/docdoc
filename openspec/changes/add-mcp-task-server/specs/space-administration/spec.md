# Spec Delta

## MODIFIED Requirements

### Requirement: Organize the page in three sections and a backup section

Le système SHALL rendre la page d'administration en trois sections de gestion empilées — thèmes, domaines et archives — suivies d'une section Sauvegarde, puis d'une section « Accès agent (MCP) », avec la section des archives repliée par défaut, et SHALL afficher un état vide explicite dans chacune des trois sections de gestion qui n'a aucune entrée. La section Sauvegarde SHALL rester déployée et SHALL contenir le lien d'export et le formulaire de restauration décrits par la capacité `data-backup`.

#### Scenario: Three sections are displayed

- **WHEN** la page d'administration est rendue
- **THEN** les sections thèmes, domaines et archives apparaissent dans cet ordre

#### Scenario: Archives start collapsed

- **WHEN** la page d'administration est chargée
- **THEN** la section des archives est repliée et son dépliage liste les domaines archivés

#### Scenario: The backup section follows the archives

- **WHEN** la page d'administration est rendue
- **THEN** la section Sauvegarde suit immédiatement la section Archives

#### Scenario: The MCP access section follows the backup

- **WHEN** la page d'administration est rendue
- **THEN** la section « Accès agent (MCP) » suit immédiatement la section Sauvegarde

#### Scenario: The page works with an empty space

- **WHEN** l'espace ne contient ni thème, ni domaine, ni archive
- **THEN** chacune des trois sections de gestion affiche son état vide, la section Sauvegarde reste utilisable, la section « Accès agent (MCP) » reste utilisable et aucune redirection vers un domaine n'a lieu

## ADDED Requirements

### Requirement: Offer an MCP access section

Le système SHALL afficher dans la section « Accès agent (MCP) » le formulaire de création d'un jeton, la liste des jetons actifs avec leur libellé, leur date de création et leur dernière utilisation, un contrôle de révocation par jeton, l'URL de l'endpoint MCP et un extrait de configuration prêt à coller dans un client.

#### Scenario: The section explains how to connect

- **WHEN** la section est rendue
- **THEN** elle affiche l'URL `https://<origine>/mcp`, l'en-tête `Authorization: Bearer <jeton>` et un extrait de configuration de client MCP

#### Scenario: The token list is complete

- **WHEN** le compte possède des jetons actifs
- **THEN** chacun est listé avec son libellé, sa date de création et sa dernière utilisation, et propose un bouton de révocation

#### Scenario: No token is displayed in clear

- **WHEN** la section est rendue après le premier affichage du secret
- **THEN** aucun secret ni empreinte n'apparaît dans la liste, seuls le libellé et les dates sont visibles
