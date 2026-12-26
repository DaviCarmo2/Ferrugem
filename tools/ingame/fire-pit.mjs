// Joga com a fogueira no jogo de verdade, sem janela, e confere o que acontece.
// Uso: node tools/ingame/fire-pit.mjs PASTA_DA_BUILD [--world NOME]
// PASTA_DA_BUILD e a que o native-build criou, com horizon-client, horizon-ctl e o mod.
// Os recursos vem da versao oficial preparada, que o native-build usou como base.
// O mundo fica em .runtime/ingame; nada fora do projeto e lido ou escrito.
import { spawnSync } from 'node:child_process';
import { cpSync, existsSync, mkdirSync, readdirSync, writeFileSync } from 'node:fs';
import { basename, dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '..', '..');
const args = process.argv.slice(2);
const build = args[0] && resolve(args[0]);
const worldAt = args.indexOf('--world');
const stamp = new Date().toISOString().replace(/\D/g, '').slice(2, 14);
const world = worldAt >= 0 ? args[worldAt + 1] : `fogueira-${stamp}`;
const suffix = process.platform === 'win32' ? '.exe' : '';
if (!build || !['horizon-client', 'horizon-ctl'].every((name) => existsSync(join(build, name + suffix)))) {
  console.error('Informe a pasta da build, com horizon-client e horizon-ctl.');
  process.exit(2);
}

const versions = join(root, '.runtime', 'launcher', 'versions');
const resources = readdirSync(versions)
  .map((tag) => join(versions, tag, '.local', 'horizon-client', '26.4.1'))
  .find((dir) => existsSync(join(dir, 'horizon-resources.json')));
if (!resources) {
  console.error('Recursos do jogo nao preparados em .runtime/launcher.');
  process.exit(2);
}

const home = join(root, '.runtime', 'ingame');
mkdirSync(home, { recursive: true });
// Dentro da pasta do launcher o jogo so abre pelo botao Play, que registra os arquivos em uso.
// Fora dela e uma execucao de desenvolvimento, sem registro: por isso a build e copiada.
const version = join(home, 'builds', basename(build));
if (!existsSync(join(version, '.copiada'))) {
  cpSync(build, version, { recursive: true });
  writeFileSync(join(version, '.copiada'), '');
}
const client = join(version, `horizon-client${suffix}`);
const ctl = join(version, `horizon-ctl${suffix}`);
const socket = join(home, `${stamp}.sock`);
const env = {
  ...process.env,
  HORIZON_HOME: home,
  HORIZON_LAUNCHER_HOME: join(root, '.runtime', 'launcher'),
};
const trace = [];

function call(command, { allowError = false, timeout = 60 } = {}) {
  const run = spawnSync(ctl, ['--socket', socket, '--timeout', String(timeout), ...command.map(String)], {
    env, cwd: home, encoding: 'utf8', timeout: (timeout + 330) * 1000,
  });
  let reply;
  try { reply = JSON.parse(run.stdout); } catch { reply = { error: (run.stdout + run.stderr).trim() || String(run.error) }; }
  trace.push({ command: command.join(' '), status: run.status, reply });
  if (!allowError && (run.status !== 0 || reply.error)) {
    throw new Error(`horizon-ctl ${command.join(' ')}: ${JSON.stringify(reply).slice(0, 900)}`);
  }
  return reply;
}

const results = [];
function check(name, ok, seen) {
  results.push({ name, ok, seen });
  console.log(`${ok ? 'ok   ' : 'FALHA'} ${name}${seen === undefined ? '' : `  [${typeof seen === 'string' ? seen : JSON.stringify(seen)}]`}`);
}

const blockAt = (pos) => call(['block', ...pos]);
const isLit = (reply) => /lit\\?"?\s*[:=]\s*\\?"?true/.test(JSON.stringify(reply));
const lastStatus = () => {
  const reply = call(['messages', 20]);
  if (reply.order !== 'newest first') throw new Error(`ordem de mensagens inesperada: ${reply.order}`);
  const last = /Fire Pit: (\d+) °C, (\d+) logs, (lit|unlit)/.exec(reply.chat.join('\n'));
  return last && { temperature: Number(last[1]), logs: Number(last[2]), flame: last[3] };
};
const click = (pos, item) => {
  if (item) call(['select', item]);
  call(['interact', ...pos, 'up']);
  const { ticks } = call(['state']);
  call(['wait', 5]);
  const status = lastStatus();
  return status && { ...status, ticks };
};
const countOf = (item) => {
  const reply = call(['inventory']);
  const counts = reply.counts ?? reply.items ?? {};
  if (counts && !Array.isArray(counts) && item in counts) return counts[item];
  let total = 0;
  (function walk(value) {
    if (Array.isArray(value)) value.forEach(walk);
    else if (value && typeof value === 'object') {
      if (value.item === item && 'slot' in value) total += value.count ?? 1;
      Object.values(value).forEach(walk);
    }
  })(reply);
  return total;
};
const launch = (extra = []) => {
  const reply = call(['launch', '--game', client, '--headless', '--resources', resources,
    '--home', home, '--game-dir', home, '--world', world, ...extra]);
  call(['wait-ready', 200], { timeout: 210 });
  return reply;
};

let running = false;
let failure;
let pos;
try {
  const started = launch(['--creative', '--seed', '7']);
  running = true;
  console.log(`jogo pid ${started.pid}, mundo ${world}`);
  // Plataforma propria no alto, para o terreno gerado nao interferir.
  const [x, , z] = call(['state']).player.position.map(Math.floor);
  const floor = 200;
  for (let dx = -2; dx <= 3; dx += 1) {
    for (let dz = -2; dz <= 2; dz += 1) call(['setblock', x + dx, floor, z + dz, 'minecraft:stone', '--confirm']);
  }
  call(['tp', x + 0.5, floor + 1, z + 0.5]);
  call(['wait', 20]);
  pos = [x + 2, floor + 1, z];
  for (const [item, count] of [['tfg:fire_pit', 1], ['minecraft:oak_log', 8], ['minecraft:flint_and_steel', 1]]) {
    call(['give', item, count]);
  }
  call(['command', 'gamemode survival']);
  call(['wait', 5]);

  call(['place', ...pos, '--item', 'tfg:fire_pit']);
  let block = blockAt(pos);
  check('colocar o bloco tfg:fire_pit', JSON.stringify(block).includes('tfg:fire_pit'), block);
  check('nasce apagada', !isLit(block));

  click(pos, 'minecraft:flint_and_steel');
  check('sem combustivel nao acende', !isLit(blockAt(pos)));

  const logsBefore = countOf('minecraft:oak_log');
  let seen;
  for (let i = 0; i < 3; i += 1) seen = click(pos, 'minecraft:oak_log');
  check('guarda 3 toras', seen?.logs === 3, seen);
  check('consome as toras no modo sobrevivencia', logsBefore - countOf('minecraft:oak_log') === 3, `${logsBefore} -> ${countOf('minecraft:oak_log')}`);

  seen = click(pos, 'minecraft:flint_and_steel');
  block = blockAt(pos);
  check('acende com isqueiro', seen?.flame === 'lit' && isLit(block), { seen, block });

  const wear = () => call(['inventory']).hotbar.find((slot) => slot.item === 'minecraft:flint_and_steel')?.durability_left;
  const once = wear();
  check('acender gasta 1 de durabilidade', once === 63, once);

  call(['wait', 60]);
  const early = click(pos, 'minecraft:flint_and_steel');
  call(['wait', 100]);
  const later = click(pos, 'minecraft:flint_and_steel');
  check('esquenta com o tempo', later?.temperature > early?.temperature, { early, later });
  check('isqueiro em fogueira acesa nao gasta', wear() === once, wear());
  const degrees = later?.temperature - early?.temperature;
  const ticks = later?.ticks - early?.ticks;
  check('aquece 1 grau por tick', ticks >= 100 && Math.abs(degrees - ticks) <= 5, `${degrees} graus em ${ticks} ticks`);

  call(['save']);
  call(['quit'], { allowError: true });
  running = false;
  spawnSync(process.execPath, ['-e', 'setTimeout(()=>{},4000)']);

  launch();
  running = true;
  call(['wait', 20]);
  block = blockAt(pos);
  check('continua acesa depois de reabrir o mundo', isLit(block), block);
  const back = click(pos, 'minecraft:flint_and_steel');
  check('temperatura e toras persistem', back?.temperature >= later?.temperature && back?.logs === later?.logs, { antes: later, depois: back });

  const logs = countOf('minecraft:oak_log');
  call(['command', `setblock ${pos.join(' ')} minecraft:air destroy`]);
  call(['wait', 10]);
  call(['collect', 6], { allowError: true });
  call(['wait', 20]);
  check('quebrar devolve as toras nao queimadas', countOf('minecraft:oak_log') - logs === back?.logs, `${logs} -> ${countOf('minecraft:oak_log')}`);
} catch (error) {
  failure = error;
  console.error(`INTERROMPIDO: ${error.message}`);
} finally {
  if (running) call(['quit'], { allowError: true });
  const report = join(home, `fire-pit-${stamp}.json`);
  writeFileSync(report, JSON.stringify({ version, world, pos, results, failure: failure?.message, trace }, null, 2));
  const passed = results.filter((r) => r.ok).length;
  console.log(`${passed}/${results.length} verificacoes passaram${failure ? ', teste interrompido' : ''}. Relatorio: ${report}`);
  process.exitCode = failure || passed !== results.length || !passed ? 1 : 0;
}
