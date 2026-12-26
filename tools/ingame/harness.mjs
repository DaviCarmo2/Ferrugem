// Base dos testes no jogo: abre a build sem janela, manda comandos e junta as verificacoes.
// O jogo roda com os recursos da versao oficial preparada, que o native-build usou como base.
// O mundo fica em .runtime/ingame; nada fora do projeto e lido ou escrito.
import { spawnSync } from 'node:child_process';
import { cpSync, existsSync, mkdirSync, readdirSync, writeFileSync } from 'node:fs';
import { basename, dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '..', '..');
const suffix = process.platform === 'win32' ? '.exe' : '';

function fail(message) {
  console.error(message);
  process.exit(2);
}

/** Joga `scenario` em um mundo novo e grava o relatorio. A pasta da build vem da linha de comando. */
export async function play(name, scenario) {
  const args = process.argv.slice(2);
  const build = args[0] && resolve(args[0]);
  if (!build || !['horizon-client', 'horizon-ctl'].every((file) => existsSync(join(build, file + suffix)))) {
    fail('Informe a pasta da build, com horizon-client e horizon-ctl.');
  }
  const stamp = new Date().toISOString().replace(/\D/g, '').slice(2, 14);
  const worldAt = args.indexOf('--world');
  const world = worldAt >= 0 ? args[worldAt + 1] : `${name}-${stamp}`;

  const versions = join(root, '.runtime', 'launcher', 'versions');
  const resources = readdirSync(versions)
    .map((tag) => join(versions, tag, '.local', 'horizon-client', '26.4.1'))
    .find((dir) => existsSync(join(dir, 'horizon-resources.json')));
  if (!resources) fail('Recursos do jogo nao preparados em .runtime/launcher.');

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
  const socket = join(home, `${name}-${stamp}.sock`);
  const env = { ...process.env, HORIZON_HOME: home, HORIZON_LAUNCHER_HOME: join(root, '.runtime', 'launcher') };

  const trace = [];
  const results = [];
  let running = false;

  const call = (command, { allowError = false, timeout = 60 } = {}) => {
    const start = Date.now();
    const run = spawnSync(ctl, ['--socket', socket, '--timeout', String(timeout), ...command.map(String)], {
      env, cwd: home, encoding: 'utf8', timeout: (timeout + 330) * 1000,
    });
    let reply;
    try { reply = JSON.parse(run.stdout); } catch { reply = { error: (run.stdout + run.stderr).trim() || String(run.error) }; }
    trace.push({ command: command.join(' '), ms: Date.now() - start, status: run.status, reply });
    if (!allowError && (run.status !== 0 || reply.error)) {
      throw new Error(`horizon-ctl ${command.join(' ')}: ${JSON.stringify(reply).slice(0, 900)}`);
    }
    return reply;
  };
  const launch = (extra = []) => {
    const { pid } = call(['launch', '--game', client, '--headless', '--resources', resources,
      '--home', home, '--game-dir', home, '--world', world, ...extra]);
    running = true;
    call(['wait-ready', 200], { timeout: 210 });
    return pid;
  };

  const game = {
    call,
    check(title, ok, seen) {
      results.push({ name: title, ok, seen });
      console.log(`${ok ? 'ok   ' : 'FALHA'} ${title}${seen === undefined ? '' : `  [${typeof seen === 'string' ? seen : JSON.stringify(seen)}]`}`);
    },
    command: (line) => call(['command', line]),
    wait: (ticks) => call(['wait', ticks]),
    ticks: () => call(['state']).ticks,
    block: (pos) => JSON.stringify(call(['block', ...pos])),
    isLit: (pos) => /lit\\?"?\s*[:=]\s*\\?"?true/.test(game.block(pos)),
    count: (item) => call(['inventory']).counts?.[item] ?? 0,
    /** Clica no bloco com `item` na mao. */
    click(pos, item) {
      if (item) call(['select', item]);
      call(['interact', ...pos, 'up']);
    },
    /** Mensagem mais recente que casa com `pattern`. */
    message(pattern) {
      const reply = call(['messages', 20]);
      if (reply.order !== 'newest first') throw new Error(`ordem de mensagens inesperada: ${reply.order}`);
      return reply.chat.map((line) => pattern.exec(line)).find(Boolean);
    },
    /** Salva, fecha e abre de novo o mesmo mundo. */
    reopen() {
      call(['save']);
      call(['quit'], { allowError: true });
      running = false;
      spawnSync(process.execPath, ['-e', 'setTimeout(()=>{},4000)']);
      launch();
      game.wait(20);
    },
  };

  let failure;
  try {
    console.log(`jogo pid ${launch(['--creative', '--seed', '7'])}, mundo ${world}`);
    // Plataforma propria no alto, para o terreno gerado nao interferir.
    const [x, , z] = call(['state']).player.position.map(Math.floor);
    const floor = 200;
    game.command(`fill ${x - 2} ${floor} ${z - 2} ${x + 3} ${floor} ${z + 2} minecraft:stone`);
    call(['tp', x + 0.5, floor + 1, z + 0.5]);
    game.wait(20);
    await scenario(game, [x + 2, floor + 1, z]);
  } catch (error) {
    failure = error;
    console.error(`INTERROMPIDO: ${error.message}`);
  } finally {
    if (running) call(['quit'], { allowError: true });
    const report = join(home, `${name}-${stamp}.json`);
    writeFileSync(report, JSON.stringify({ version, world, results, failure: failure?.message, trace }, null, 2));
    const passed = results.filter((result) => result.ok).length;
    console.log(`${passed}/${results.length} verificacoes passaram${failure ? ', teste interrompido' : ''}. Relatorio: ${report}`);
    process.exitCode = failure || passed !== results.length || !passed ? 1 : 0;
  }
}
