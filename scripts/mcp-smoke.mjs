#!/usr/bin/env node
// Vérification manuelle de l'endpoint MCP de docdoc, sans dépendance npm.
//
//   MCP_URL=http://localhost:3000/mcp MCP_TOKEN=docdoc_mcp_… node scripts/mcp-smoke.mjs
//
// Le script initialise une session MCP, liste les outils et exécute le cycle
// complet sur le premier domaine et le premier projet trouvés. Il crée une
// tâche réelle « [smoke] … » : la supprimer ensuite depuis l'interface.

const url = process.env.MCP_URL || 'http://localhost:3000/mcp';
const token = process.env.MCP_TOKEN || '';

if (!token) {
  console.error('MCP_TOKEN est requis (Administration → Accès agent (MCP)).');
  process.exit(2);
}

let nextId = 1;

function headers() {
  return {
    'Content-Type': 'application/json',
    Accept: 'application/json, text/event-stream',
    'MCP-Protocol-Version': '2025-11-25',
    Authorization: `Bearer ${token}`,
  };
}

function parseBody(text, contentType) {
  const trimmed = text.trim();
  if (!trimmed) return null;
  if (contentType.includes('text/event-stream')) {
    const events = trimmed
      .split(/\r?\n/)
      .filter((line) => line.startsWith('data:'))
      .map((line) => line.slice(5).trim())
      .filter(Boolean);
    if (!events.length) return null;
    return JSON.parse(events[events.length - 1]);
  }
  return JSON.parse(trimmed);
}

async function rpc(method, params = {}) {
  const id = nextId++;
  const response = await fetch(url, {
    method: 'POST',
    headers: headers(),
    body: JSON.stringify({ jsonrpc: '2.0', id, method, params }),
  });
  const text = await response.text();
  if (!response.ok) {
    throw new Error(`${method} → HTTP ${response.status} : ${text.slice(0, 300)}`);
  }
  const message = parseBody(text, response.headers.get('content-type') || '');
  if (!message) throw new Error(`${method} : réponse vide`);
  if (message.error) {
    throw new Error(`${method} → ${message.error.code} ${message.error.message}`);
  }
  return message.result;
}

async function callTool(name, args = {}) {
  const result = await rpc('tools/call', { name, arguments: args });
  if (result.isError) {
    const detail = result.structuredContent || result.content;
    throw new Error(`${name} → ${JSON.stringify(detail)}`);
  }
  return result.structuredContent || result.content;
}

function log(step, value) {
  console.log(`✓ ${step}${value === undefined ? '' : ` : ${JSON.stringify(value)}`}`);
}

async function main() {
  const init = await rpc('initialize', {
    protocolVersion: '2025-11-25',
    capabilities: {},
    clientInfo: { name: 'docdoc-mcp-smoke', version: '1.0.0' },
  });
  log('initialize', init.serverInfo && init.serverInfo.name);

  const tools = await rpc('tools/list', {});
  const names = (tools.tools || []).map((tool) => tool.name);
  const expected = [
    'list_domains',
    'list_projects',
    'list_active_tasks',
    'create_domain',
    'create_project',
    'create_task',
    'search_tasks',
    'update_task_status',
    'get_task_tree',
  ];
  const missing = expected.filter((name) => !names.includes(name));
  if (missing.length) {
    throw new Error(`outils absents : ${missing.join(', ')}`);
  }
  if (names.length !== expected.length) {
    throw new Error(`neuf outils attendus, reçus : ${names.join(', ')}`);
  }
  log('tools/list', names.join(', '));

  const domains = await callTool('list_domains');
  const domain = (domains.domains || [])[0];
  if (!domain) throw new Error('aucun domaine : créez-en un dans docdoc');
  log('list_domains', domain.slug);

  const projects = await callTool('list_projects', { domain: domain.slug });
  const project = (projects.projects || [])[0];
  if (!project) throw new Error('aucun projet dans ce domaine');
  log('list_projects', project.title);

  const title = `[smoke] ${new Date().toISOString()}`;
  const created = await callTool('create_task', {
    domain: domain.slug,
    project: project.id,
    title,
  });
  const taskId = created.task.id;
  log('create_task', taskId);

  const search = await callTool('search_tasks', { keywords: 'smoke', domain: domain.slug });
  if (!(search.matches || []).some((match) => match.id === taskId)) {
    throw new Error('la tâche créée est absente de la recherche');
  }
  log('search_tasks', search.count);

  await callTool('update_task_status', { task_id: taskId, status: 'in_progress' });
  const active = await callTool('list_active_tasks', { domain: domain.slug, rubrique: 'in_progress' });
  if (!(active.rubriques[0].tasks || []).some((task) => task.id === taskId)) {
    throw new Error('la tâche mise à jour est absente de « À faire »');
  }
  log('list_active_tasks', active.count);

  const tree = await callTool('get_task_tree', {
    domain: domain.slug,
    project: project.id,
    depth: 2,
  });
  log('get_task_tree', `${tree.node_count} nœud(s)`);

  await callTool('update_task_status', { task_id: taskId, status: 'done' });
  log('update_task_status', 'done');
  console.log(`\nOK — tâche ${taskId} laissée en « Terminé » ; la supprimer depuis l'interface.`);
}

main().catch((error) => {
  console.error(`✗ ${error.message}`);
  process.exit(1);
});
