# Spec Delta

## ADDED Requirements

### Requirement: Offer an MCP access section

Le système SHALL afficher, dans la page d'administration et après la section Sauvegarde, une section « Accès agent (MCP) » contenant le formulaire de création d'un jeton, la liste des jetons actifs avec leur libellé, leur date de création et leur dernière utilisation, un contrôle de révocation par jeton, l'URL de l'endpoint MCP et un extrait de configuration prêt à coller dans un client.

#### Scenario: The MCP access section follows the backup

- **WHEN** la page d'administration est rendue
- **THEN** la section « Accès agent (MCP) » suit immédiatement la section Sauvegarde

#### Scenario: The section explains how to connect

- **WHEN** la section est rendue
- **THEN** elle affiche l'URL `https://<origine>/mcp`, l'en-tête `Authorization: Bearer <jeton>` et un extrait de configuration de client MCP

#### Scenario: The token list is complete

- **WHEN** le compte possède des jetons actifs
- **THEN** chacun est listé avec son libellé, sa date de création et sa dernière utilisation, et propose un bouton de révocation

#### Scenario: No token is displayed in clear

- **WHEN** la section est rendue après le premier affichage du secret
- **THEN** aucun secret ni empreinte n'apparaît dans la liste, seuls le libellé et les dates sont visibles

#### Scenario: The section works with no token

- **WHEN** le compte n'a encore créé aucun jeton
- **THEN** la section affiche son état vide, le formulaire de création et l'extrait de configuration, sans erreur
