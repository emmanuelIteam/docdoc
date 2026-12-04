//! Serveur MCP : neuf outils bornés pour manipuler les domaines, les projets et
//! les tâches d'un compte.
//!
//! Les outils ne reçoivent jamais d'identifiant de compte : le middleware
//! `mcp_auth` a résolu le jeton et déposé `McpAuth` dans les extensions de la
//! requête HTTP, que `rmcp` transmet aux outils. Les lectures parcourent le
//! `SharedSpace` en cache ; les écritures suivent une copie par domaine,
//! persistée avant d'être publiée en mémoire.

use std::time::Instant;

use axum::http::request::Parts;
use rmcp::handler::server::wrapper::Parameters;
use rmcp::model::CallToolResult;
use rmcp::schemars::{self, JsonSchema};
use rmcp::service::RequestContext;
use rmcp::{tool, tool_handler, tool_router, ErrorData as McpError, RoleServer, ServerHandler};
use serde::Deserialize;
use serde_json::{json, Value};
use tracing::info;

use crate::app::AppState;
use crate::mcp_auth::McpAuth;
use crate::model::{
    ensure_display_order, find_node, find_path, make_domain, node_at, node_at_mut, rubrique_label,
    set_status, Domain, Node, VALID_STATUSES,
};
use crate::space::{board_tasks, Space, GTD_RUBRIQUES};
use crate::storage;
use unicode_normalization::UnicodeNormalization;

const MAX_TITLE_CHARS: usize = 500;
const MAX_KEYWORDS_CHARS: usize = 200;
const SEARCH_DEFAULT_LIMIT: usize = 20;
const SEARCH_MAX_LIMIT: usize = 50;
const TREE_DEFAULT_DEPTH: usize = 3;
const TREE_MAX_DEPTH: usize = 10;
const TREE_DEFAULT_NODES: usize = 500;
const TREE_MAX_NODES: usize = 2_000;

/* ------------------------------------------------------------------ */
/* Erreurs d'outil                                                      */
/* ------------------------------------------------------------------ */

#[derive(Debug)]
pub struct ToolFailure {
    pub code: &'static str,
    pub message: String,
    pub candidates: Option<Value>,
}

impl ToolFailure {
    pub fn new(code: &'static str, message: impl Into<String>) -> ToolFailure {
        ToolFailure {
            code,
            message: message.into(),
            candidates: None,
        }
    }

    pub fn with_candidates(
        code: &'static str,
        message: impl Into<String>,
        candidates: Value,
    ) -> ToolFailure {
        ToolFailure {
            code,
            message: message.into(),
            candidates: Some(candidates),
        }
    }

    fn to_json(&self) -> Value {
        let mut value = json!({ "code": self.code, "message": self.message });
        if let Some(candidates) = &self.candidates {
            value["candidates"] = candidates.clone();
        }
        value
    }
}

type Outcome = Result<Value, ToolFailure>;

fn ok(value: Value) -> Result<CallToolResult, McpError> {
    Ok(CallToolResult::structured(value))
}

fn fail(failure: ToolFailure) -> Result<CallToolResult, McpError> {
    Ok(CallToolResult::structured_error(failure.to_json()))
}

/* ------------------------------------------------------------------ */
/* Entrées des outils                                                   */
/* ------------------------------------------------------------------ */

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ListProjectsArgs {
    /// Slug ou nom du domaine.
    pub domain: String,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ListActiveTasksArgs {
    /// Slug ou nom du domaine ; absent = tous les domaines du compte.
    #[serde(default)]
    pub domain: Option<String>,
    /// `in_progress` (« À faire ») ou `waiting` (« En attente ») ; absent = les deux.
    #[serde(default)]
    pub rubrique: Option<String>,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CreateTaskArgs {
    /// Slug ou nom du domaine.
    pub domain: String,
    /// Identifiant ou titre du projet de premier niveau.
    pub project: String,
    /// Titre de la nouvelle tâche (500 caractères au plus).
    pub title: String,
    /// Identifiant d'une tâche parente du même projet, pour créer une sous-tâche.
    #[serde(default)]
    pub parent_task_id: Option<String>,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CreateDomainArgs {
    /// Nom du nouveau domaine (500 caractères au plus).
    pub name: String,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CreateProjectArgs {
    /// Slug ou nom du domaine.
    pub domain: String,
    /// Titre du nouveau projet de premier niveau (500 caractères au plus).
    pub title: String,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SearchTasksArgs {
    /// Mots-clés séparés par des espaces ; tous doivent figurer dans le titre.
    pub keywords: String,
    #[serde(default)]
    pub domain: Option<String>,
    #[serde(default)]
    pub project: Option<String>,
    #[serde(default)]
    pub status: Option<String>,
    #[serde(default)]
    pub limit: Option<usize>,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct UpdateTaskStatusArgs {
    /// Identifiant de la tâche.
    pub task_id: String,
    /// `todo`, `in_progress`, `waiting` ou `done`.
    pub status: String,
    /// `head` (défaut) ou `subtree`.
    #[serde(default)]
    pub scope: Option<String>,
    #[serde(default)]
    pub domain: Option<String>,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct GetTaskTreeArgs {
    /// Slug ou nom du domaine.
    pub domain: String,
    #[serde(default)]
    pub project: Option<String>,
    #[serde(default)]
    pub root_task_id: Option<String>,
    #[serde(default)]
    pub depth: Option<usize>,
    #[serde(default)]
    pub max_nodes: Option<usize>,
}

/* ------------------------------------------------------------------ */
/* Résolution et formatage communs                                      */
/* ------------------------------------------------------------------ */

fn normalize(value: &str) -> String {
    use unicode_normalization::char::is_combining_mark;
    let stripped: String = value
        .nfd()
        .filter(|character| !is_combining_mark(*character))
        .collect();
    stripped
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}

fn domain_summary(domain: &Domain) -> Value {
    json!({ "id": domain.id, "name": domain.name, "slug": domain.slug })
}

/// L'entrée de domaine des lectures : identité, ordre d'affichage et nombre de
/// projets de premier niveau.
fn domain_entry(domain: &Domain) -> Value {
    json!({
        "id": domain.id,
        "name": domain.name,
        "slug": domain.slug,
        "order": domain.order,
        "project_count": domain.projects.len(),
    })
}

fn resolve_domain<'a>(space: &'a Space, query: &str) -> Result<&'a Domain, ToolFailure> {
    let query = query.trim();
    if query.is_empty() {
        return Err(ToolFailure::new("invalid_argument", "Domaine requis."));
    }
    let by_slug = space.domains.values().find(|domain| domain.slug == query);
    if let Some(domain) = by_slug {
        return Ok(domain);
    }
    let wanted = normalize(query);
    let matches: Vec<&Domain> = space
        .domains
        .values()
        .filter(|domain| normalize(&domain.name) == wanted)
        .collect();
    match matches.len() {
        1 => Ok(matches[0]),
        0 => Err(ToolFailure::new(
            "domain_not_found",
            format!("Aucun domaine « {query} » dans cet espace."),
        )),
        _ => {
            let mut candidates: Vec<Value> = matches
                .iter()
                .map(|domain| json!({ "id": domain.id, "name": domain.name, "slug": domain.slug }))
                .collect();
            candidates.sort_by(|a, b| a["slug"].as_str().cmp(&b["slug"].as_str()));
            Err(ToolFailure::with_candidates(
                "ambiguous_domain",
                format!("Plusieurs domaines correspondent à « {query} »."),
                Value::Array(candidates),
            ))
        }
    }
}

fn resolve_project<'a>(domain: &'a Domain, query: &str) -> Result<&'a Node, ToolFailure> {
    let query = query.trim();
    if query.is_empty() {
        return Err(ToolFailure::new("invalid_argument", "Projet requis."));
    }
    if let Some(node) = domain.projects.iter().find(|node| node.id == query) {
        return Ok(node);
    }
    let wanted = normalize(query);
    let matches: Vec<&Node> = domain
        .projects
        .iter()
        .filter(|node| normalize(&node.title) == wanted)
        .collect();
    match matches.len() {
        1 => Ok(matches[0]),
        0 => Err(ToolFailure::new(
            "project_not_found",
            format!(
                "Aucun projet « {query} » dans le domaine « {} ».",
                domain.name
            ),
        )),
        _ => {
            let candidates: Vec<Value> = matches
                .iter()
                .map(|node| json!({ "id": node.id, "title": node.title }))
                .collect();
            Err(ToolFailure::with_candidates(
                "ambiguous_project",
                format!("Plusieurs projets correspondent à « {query} »."),
                Value::Array(candidates),
            ))
        }
    }
}

fn node_path<'a>(nodes: &'a [Node], id: &str, out: &mut Vec<&'a Node>) -> bool {
    for node in nodes {
        out.push(node);
        if node.id == id {
            return true;
        }
        if node_path(&node.children, id, out) {
            return true;
        }
        out.pop();
    }
    false
}

fn path_json(path: &[&Node]) -> Value {
    Value::Array(
        path.iter()
            .map(|node| json!({ "id": node.id, "title": node.title }))
            .collect(),
    )
}

fn task_json(domain: &Domain, node: &Node, path: &[&Node]) -> Value {
    json!({
        "id": node.id,
        "title": node.title,
        "status": node.status,
        "domain": domain_summary(domain),
        "project": path.first().map(|project| json!({ "id": project.id, "title": project.title })),
        "path": path_json(path),
        "depth": path.len().saturating_sub(1),
    })
}

fn count_subtree(node: &Node) -> usize {
    1 + node.children.iter().map(count_subtree).sum::<usize>()
}

fn validate_status(status: &str) -> Result<(), ToolFailure> {
    if VALID_STATUSES.contains(&status) {
        Ok(())
    } else {
        Err(ToolFailure::new(
            "invalid_status",
            format!("Statut « {status} » invalide ; utilisez todo, in_progress, waiting ou done."),
        ))
    }
}

/* ------------------------------------------------------------------ */
/* Lectures                                                             */
/* ------------------------------------------------------------------ */

pub fn list_domains(space: &Space) -> Value {
    let domains: Vec<Value> = space
        .domain_list
        .iter()
        .filter_map(|summary| space.domains.get(&summary.id))
        .map(domain_entry)
        .collect();
    json!({ "domains": domains })
}

pub fn list_projects(space: &Space, args: &ListProjectsArgs) -> Outcome {
    let domain = resolve_domain(space, &args.domain)?;
    let projects: Vec<Value> = domain
        .projects
        .iter()
        .map(|project| {
            json!({
                "id": project.id,
                "title": project.title,
                "status": project.status,
                "task_count": project.children.iter().map(count_subtree).sum::<usize>(),
            })
        })
        .collect();
    Ok(json!({
        "domain": domain_summary(domain),
        "projects": projects,
    }))
}

pub fn list_active_tasks(space: &Space, args: &ListActiveTasksArgs) -> Outcome {
    if let Some(rubrique) = args.rubrique.as_deref() {
        if !GTD_RUBRIQUES.contains(&rubrique) {
            return Err(ToolFailure::new(
                "invalid_rubrique",
                format!("Rubrique « {rubrique} » invalide ; utilisez in_progress ou waiting."),
            ));
        }
    }
    let domain_filter = match args.domain.as_deref() {
        Some(query) => Some(resolve_domain(space, query)?.id.clone()),
        None => None,
    };
    let buckets = board_tasks(space);
    let mut rubriques = Vec::new();
    let mut total = 0usize;
    for (index, rubrique) in GTD_RUBRIQUES.iter().enumerate() {
        if let Some(requested) = args.rubrique.as_deref() {
            if requested != *rubrique {
                continue;
            }
        }
        let mut tasks = Vec::new();
        for entry in &buckets[index] {
            if domain_filter
                .as_deref()
                .is_some_and(|id| entry.domain.id != id)
            {
                continue;
            }
            let mut path = Vec::new();
            if !node_path(&entry.domain.projects, &entry.node.id, &mut path) {
                continue;
            }
            let mut value = task_json(&entry.domain, &entry.node, &path);
            value["position"] = json!(tasks.len());
            tasks.push(value);
        }
        total += tasks.len();
        rubriques.push(json!({
            "id": rubrique,
            "label": rubrique_label(rubrique),
            "tasks": tasks,
        }));
    }
    Ok(json!({ "rubriques": rubriques, "count": total }))
}

pub fn search_tasks(space: &Space, args: &SearchTasksArgs) -> Outcome {
    let keywords = args.keywords.trim();
    if keywords.is_empty() {
        return Err(ToolFailure::new(
            "invalid_keywords",
            "Mots-clés requis : la recherche se fait sur un ou plusieurs mots.",
        ));
    }
    if keywords.chars().count() > MAX_KEYWORDS_CHARS {
        return Err(ToolFailure::new(
            "invalid_keywords",
            format!("Les mots-clés ne peuvent pas dépasser {MAX_KEYWORDS_CHARS} caractères."),
        ));
    }
    let terms: Vec<String> = keywords
        .split_whitespace()
        .map(normalize)
        .filter(|term| !term.is_empty())
        .collect();
    if terms.is_empty() {
        return Err(ToolFailure::new(
            "invalid_keywords",
            "Mots-clés requis : la recherche se fait sur un ou plusieurs mots.",
        ));
    }
    if let Some(status) = args.status.as_deref() {
        validate_status(status)?;
    }
    let limit = args
        .limit
        .unwrap_or(SEARCH_DEFAULT_LIMIT)
        .clamp(1, SEARCH_MAX_LIMIT);
    let domain_filter = match args.domain.as_deref() {
        Some(query) => Some(resolve_domain(space, query)?.id.clone()),
        None => None,
    };
    if args.project.is_some() && domain_filter.is_none() {
        return Err(ToolFailure::new(
            "invalid_argument",
            "Le filtre de projet exige un domaine.",
        ));
    }
    let project_filter = match (args.project.as_deref(), domain_filter.as_deref()) {
        (Some(project), Some(domain_id)) => {
            let domain = space
                .domains
                .get(domain_id)
                .ok_or_else(|| ToolFailure::new("domain_not_found", "Domaine introuvable."))?;
            Some(resolve_project(domain, project)?.id.clone())
        }
        _ => None,
    };

    let mut matches = Vec::new();
    let mut truncated = false;
    'domains: for summary in &space.domain_list {
        let Some(domain) = space.domains.get(&summary.id) else {
            continue;
        };
        if domain_filter.as_deref().is_some_and(|id| domain.id != id) {
            continue;
        }
        let order = ensure_display_order(&domain.projects, &domain.display_order);
        for id in order {
            let Some(node) = find_node(&domain.projects, &id) else {
                continue;
            };
            let title = normalize(&node.title);
            if !terms.iter().all(|term| title.contains(term)) {
                continue;
            }
            if let Some(status) = args.status.as_deref() {
                if node.status != status {
                    continue;
                }
            }
            let mut path = Vec::new();
            if !node_path(&domain.projects, &id, &mut path) {
                continue;
            }
            if let Some(project_id) = &project_filter {
                if path.first().map(|project| &project.id) != Some(project_id) {
                    continue;
                }
            }
            if matches.len() >= limit {
                truncated = true;
                break 'domains;
            }
            matches.push(task_json(domain, node, &path));
        }
    }
    Ok(json!({
        "matches": matches,
        "count": matches.len(),
        "truncated": truncated,
    }))
}

fn tree_node(node: &Node, depth_left: usize, budget: &mut usize) -> (Value, bool) {
    *budget = budget.saturating_sub(1);
    let mut children = Vec::new();
    let mut truncated = false;
    if depth_left > 0 {
        for child in &node.children {
            if *budget == 0 {
                truncated = true;
                break;
            }
            let (value, child_truncated) = tree_node(child, depth_left - 1, budget);
            truncated |= child_truncated;
            children.push(value);
        }
    } else if !node.children.is_empty() {
        truncated = true;
    }
    (
        json!({
            "id": node.id,
            "title": node.title,
            "status": node.status,
            "collapsed": node.collapsed,
            "children": children,
        }),
        truncated,
    )
}

pub fn get_task_tree(space: &Space, args: &GetTaskTreeArgs) -> Outcome {
    let domain = resolve_domain(space, &args.domain)?;
    let depth = args
        .depth
        .unwrap_or(TREE_DEFAULT_DEPTH)
        .clamp(1, TREE_MAX_DEPTH);
    let mut budget = args
        .max_nodes
        .unwrap_or(TREE_DEFAULT_NODES)
        .clamp(1, TREE_MAX_NODES);
    let initial_budget = budget;

    let roots: Vec<&Node> = if let Some(task_id) = args.root_task_id.as_deref() {
        let Some(path) = find_path(&domain.projects, task_id) else {
            return Err(ToolFailure::new(
                "task_not_found",
                format!("Aucune tâche « {task_id} » dans ce domaine."),
            ));
        };
        vec![node_at(&domain.projects, &path).expect("chemin valide")]
    } else if let Some(project) = args.project.as_deref() {
        vec![resolve_project(domain, project)?]
    } else {
        domain.projects.iter().collect()
    };

    let mut values = Vec::new();
    let mut truncated = false;
    for root in roots {
        if budget == 0 {
            truncated = true;
            break;
        }
        let (value, child_truncated) = tree_node(root, depth, &mut budget);
        truncated |= child_truncated;
        values.push(value);
    }
    Ok(json!({
        "domain": domain_summary(domain),
        "roots": values,
        "node_count": initial_budget - budget,
        "truncated": truncated,
    }))
}

/* ------------------------------------------------------------------ */
/* Écritures                                                            */
/* ------------------------------------------------------------------ */

async fn publish_domain(
    state: &AppState,
    space: &mut Space,
    mut domain: Domain,
) -> Result<(), ToolFailure> {
    domain.display_order = ensure_display_order(&domain.projects, &domain.display_order);
    let payload = serde_json::to_value(&domain)
        .map_err(|err| ToolFailure::new("storage_error", err.to_string()))?;
    state
        .storage
        .write_json(&storage::domain_key(&space.user_id, &domain.id), &payload)
        .await
        .map_err(|err| ToolFailure::new("storage_error", format!("Écriture impossible : {err}")))?;
    space.domains.insert(domain.id.clone(), domain.clone());
    space.rebuild_domain_list();
    Ok(())
}

pub async fn create_domain(
    state: &AppState,
    space: &mut Space,
    args: &CreateDomainArgs,
) -> Outcome {
    let name = args.name.trim();
    if name.is_empty() {
        return Err(ToolFailure::new(
            "invalid_name",
            "Le nom du domaine ne peut pas être vide.",
        ));
    }
    if name.chars().count() > MAX_TITLE_CHARS {
        return Err(ToolFailure::new(
            "invalid_name",
            format!("Le nom du domaine ne peut pas dépasser {MAX_TITLE_CHARS} caractères."),
        ));
    }
    let wanted = normalize(name);
    if space
        .domains
        .values()
        .any(|domain| normalize(&domain.name) == wanted)
    {
        return Err(ToolFailure::new(
            "duplicate_domain",
            format!("Un domaine « {name} » existe déjà dans cet espace."),
        ));
    }

    let domain = make_domain(&space.domains, &space.domain_list, name);
    let entry = domain_entry(&domain);
    publish_domain(state, space, domain).await?;
    Ok(json!({ "domain": entry }))
}

pub async fn create_project(
    state: &AppState,
    space: &mut Space,
    args: &CreateProjectArgs,
) -> Outcome {
    let title = args.title.trim();
    if title.is_empty() {
        return Err(ToolFailure::new(
            "invalid_title",
            "Le titre ne peut pas être vide.",
        ));
    }
    if title.chars().count() > MAX_TITLE_CHARS {
        return Err(ToolFailure::new(
            "invalid_title",
            format!("Le titre ne peut pas dépasser {MAX_TITLE_CHARS} caractères."),
        ));
    }
    let domain_id = resolve_domain(space, &args.domain)?.id.clone();
    let mut domain = space
        .domains
        .get(&domain_id)
        .cloned()
        .ok_or_else(|| ToolFailure::new("domain_not_found", "Domaine introuvable."))?;
    let wanted = normalize(title);
    if domain
        .projects
        .iter()
        .any(|project| normalize(&project.title) == wanted)
    {
        return Err(ToolFailure::new(
            "duplicate_project",
            format!(
                "Un projet « {title} » existe déjà dans le domaine « {} ».",
                domain.name
            ),
        ));
    }

    let node = Node::new(title.to_string());
    let project_id = node.id.clone();
    domain.projects.push(node);
    publish_domain(state, space, domain).await?;

    let domain = space
        .domains
        .get(&domain_id)
        .ok_or_else(|| ToolFailure::new("domain_not_found", "Domaine introuvable."))?;
    let project = domain
        .projects
        .iter()
        .find(|project| project.id == project_id)
        .ok_or_else(|| ToolFailure::new("project_not_found", "Projet introuvable."))?;
    let path = vec![project];
    Ok(json!({
        "project": {
            "id": project.id,
            "title": project.title,
            "status": project.status,
            "domain": domain_summary(domain),
            "path": path_json(&path),
            "depth": path.len().saturating_sub(1),
        }
    }))
}

pub async fn create_task(state: &AppState, space: &mut Space, args: &CreateTaskArgs) -> Outcome {
    let title = args.title.trim();
    if title.is_empty() {
        return Err(ToolFailure::new(
            "invalid_title",
            "Le titre ne peut pas être vide.",
        ));
    }
    if title.chars().count() > MAX_TITLE_CHARS {
        return Err(ToolFailure::new(
            "invalid_title",
            format!("Le titre ne peut pas dépasser {MAX_TITLE_CHARS} caractères."),
        ));
    }
    let domain_id = resolve_domain(space, &args.domain)?.id.clone();
    let mut domain = space
        .domains
        .get(&domain_id)
        .cloned()
        .ok_or_else(|| ToolFailure::new("domain_not_found", "Domaine introuvable."))?;
    let project_id = resolve_project(&domain, &args.project)?.id.clone();

    let parent_id = args.parent_task_id.clone();
    if let Some(parent) = parent_id.as_deref() {
        let Some(project) = domain.projects.iter().find(|node| node.id == project_id) else {
            return Err(ToolFailure::new("project_not_found", "Projet introuvable."));
        };
        if find_path(&project.children, parent).is_none() {
            return Err(ToolFailure::new(
                "parent_task_not_found",
                format!("Aucune tâche parente « {parent} » dans ce projet."),
            ));
        }
    }

    let node = Node::new(title.to_string());
    let node_id = node.id.clone();
    if let Some(parent) = parent_id.as_deref() {
        let Some(project) = domain
            .projects
            .iter_mut()
            .find(|node| node.id == project_id)
        else {
            return Err(ToolFailure::new("project_not_found", "Projet introuvable."));
        };
        let Some(path) = find_path(&project.children, parent) else {
            return Err(ToolFailure::new(
                "parent_task_not_found",
                "Tâche parente introuvable.",
            ));
        };
        node_at_mut(&mut project.children, &path)
            .expect("chemin valide")
            .children
            .push(node);
    } else {
        let Some(project) = domain
            .projects
            .iter_mut()
            .find(|node| node.id == project_id)
        else {
            return Err(ToolFailure::new("project_not_found", "Projet introuvable."));
        };
        project.children.push(node);
    }

    publish_domain(state, space, domain).await?;
    let domain = space
        .domains
        .get(&domain_id)
        .ok_or_else(|| ToolFailure::new("domain_not_found", "Domaine introuvable."))?;
    let node = find_node(&domain.projects, &node_id)
        .ok_or_else(|| ToolFailure::new("task_not_found", "Tâche introuvable."))?;
    let mut path = Vec::new();
    node_path(&domain.projects, &node_id, &mut path);
    Ok(json!({ "task": task_json(domain, node, &path) }))
}

pub async fn update_task_status(
    state: &AppState,
    space: &mut Space,
    args: &UpdateTaskStatusArgs,
) -> Outcome {
    validate_status(&args.status)?;
    let scope = match args.scope.as_deref() {
        None | Some("head") => "head",
        Some("subtree") => "subtree",
        Some(other) => {
            return Err(ToolFailure::new(
                "invalid_argument",
                format!("Portée « {other} » invalide ; utilisez head ou subtree."),
            ))
        }
    };

    let domain_id = match args.domain.as_deref() {
        Some(query) => resolve_domain(space, query)?.id.clone(),
        None => {
            let found = space
                .domains
                .values()
                .find(|domain| find_node(&domain.projects, &args.task_id).is_some())
                .map(|domain| domain.id.clone());
            found.ok_or_else(|| {
                ToolFailure::new(
                    "task_not_found",
                    format!("Aucune tâche « {} » dans cet espace.", args.task_id),
                )
            })?
        }
    };

    let mut domain = space
        .domains
        .get(&domain_id)
        .cloned()
        .ok_or_else(|| ToolFailure::new("domain_not_found", "Domaine introuvable."))?;
    let Some(path) = find_path(&domain.projects, &args.task_id) else {
        return Err(ToolFailure::new(
            "task_not_found",
            format!("Aucune tâche « {} » dans ce domaine.", args.task_id),
        ));
    };
    let node = node_at(&domain.projects, &path).expect("chemin valide");
    let updated_count = if scope == "subtree" {
        count_subtree(node)
    } else {
        1
    };
    if !set_status(&mut domain.projects, &args.task_id, &args.status, scope) {
        return Err(ToolFailure::new(
            "task_not_found",
            "La tâche n'a pas pu être mise à jour.",
        ));
    }
    publish_domain(state, space, domain).await?;

    let domain = space
        .domains
        .get(&domain_id)
        .ok_or_else(|| ToolFailure::new("domain_not_found", "Domaine introuvable."))?;
    let Some(path) = find_path(&domain.projects, &args.task_id) else {
        return Err(ToolFailure::new("task_not_found", "Tâche introuvable."));
    };
    let node = node_at(&domain.projects, &path).expect("chemin valide");
    let mut ancestor_path = Vec::new();
    node_path(&domain.projects, &args.task_id, &mut ancestor_path);
    Ok(json!({
        "task": task_json(domain, node, &ancestor_path),
        "updated_count": updated_count,
        "scope": scope,
    }))
}

/* ------------------------------------------------------------------ */
/* Serveur MCP                                                          */
/* ------------------------------------------------------------------ */

#[derive(Clone)]
pub struct McpServer {
    state: AppState,
}

impl McpServer {
    pub fn new(state: AppState) -> McpServer {
        McpServer { state }
    }

    fn auth(context: &RequestContext<RoleServer>) -> Option<McpAuth> {
        let parts = context.extensions.get::<Parts>()?;
        parts.extensions.get::<McpAuth>().cloned()
    }

    fn log(tool: &str, auth: &McpAuth, outcome: &str, code: Option<&str>, started: Instant) {
        info!(
            mcp.tool = tool,
            mcp.token_id = %auth.token_id,
            mcp.user_id = %auth.user_id,
            mcp.outcome = outcome,
            mcp.code = code.unwrap_or(""),
            mcp.duration_ms = started.elapsed().as_millis() as u64,
            "appel outil MCP"
        );
    }
}

#[tool_router]
impl McpServer {
    #[tool(
        description = "Liste les domaines du compte, avec leur identifiant, nom, slug, ordre et nombre de projets.",
        annotations(read_only_hint = true)
    )]
    async fn list_domains(
        &self,
        context: RequestContext<RoleServer>,
    ) -> Result<CallToolResult, McpError> {
        let Some(auth) = Self::auth(&context) else {
            return fail(ToolFailure::new("unauthorized", "Jeton MCP absent."));
        };
        let started = Instant::now();
        let handle = self.state.space_for(&auth.user_id, &auth.email).await;
        let space = handle.lock().await;
        let result = list_domains(&space);
        Self::log("list_domains", &auth, "ok", None, started);
        ok(result)
    }

    #[tool(
        description = "Liste les projets de premier niveau d'un domaine, avec leur identifiant et leur statut.",
        annotations(read_only_hint = true)
    )]
    async fn list_projects(
        &self,
        Parameters(args): Parameters<ListProjectsArgs>,
        context: RequestContext<RoleServer>,
    ) -> Result<CallToolResult, McpError> {
        let Some(auth) = Self::auth(&context) else {
            return fail(ToolFailure::new("unauthorized", "Jeton MCP absent."));
        };
        let started = Instant::now();
        let handle = self.state.space_for(&auth.user_id, &auth.email).await;
        let space = handle.lock().await;
        let result = list_projects(&space, &args);
        match &result {
            Ok(_) => Self::log("list_projects", &auth, "ok", None, started),
            Err(failure) => Self::log("list_projects", &auth, "error", Some(failure.code), started),
        }
        match result {
            Ok(value) => ok(value),
            Err(failure) => fail(failure),
        }
    }

    #[tool(
        description = "Liste les tâches du tableau GTD : « À faire » (in_progress) et « En attente » (waiting), une branche n'étant représentée que par sa ligne active la plus profonde.",
        annotations(read_only_hint = true)
    )]
    async fn list_active_tasks(
        &self,
        Parameters(args): Parameters<ListActiveTasksArgs>,
        context: RequestContext<RoleServer>,
    ) -> Result<CallToolResult, McpError> {
        let Some(auth) = Self::auth(&context) else {
            return fail(ToolFailure::new("unauthorized", "Jeton MCP absent."));
        };
        let started = Instant::now();
        let handle = self.state.space_for(&auth.user_id, &auth.email).await;
        let space = handle.lock().await;
        let result = list_active_tasks(&space, &args);
        match &result {
            Ok(_) => Self::log("list_active_tasks", &auth, "ok", None, started),
            Err(failure) => Self::log(
                "list_active_tasks",
                &auth,
                "error",
                Some(failure.code),
                started,
            ),
        }
        match result {
            Ok(value) => ok(value),
            Err(failure) => fail(failure),
        }
    }

    #[tool(
        description = "Crée une tâche sous un projet, ou sous une tâche parente, avec le statut initial todo."
    )]
    async fn create_task(
        &self,
        Parameters(args): Parameters<CreateTaskArgs>,
        context: RequestContext<RoleServer>,
    ) -> Result<CallToolResult, McpError> {
        let Some(auth) = Self::auth(&context) else {
            return fail(ToolFailure::new("unauthorized", "Jeton MCP absent."));
        };
        let started = Instant::now();
        let handle = self.state.space_for(&auth.user_id, &auth.email).await;
        let mut space = handle.lock().await;
        let result = create_task(&self.state, &mut space, &args).await;
        match &result {
            Ok(_) => Self::log("create_task", &auth, "ok", None, started),
            Err(failure) => Self::log("create_task", &auth, "error", Some(failure.code), started),
        }
        match result {
            Ok(value) => ok(value),
            Err(failure) => fail(failure),
        }
    }

    #[tool(
        description = "Crée un domaine vide avec un slug unique et l'ordre suivant ; refuse un nom vide, trop long ou déjà utilisé."
    )]
    async fn create_domain(
        &self,
        Parameters(args): Parameters<CreateDomainArgs>,
        context: RequestContext<RoleServer>,
    ) -> Result<CallToolResult, McpError> {
        let Some(auth) = Self::auth(&context) else {
            return fail(ToolFailure::new("unauthorized", "Jeton MCP absent."));
        };
        let started = Instant::now();
        let handle = self.state.space_for(&auth.user_id, &auth.email).await;
        let mut space = handle.lock().await;
        let result = create_domain(&self.state, &mut space, &args).await;
        match &result {
            Ok(_) => Self::log("create_domain", &auth, "ok", None, started),
            Err(failure) => Self::log("create_domain", &auth, "error", Some(failure.code), started),
        }
        match result {
            Ok(value) => ok(value),
            Err(failure) => fail(failure),
        }
    }

    #[tool(
        description = "Crée un projet de premier niveau à la fin des projets d'un domaine ; refuse un domaine inconnu, un titre vide et un titre déjà pris."
    )]
    async fn create_project(
        &self,
        Parameters(args): Parameters<CreateProjectArgs>,
        context: RequestContext<RoleServer>,
    ) -> Result<CallToolResult, McpError> {
        let Some(auth) = Self::auth(&context) else {
            return fail(ToolFailure::new("unauthorized", "Jeton MCP absent."));
        };
        let started = Instant::now();
        let handle = self.state.space_for(&auth.user_id, &auth.email).await;
        let mut space = handle.lock().await;
        let result = create_project(&self.state, &mut space, &args).await;
        match &result {
            Ok(_) => Self::log("create_project", &auth, "ok", None, started),
            Err(failure) => Self::log(
                "create_project",
                &auth,
                "error",
                Some(failure.code),
                started,
            ),
        }
        match result {
            Ok(value) => ok(value),
            Err(failure) => fail(failure),
        }
    }

    #[tool(
        description = "Recherche des tâches par mots-clés dans leur titre, avec filtres optionnels de domaine, projet et statut.",
        annotations(read_only_hint = true)
    )]
    async fn search_tasks(
        &self,
        Parameters(args): Parameters<SearchTasksArgs>,
        context: RequestContext<RoleServer>,
    ) -> Result<CallToolResult, McpError> {
        let Some(auth) = Self::auth(&context) else {
            return fail(ToolFailure::new("unauthorized", "Jeton MCP absent."));
        };
        let started = Instant::now();
        let handle = self.state.space_for(&auth.user_id, &auth.email).await;
        let space = handle.lock().await;
        let result = search_tasks(&space, &args);
        match &result {
            Ok(_) => Self::log("search_tasks", &auth, "ok", None, started),
            Err(failure) => Self::log("search_tasks", &auth, "error", Some(failure.code), started),
        }
        match result {
            Ok(value) => ok(value),
            Err(failure) => fail(failure),
        }
    }

    #[tool(
        description = "Change le statut d'une tâche (todo, in_progress, waiting, done), sur sa tête seule ou sur tout son sous-arbre."
    )]
    async fn update_task_status(
        &self,
        Parameters(args): Parameters<UpdateTaskStatusArgs>,
        context: RequestContext<RoleServer>,
    ) -> Result<CallToolResult, McpError> {
        let Some(auth) = Self::auth(&context) else {
            return fail(ToolFailure::new("unauthorized", "Jeton MCP absent."));
        };
        let started = Instant::now();
        let handle = self.state.space_for(&auth.user_id, &auth.email).await;
        let mut space = handle.lock().await;
        let result = update_task_status(&self.state, &mut space, &args).await;
        match &result {
            Ok(_) => Self::log("update_task_status", &auth, "ok", None, started),
            Err(failure) => Self::log(
                "update_task_status",
                &auth,
                "error",
                Some(failure.code),
                started,
            ),
        }
        match result {
            Ok(value) => ok(value),
            Err(failure) => fail(failure),
        }
    }

    #[tool(
        description = "Explore l'arborescence d'un domaine, d'un projet ou d'une tâche, avec une profondeur et un nombre de nœuds bornés.",
        annotations(read_only_hint = true)
    )]
    async fn get_task_tree(
        &self,
        Parameters(args): Parameters<GetTaskTreeArgs>,
        context: RequestContext<RoleServer>,
    ) -> Result<CallToolResult, McpError> {
        let Some(auth) = Self::auth(&context) else {
            return fail(ToolFailure::new("unauthorized", "Jeton MCP absent."));
        };
        let started = Instant::now();
        let handle = self.state.space_for(&auth.user_id, &auth.email).await;
        let space = handle.lock().await;
        let result = get_task_tree(&space, &args);
        match &result {
            Ok(_) => Self::log("get_task_tree", &auth, "ok", None, started),
            Err(failure) => Self::log("get_task_tree", &auth, "error", Some(failure.code), started),
        }
        match result {
            Ok(value) => ok(value),
            Err(failure) => fail(failure),
        }
    }
}

#[tool_handler(
    name = "docdoc",
    instructions = "Serveur MCP de docdoc : créez des domaines, des projets et des tâches, listez les domaines et projets, cherchez des tâches, changez leur statut et explorez l'arborescence."
)]
impl ServerHandler for McpServer {}

/* ------------------------------------------------------------------ */
/* Tests                                                                */
/* ------------------------------------------------------------------ */

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::test_state;
    use crate::mcp_auth::McpAuth;
    use crate::space::{HomeOrder, Space};
    use std::collections::HashMap;

    fn node(id: &str, title: &str, status: &str, children: Vec<Node>) -> Node {
        Node {
            id: id.to_string(),
            title: title.to_string(),
            status: status.to_string(),
            collapsed: false,
            children,
            extra: serde_json::Map::new(),
        }
    }

    fn test_space() -> Space {
        let domain = Domain {
            id: "d1".to_string(),
            name: "Maison".to_string(),
            slug: "maison".to_string(),
            order: 0.0,
            labels: Vec::new(),
            projects: vec![
                node(
                    "p1",
                    "Cuisine",
                    "todo",
                    vec![
                        node("t1", "Réparer la porte", "in_progress", vec![]),
                        node("t2", "Acheter la peinture", "waiting", vec![]),
                    ],
                ),
                node("p2", "Garage", "todo", vec![]),
            ],
            display_order: Vec::new(),
        };
        let mut space = Space {
            user_id: "u1".to_string(),
            email: "u1@example.test".to_string(),
            domains: HashMap::new(),
            domain_list: vec![crate::model::DomainSummary {
                id: "d1".to_string(),
                name: "Maison".to_string(),
                slug: "maison".to_string(),
                order: 0.0,
                labels: Vec::new(),
            }],
            themes: Vec::new(),
            home_order: HomeOrder::default(),
        };
        space.domains.insert("d1".to_string(), domain);
        space
    }

    #[test]
    fn domains_and_projects_are_listed() {
        let space = test_space();
        assert_eq!(list_domains(&space)["domains"][0]["slug"], "maison");
        let result = list_projects(
            &space,
            &ListProjectsArgs {
                domain: "Masion".to_string(),
            },
        );
        assert!(result.is_err());
        let result = list_projects(
            &space,
            &ListProjectsArgs {
                domain: "maison".to_string(),
            },
        )
        .unwrap();
        assert_eq!(result["projects"].as_array().unwrap().len(), 2);
    }

    #[test]
    fn active_tasks_follow_the_board_rule() {
        let space = test_space();
        let result = list_active_tasks(
            &space,
            &ListActiveTasksArgs {
                domain: None,
                rubrique: None,
            },
        )
        .unwrap();
        assert_eq!(result["rubriques"][0]["tasks"][0]["id"], "t1");
        assert_eq!(result["rubriques"][1]["tasks"][0]["id"], "t2");
        assert!(list_active_tasks(
            &space,
            &ListActiveTasksArgs {
                domain: None,
                rubrique: Some("done".to_string()),
            },
        )
        .is_err());
    }

    #[test]
    fn search_matches_accents_and_all_words() {
        let space = test_space();
        let result = search_tasks(
            &space,
            &SearchTasksArgs {
                keywords: "reparer porte".to_string(),
                domain: None,
                project: None,
                status: None,
                limit: None,
            },
        )
        .unwrap();
        assert_eq!(result["matches"][0]["id"], "t1");
        let none = search_tasks(
            &space,
            &SearchTasksArgs {
                keywords: "porte garage".to_string(),
                domain: None,
                project: None,
                status: None,
                limit: None,
            },
        )
        .unwrap();
        assert_eq!(none["count"], 0);
    }

    #[test]
    fn tree_is_bounded_by_depth_and_nodes() {
        let space = test_space();
        let tree = get_task_tree(
            &space,
            &GetTaskTreeArgs {
                domain: "maison".to_string(),
                project: None,
                root_task_id: None,
                depth: Some(1),
                max_nodes: Some(10),
            },
        )
        .unwrap();
        assert_eq!(tree["roots"].as_array().unwrap().len(), 2);
        assert_eq!(tree["roots"][0]["children"][0]["id"], "t1");
        assert_eq!(tree["roots"][0]["children"][0]["children"], json!([]));
    }

    #[tokio::test]
    async fn create_and_update_are_persisted() {
        let state = test_state();
        let mut space = test_space();
        let created = create_task(
            &state,
            &mut space,
            &CreateTaskArgs {
                domain: "maison".to_string(),
                project: "Cuisine".to_string(),
                title: "Purger le radiateur".to_string(),
                parent_task_id: None,
            },
        )
        .await
        .unwrap();
        let id = created["task"]["id"].as_str().unwrap().to_string();
        assert_eq!(created["task"]["status"], "todo");
        let stored = state
            .storage
            .read_json(&storage::domain_key("u1", "d1"))
            .await
            .unwrap();
        assert!(stored.to_string().contains("Purger le radiateur"));

        let updated = update_task_status(
            &state,
            &mut space,
            &UpdateTaskStatusArgs {
                task_id: id.clone(),
                status: "done".to_string(),
                scope: Some("head".to_string()),
                domain: None,
            },
        )
        .await
        .unwrap();
        assert_eq!(updated["task"]["status"], "done");
        assert_eq!(updated["updated_count"], 1);
    }

    #[tokio::test]
    async fn failed_write_leaves_the_space_unchanged() {
        let state = test_state();
        let mut space = test_space();
        state.storage.set_fail_writes(true);
        let result = create_task(
            &state,
            &mut space,
            &CreateTaskArgs {
                domain: "maison".to_string(),
                project: "Cuisine".to_string(),
                title: "Jamais publiée".to_string(),
                parent_task_id: None,
            },
        )
        .await;
        assert!(result.is_err());
        assert_eq!(result.unwrap_err().code, "storage_error");
        let domain = space.domains.get("d1").unwrap();
        assert!(find_node(&domain.projects, "n'existe pas").is_none());
        assert_eq!(domain.projects[0].children.len(), 2);
        state.storage.set_fail_writes(false);
    }

    #[tokio::test]
    async fn create_domain_creates_a_unique_empty_domain() {
        let state = test_state();
        let mut space = test_space();
        let created = create_domain(
            &state,
            &mut space,
            &CreateDomainArgs {
                name: "  Jardin  ".to_string(),
            },
        )
        .await
        .unwrap();
        assert_eq!(created["domain"]["name"], "Jardin");
        assert_eq!(created["domain"]["slug"], "jardin");
        assert_eq!(created["domain"]["order"], 1.0);
        assert_eq!(created["domain"]["project_count"], 0);

        let id = created["domain"]["id"].as_str().unwrap().to_string();
        let stored = state
            .storage
            .read_json(&storage::domain_key("u1", &id))
            .await
            .unwrap();
        assert_eq!(stored["name"], "Jardin");
        let listed = list_domains(&space);
        assert!(listed["domains"]
            .as_array()
            .unwrap()
            .iter()
            .any(|domain| domain["slug"] == "jardin"));

        let duplicate = create_domain(
            &state,
            &mut space,
            &CreateDomainArgs {
                name: "Jàrdin".to_string(),
            },
        )
        .await;
        assert_eq!(duplicate.unwrap_err().code, "duplicate_domain");
        let empty = create_domain(
            &state,
            &mut space,
            &CreateDomainArgs {
                name: "   ".to_string(),
            },
        )
        .await;
        assert_eq!(empty.unwrap_err().code, "invalid_name");
        assert_eq!(space.domains.len(), 2);
    }

    #[tokio::test]
    async fn create_domain_storage_error() {
        let state = test_state();
        let mut space = test_space();
        state.storage.set_fail_writes(true);
        let result = create_domain(
            &state,
            &mut space,
            &CreateDomainArgs {
                name: "Jardin".to_string(),
            },
        )
        .await;
        assert_eq!(result.unwrap_err().code, "storage_error");
        assert_eq!(space.domains.len(), 1);
        assert!(!list_domains(&space)["domains"]
            .as_array()
            .unwrap()
            .iter()
            .any(|domain| domain["slug"] == "jardin"));
        state.storage.set_fail_writes(false);
    }

    #[tokio::test]
    async fn create_project_appends_and_accepts_tasks() {
        let state = test_state();
        let mut space = test_space();
        let created = create_project(
            &state,
            &mut space,
            &CreateProjectArgs {
                domain: "Maison".to_string(),
                title: "Jardin".to_string(),
            },
        )
        .await
        .unwrap();
        assert_eq!(created["project"]["title"], "Jardin");
        assert_eq!(created["project"]["status"], "todo");
        assert_eq!(created["project"]["depth"], 0);
        assert_eq!(created["project"]["path"][0]["title"], "Jardin");
        assert_eq!(created["project"]["domain"]["slug"], "maison");

        let domain = space.domains.get("d1").unwrap();
        assert_eq!(domain.projects.len(), 3);
        assert_eq!(domain.projects[2].title, "Jardin");
        let stored = state
            .storage
            .read_json(&storage::domain_key("u1", "d1"))
            .await
            .unwrap();
        assert!(stored.to_string().contains("Jardin"));

        let task = create_task(
            &state,
            &mut space,
            &CreateTaskArgs {
                domain: "maison".to_string(),
                project: "Jardin".to_string(),
                title: "Planter les tomates".to_string(),
                parent_task_id: None,
            },
        )
        .await
        .unwrap();
        assert_eq!(task["task"]["project"]["title"], "Jardin");
        assert_eq!(task["task"]["path"][0]["title"], "Jardin");

        let duplicate = create_project(
            &state,
            &mut space,
            &CreateProjectArgs {
                domain: "maison".to_string(),
                title: "jArDin".to_string(),
            },
        )
        .await;
        assert_eq!(duplicate.unwrap_err().code, "duplicate_project");
        let empty = create_project(
            &state,
            &mut space,
            &CreateProjectArgs {
                domain: "maison".to_string(),
                title: " ".to_string(),
            },
        )
        .await;
        assert_eq!(empty.unwrap_err().code, "invalid_title");
        let unknown = create_project(
            &state,
            &mut space,
            &CreateProjectArgs {
                domain: "Inconnu".to_string(),
                title: "Jardin".to_string(),
            },
        )
        .await;
        assert_eq!(unknown.unwrap_err().code, "domain_not_found");
    }

    #[tokio::test]
    async fn create_project_storage_error() {
        let state = test_state();
        let mut space = test_space();
        let before = space.domains.get("d1").unwrap().projects.len();
        state.storage.set_fail_writes(true);
        let result = create_project(
            &state,
            &mut space,
            &CreateProjectArgs {
                domain: "maison".to_string(),
                title: "Jardin".to_string(),
            },
        )
        .await;
        assert_eq!(result.unwrap_err().code, "storage_error");
        let domain = space.domains.get("d1").unwrap();
        assert_eq!(domain.projects.len(), before);
        assert!(domain
            .projects
            .iter()
            .all(|project| project.title != "Jardin"));
        state.storage.set_fail_writes(false);
    }

    #[test]
    fn auth_is_read_from_the_http_parts() {
        // Le middleware insère `McpAuth` dans les extensions de la requête HTTP ;
        // `rmcp` transmet les `Parts` aux outils. On vérifie ici le contrat de
        // lecture, sans dépendre d'un serveur.
        let mut parts = axum::http::Request::builder()
            .body(())
            .unwrap()
            .into_parts()
            .0;
        parts.extensions.insert(McpAuth {
            user_id: "u".to_string(),
            token_id: "t".to_string(),
            email: "e".to_string(),
        });
        assert_eq!(
            parts
                .extensions
                .get::<McpAuth>()
                .map(|auth| auth.user_id.as_str()),
            Some("u")
        );
    }

    #[test]
    fn ambiguous_domains_and_projects_are_refused() {
        let mut space = test_space();
        let mut second = space.domains.get("d1").unwrap().clone();
        second.id = "d2".to_string();
        second.slug = "maison-2".to_string();
        space.domain_list.push(crate::model::DomainSummary {
            id: "d2".to_string(),
            name: "Maison".to_string(),
            slug: "maison-2".to_string(),
            order: 1.0,
            labels: Vec::new(),
        });
        space.domains.insert("d2".to_string(), second);
        let failure = resolve_domain(&space, "Maison").unwrap_err();
        assert_eq!(failure.code, "ambiguous_domain");
        assert_eq!(failure.candidates.unwrap().as_array().unwrap().len(), 2);

        let domain = space.domains.get("d1").unwrap();
        let mut duplicated = domain.clone();
        let mut third = duplicated.projects[0].clone();
        third.id = "p3".to_string();
        duplicated.projects.push(third);
        let failure = resolve_project(&duplicated, "Cuisine").unwrap_err();
        assert_eq!(failure.code, "ambiguous_project");
    }

    #[tokio::test]
    async fn subtree_status_updates_each_descendant() {
        let state = test_state();
        let mut space = test_space();
        {
            let domain = space.domains.get_mut("d1").unwrap();
            domain.projects[0].children[0].children.push(node(
                "t1a",
                "Démonter la porte",
                "todo",
                vec![],
            ));
        }
        let result = update_task_status(
            &state,
            &mut space,
            &UpdateTaskStatusArgs {
                task_id: "t1".to_string(),
                status: "done".to_string(),
                scope: Some("subtree".to_string()),
                domain: Some("maison".to_string()),
            },
        )
        .await
        .unwrap();
        assert_eq!(result["updated_count"], 2);
        let domain = space.domains.get("d1").unwrap();
        assert_eq!(domain.projects[0].children[0].status, "done");
        assert_eq!(domain.projects[0].children[0].children[0].status, "done");
        assert!(update_task_status(
            &state,
            &mut space,
            &UpdateTaskStatusArgs {
                task_id: "t1".to_string(),
                status: "someday".to_string(),
                scope: None,
                domain: None,
            },
        )
        .await
        .is_err());
    }

    #[test]
    fn tree_truncation_is_reported() {
        let space = test_space();
        let tree = get_task_tree(
            &space,
            &GetTaskTreeArgs {
                domain: "maison".to_string(),
                project: None,
                root_task_id: None,
                depth: Some(10),
                max_nodes: Some(1),
            },
        )
        .unwrap();
        assert_eq!(tree["node_count"], 1);
        assert_eq!(tree["truncated"], true);
    }

    #[test]
    fn tool_router_exposes_exactly_nine_tools() {
        let tools = McpServer::tool_router().list_all();
        let names: Vec<&str> = tools.iter().map(|tool| tool.name.as_ref()).collect();
        assert_eq!(tools.len(), 9, "outils : {names:?}");
        assert!(names.contains(&"list_active_tasks"));
        assert!(names.contains(&"create_domain"));
        assert!(names.contains(&"create_project"));
        assert!(!names.iter().any(|name| name.contains("delete")));
    }
}
