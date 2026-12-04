# Spec Delta

## ADDED Requirements

### Requirement: Resolve the account from a valid access token

Le système SHALL résoudre l'espace d'un compte depuis un jeton d'accès MCP valide pour les requêtes de l'endpoint `/mcp`, exactement comme il le résout depuis une session pour les routes de l'application, et SHALL appliquer à ces requêtes les mêmes règles de confinement : aucune lecture ni écriture hors du préfixe du compte, aucun identifiant de compte accepté du client.

#### Scenario: The token selects the space

- **WHEN** une requête MCP authentifiée est traitée
- **THEN** les domaines, projets et tâches manipulés sont ceux du compte propriétaire du jeton

#### Scenario: A token never reaches another account

- **WHEN** un jeton du compte A nomme un domaine, un projet ou une tâche du compte B
- **THEN** la réponse ne contient aucune donnée du compte B et l'appel échoue comme pour un élément inexistant

#### Scenario: No client-supplied account is accepted

- **WHEN** une requête MCP contient un identifiant de compte ou d'espace dans ses arguments
- **THEN** il est ignoré ou refusé et seul le compte du jeton est utilisé

#### Scenario: A request without a valid token is refused

- **WHEN** une requête cible `/mcp` sans jeton valide
- **THEN** elle est refusée avant tout accès aux données de l'espace
