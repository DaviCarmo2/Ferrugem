// Base dos testes no jogo: abre a build, manda comandos e junta as verificacoes.
// Por padrao roda sem janela nem placa de video. Quem clica em telas ou tira imagens pede `draws`,
// que desenha em uma textura, sem tomar o mouse, o teclado nem o foco de quem usa o computador.
// O jogo roda com os recursos da versao oficial preparada, que o native-build usou como base.
// O mundo fica em .runtime/ingame; nada fora do projeto e lido ou escrito.
import { spawnSync } from 'node:child_process';
import { cpSync, existsSync, mkdirSync, readdirSync, renameSync, rmSync, writeFileSync } from 'node:fs';
import { basename, dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '..', '..');
const suffix = process.platform === 'win32' ? '.exe' : '';

// Tamanho da janela que o jogo desenha com `--offscreen`.
const WINDOW = [1280, 720];
// Medidas da tela de lascamento, em src/knapping.rs.
const CELL = 16;
const GRID = [20, 12];
const SCREEN = [176, 186];

function fail(message) {
  console.error(message);
  process.exit(2);
}

/**
 * Joga `scenario` em um mundo novo e grava o relatorio. A pasta da build vem da linha de comando.
 * `platform` poe o jogador em um piso de pedra no alto; sem ele, o cenario comeca no terreno.
 */
export async function play(name, scenario, { draws = false, platform = true } = {}) {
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
  const builds = join(home, 'builds');
  const version = join(builds, basename(build));
  if (!existsSync(join(version, '.copiada'))) {
    // Copia a parte e so entao da o nome: outro roteiro pode estar copiando a mesma build.
    const copy = `${version}.${process.pid}`;
    cpSync(build, copy, { recursive: true });
    writeFileSync(join(copy, '.copiada'), '');
    try { renameSync(copy, version); } catch (error) {
      rmSync(copy, { recursive: true, force: true });
      if (!existsSync(join(version, '.copiada'))) throw error;
    }
    // Cada copia ocupa uns 400 MB, e a original fica na pasta do launcher: guarda so a atual. O
    // Windows nao renomeia uma pasta com o jogo aberto, e entao ela fica.
    for (const old of readdirSync(builds).filter((tag) => !tag.startsWith(basename(build)))) {
      try {
        const gone = join(builds, `${old.replace(/\.apagar$/, '')}.apagar`);
        if (!old.endsWith('.apagar')) renameSync(join(builds, old), gone);
        rmSync(gone, { recursive: true, force: true });
      } catch { /* Em uso. A proxima copia tenta de novo. */ }
    }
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
    const { pid } = call(['launch', '--game', client, draws ? '--offscreen' : '--headless', '--resources', resources,
      '--home', home, '--game-dir', home, '--world', world, ...extra]);
    running = true;
    call(['wait-ready', 200], { timeout: 210 });
    return pid;
  };

  const game = {
    call,
    /** Pasta para o que o teste gravar, como imagens. */
    home,
    stamp,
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
    /** Os espacos da barra e da mochila, nesta ordem. */
    slots() { const { hotbar, main } = call(['inventory']); return [...hotbar, ...main]; },
    /** Entrega `items`, pares [item, quantidade], e espera o cliente receber. */
    give(...items) {
      for (const [item, count] of items) call(['give', item, count]);
      game.wait(5);
    },
    /** Clica no bloco com `item` na mao. */
    click(pos, item) {
      if (item) call(['select', item]);
      call(['interact', ...pos, 'up']);
    },
    /** Clica no bloco agachado. As outras acoes soltam a tecla ao terminar, por isso e por clique. */
    sneak(pos, item, { face = 'up', ...options } = {}) {
      if (item) call(['select', item]);
      call(['key', 'shift', 'down']);
      game.wait(3);
      const reply = call(['interact', ...pos, face], options);
      call(['key', 'shift', 'up']);
      game.wait(3);
      return reply;
    },
    /** Usa o item da mao olhando para o ceu, para o clique nao acertar um bloco. */
    use(...extra) {
      call(['look', 0, -90]);
      call(['use-item', ...extra]);
      game.wait(5);
    },
    /** Roda `ticks` do mundo o mais rapido possivel e volta ao estado anterior (congelado ou nao). */
    sprint(ticks) {
      const chat = () => call(['messages', 100]).chat;
      const reports = (lines) => lines.filter((line) => line.includes('Sprint completed')).length;
      const before = reports(chat());
      // O normal e de 160 a 250 ticks por segundo, mas a maquina ocupada ja caiu para 45.
      const limit = Date.now() + 60_000 + ticks * 30;
      const started = game.command(`tick sprint ${ticks}t`).chat?.some((line) => line.includes('is sprinting'));
      // O jogo guarda 100 linhas. Quando as velhas caem, a conta para de subir, e vale a ordem: a
      // mais nova vem primeiro.
      const ended = (lines) => reports(lines) > before
        || (started && lines.findIndex((line) => /Sprint completed|is sprinting/.test(line)) === lines.findIndex((line) => line.includes('Sprint completed')));
      while (!ended(chat())) {
        if (Date.now() > limit) throw new Error(`sprint de ${ticks} ticks nao terminou`);
        game.wait(10);
      }
    },
    /** Espera `ready` ficar verdadeiro, por ate `ticks`. Devolve o ultimo valor dela. */
    until(ready, ticks = 60) {
      for (let waited = 0; waited < ticks; waited += 5) {
        const seen = ready();
        if (seen) return seen;
        game.wait(5);
      }
      return ready();
    },
    /** Quantos `item` existem no inventario e soltos por perto: quem esta encostado recolhe na hora. */
    owned(item) {
      const loose = call(['entities', 12, 'item']).entities.filter((entity) => entity.item?.item === item);
      return game.count(item) + loose.reduce((sum, entity) => sum + entity.item.count, 0);
    },
    /** Numero do primeiro espaco vazio da barra, para clicar de mao vazia. */
    emptySlot: () => call(['inventory']).hotbar.find((slot) => !slot.item).slot + 1,
    swapHands() { call(['key', 'f', 'tap']); game.wait(5); },
    /** Poe uma unidade do item em cada espaco da grade aberta, que comeca no 100. */
    fill(item, slots) {
      const from = game.slots().find((slot) => slot.item === item);
      if (!from) throw new Error(`${item} nao esta no inventario`);
      call(['click-slot', from.slot]);
      for (const slot of slots) call(['click-slot', 100 + slot, 'right']);
      call(['click-slot', from.slot]);
      game.wait(3);
    },
    /** Recolhe o resultado da grade aberta e fecha a tela. */
    craft() { call(['click-slot', 200, 'shift']); call(['close']); game.wait(5); },
    /** Clica em [x, y] da tela aberta, de tamanho `size`, que o jogo poe no meio da janela. */
    press(size, [x, y], button) {
      // A escala automatica da interface: a maior que deixa 320 x 240 na janela.
      const scale = Math.min(Math.floor(WINDOW[0] / 320), Math.floor(WINDOW[1] / 240));
      const [left, top] = WINDOW.map((length, axis) => Math.floor((length / scale - size[axis]) / 2));
      call(['click-at', left + x, top + y, ...(button ? [button] : [])]);
    },
    /** Clica nas celulas [coluna, linha] da tela de lascamento aberta. */
    carve(cells) {
      for (const [column, row] of cells) {
        game.press(SCREEN, [GRID[0] + (column + 0.5) * CELL, GRID[1] + (row + 0.5) * CELL]);
      }
      game.wait(5);
    },
    /** Lasca `item`, deixando so as celulas `X` de `rows`, e fecha a tela para receber a peca. */
    knap(item, rows) {
      call(['select', item]);
      game.use();
      game.carve(rows.flatMap((row, y) => [...row].flatMap((cell, x) => (cell === ' ' ? [[x, y]] : []))));
      call(['close']);
      game.wait(5);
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
    const [x, y, z] = call(['state']).player.position.map(Math.floor);
    let start = [x, y, z];
    if (platform) {
      // No alto, para o terreno gerado nao interferir. Larga o bastante para um item que salta de
      // um bloco quebrado nao rolar para fora.
      const floor = 200;
      game.command(`fill ${x - 5} ${floor} ${z - 5} ${x + 7} ${floor} ${z + 5} minecraft:stone`);
      call(['tp', x + 0.5, floor + 1, z + 0.5]);
      game.wait(20);
      start = [x + 2, floor + 1, z];
    }
    await scenario(game, start);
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
