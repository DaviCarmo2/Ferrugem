// Joga do graveto a picareta de cobre no terreno gerado, sem receber nenhum item nem bloco pronto.
// Uso: node tools/ingame/journey.mjs PASTA_DA_BUILD [--world NOME]
// PASTA_DA_BUILD e a que o native-build criou, com horizon-client, horizon-ctl e o mod.
// Os comandos so encurtam o caminho: levam o jogador ate o lugar, tiram os monstros e adiantam o
// relogio. Tudo o que ele usa foi quebrado, recolhido, fabricado ou queimado por ele.
import { join } from 'node:path';
import { play } from './harness.mjs';
import { veinsAround } from './vein-map.mjs';

const LOG = 'minecraft:spruce_log';
const STICK = 'minecraft:stick';
const COBBLE = 'minecraft:cobblestone';
const CHARCOAL = 'minecraft:charcoal';
const CLAY = 'minecraft:clay_ball';
const STRAW = 'frg:straw';
const DIRT = 'minecraft:dirt';
const COPPER = 'frg:small_native_copper';
const ROCK = 'frg:loose_rock';
const TWIG = 'frg:loose_stick';
const PILE = 'frg:log_pile';
const HEAP = 'frg:charcoal_pile';
const FIRESTARTER = 'frg:firestarter';
const RAW_VESSEL = 'frg:unfired_ceramic_vessel';
const RAW_MOLD = 'frg:unfired_ceramic_pickaxe_head_mold';
const VESSEL = 'frg:ceramic_vessel';
const MOLD = 'frg:ceramic_pickaxe_head_mold';
const HEAD = 'frg:copper_pickaxe_head';
const PICKAXE = 'frg:copper_pickaxe';
const STONE_TOOL = (tool) => `frg:stone_${tool}`;

// Regiao desta semente com tudo por perto, contada a partir do ponto de partida do mundo.
const REGION = 3 * 512;
/** A semente dos mundos de teste, em harness.mjs. */
const SEED = 7;
// O acampamento, contado do ponto de chegada na regiao: ha mata, argila e pedra em volta. Um lugar
// fixo, porque cada minerio novo na geracao do mundo muda onde nasce o cobre.
const CAMP = [-21, 64, -12];
// Numero que o jogo da ao resultado do lascamento.
const CARVED = 300;
// Fim do forno de cova e da carvoaria, em src/sim. Um vaso vazio perde 1 grau a cada 2,4 ticks e
// sai do forno com no maximo 1400: quando o carvao fica pronto, ele ja esfriou.
const FIRED = 8000;
const CHARRED = 18_000;
// Tres pilhas em linha, com 16, 16 e 8 toras: rendem de 10 a 17 carvoes.
const STACKS = [16, 16, 8];
// Lugares a tentar para ver o fundo de uma cova ou de uma forja: os cantos nao servem, e o topo
// das paredes vem depois deles.
const WALLED = 16;
/** Celulas a tirar, [coluna, linha]. */
const VESSEL_CUT = [[0, 0], [4, 0], [0, 4], [4, 4]];
const PICKAXE_CUT = [[1, 1], [2, 1], [3, 1], [0, 2], [4, 2]];
/** Na pedra, o que fica: `X`. */
const HEADS = {
  axe: [' X   ', 'XXXX ', 'XXXXX', 'XXXX ', ' X   '],
  hammer: ['XXXXX', 'XXXXX', '  X  ', '     ', '     '],
  knife: ['X    ', 'XX   ', 'XX   ', 'XX   ', 'XX   '],
};

const PASSABLE = /:(snow\[|short_grass|fern|small_native_copper|small_bismuthinite|small_sphalerite|small_hematite|small_limonite|small_magnetite|loose_rock|loose_stick)/;
const EARTH = /:(grass_block|dirt|podzol|coarse_dirt)\b/;
const STONE = /:(stone|granite|diorite|andesite)$/;
const LIQUID = /:(water|ice)\b/;
// Como o comando de quebrar conta o que esta na frente do bloco.
const COVER = /:(?:snow|\w+_leaves|fern|short_grass|grass_block|dirt) at \[(\S+), (\S+), (\S+)\] is in the way/;

const above = ([x, y, z], up = 1) => [x, y + up, z];
const below = ([x, y, z]) => [x, y - 1, z];
const sides = ([x, y, z]) => [[x + 1, y, z], [x - 1, y, z], [x, y, z + 1], [x, y, z - 1]];
const distance = (a, b) => a.reduce((sum, value, axis) => sum + (value - b[axis]) ** 2, 0);

await play('journey', (game, [startX, , startZ]) => {
  const { call, check, command, count, slots, sprint, fill, craft, use, swapHands } = game;
  const near = (block) => call(['find-block', block, 64]).nearest.map(({ pos }) => pos);
  const picture = (what) => call(['screenshot', join(game.home, `journey-${what}-${game.stamp}.png`)]);
  const player = () => call(['state']).player.position;

  /** Blocos em volta de `pos`. `at` le uma posicao, com texto vazio para o ar. */
  const survey = ([x, y, z], wide, down, up) => {
    const { blocks } = call(['blocks', x - wide, y - down, z - wide, x + wide, y + up, z + wide]);
    const known = new Map(blocks.map(([bx, by, bz, state]) => [`${bx} ${by} ${bz}`, state]));
    return { at: (pos) => known.get(pos.join(' ')) ?? '', all: blocks.map(([bx, by, bz]) => [bx, by, bz]) };
  };
  // A argila quase sempre esta no fundo da agua: para ela, o jogador mergulha.
  let diving = false;
  const passes = (state) => state === '' || PASSABLE.test(state) || (diving && /:water\b/.test(state));

  /** Tenta `act` de onde o jogador esta e de lugares firmes perto de `pos`, ate ela dar certo. */
  const reach = (pos, act = () => true, tries = 5) => {
    const here = distance(pos, player()) < 9 && act();
    if (here) return here;
    const { at } = survey(pos, 3, 6, 4);
    const [x, y, z] = pos;
    const spots = [];
    for (let dx = -2; dx <= 2; dx += 1) for (let dz = -2; dz <= 2; dz += 1) for (let dy = -5; dy <= 2; dy += 1) {
      const feet = [x + dx, y + dy, z + dz];
      const ground = at(below(feet));
      if ((dx || dz || dy < -1) && passes(at(feet)) && passes(at(above(feet))) && !passes(ground) && !/water|ice|leaves/.test(ground)) {
        spots.push(feet);
      }
    }
    spots.sort((a, b) => distance(a, pos) - distance(b, pos));
    for (const [sx, sy, sz] of spots.slice(0, tries)) {
      // O `tp` do controle anda pelo cliente, e no modo sobrevivencia o servidor o recusa as vezes.
      command(`tp @s ${sx + 0.5} ${sy} ${sz + 0.5}`);
      game.wait(3);
      const done = act();
      if (done) return done;
    }
    return undefined;
  };
  /** Poe o item na mao, tirando-o da mochila se nao estiver na barra. Sem item, esvazia a mao. */
  const hold = (item) => {
    const all = slots();
    const from = item ? all.find((slot) => slot.item === item) : all.find((slot) => !slot.item);
    if (!from) throw new Error(`${item ?? 'espaco vazio'} nao esta no inventario`);
    if (from.slot > 8) {
      call(['open-inventory']);
      game.wait(3);
      for (const slot of [from.slot, 8, from.slot]) call(['click-slot', slot]);
      call(['close']);
      game.wait(3);
    }
    call(['select', Math.min(from.slot, 8) + 1]);
  };
  /** Quebra o bloco. Se neve, folha ou terra tapar a vista, quebra antes o que tapa. */
  const dig = (pos, tool) => reach(pos, () => {
    hold(tool);
    const hit = (at) => call(['break', ...at], { allowError: true });
    let reply = hit(pos);
    for (let covers = 0; reply.error && covers < 3; covers += 1) {
      const cover = COVER.exec(reply.error);
      if (!cover || hit(cover.slice(1)).error) break;
      reply = hit(pos);
    }
    return !reply.error && reply;
  });
  /** Blocos do acampamento que satisfazem `fits`, do mais perto ao mais longe do jogador. */
  const around = (fits) => () => {
    const { at, all } = survey(camp, 15, 6, 14);
    const from = player();
    return all.filter((pos) => fits(pos, at)).sort((a, b) => distance(a, from) - distance(b, from));
  };
  /** Quebra o que `find` achar com `tool` ate ter `amount` de `item`. Recolhe antes de mudar de lugar. */
  const gather = (find, item, amount, tool) => {
    const failed = new Set();
    let loose = 0;
    while (count(item) < amount) {
      const pos = find().find((at) => !failed.has(at.join(' ')));
      if (loose && (!pos || count(item) + loose >= amount || distance(pos, player()) > 25)) {
        call(['collect', 8], { allowError: true });
        loose = 0;
      } else if (!pos) break;
      else {
        const dug = dig(pos, tool);
        if (dug) loose += dug.items_left_on_ground ?? 0;
        else failed.add(pos.join(' '));
      }
    }
    return count(item);
  };
  /** Monta uma receita na grade da mochila: pares [item, espacos]. */
  const make = (...parts) => {
    call(['open-inventory']);
    game.wait(5);
    for (const [item, grid] of parts) fill(item, grid);
    craft();
  };
  /**
   * Clica em cima de `pos` com cada item, pares [item, vezes]. Sem item, com a mao vazia.
   * Muda de lugar quando nao ve o bloco. Devolve falso se nao o ve de lugar nenhum.
   */
  const put = (pos, ...items) => items.every(([item, times]) => {
    for (let i = 0; i < times; i += 1) {
      // Escolhe o item a cada clique: a pilha da mao pode acabar, e a mao vazia tira em vez de por.
      const clicked = reach(pos, () => { hold(item); return !call(['interact', ...pos, 'up'], { allowError: true }).error; }, WALLED);
      if (!clicked) return false;
      game.wait(3);
    }
    return true;
  });
  /** Esfrega os gravetos ate o fim, olhando para o bloco, de um lugar de onde se veja `pos`. */
  const kindle = (pos, isLit) => reach(pos, () => {
    hold(FIRESTARTER);
    if (call(['look-at-block', ...pos], { allowError: true }).error) return false;
    call(['use-item', '--hold', 4]);
    game.wait(5);
    return isLit();
  }, WALLED);
  const place = (pos, item) => {
    if (survey(pos, 0, 0, 0).at(pos)) dig(pos);
    const placed = reach(pos, () => { hold(item); return !call(['place', ...pos], { allowError: true }).error; });
    if (!placed) throw new Error(`${item} nao coube em ${pos.join(' ')}`);
  };
  /** Chao perto do acampamento que satisfaz `fits`, do mais perto ao mais longe. */
  const site = (center, fits) => {
    const { at, all } = survey(center, 12, 4, 18);
    const open = (pos) => passes(at(above(pos))) && Array.from({ length: 12 }, (_, up) => at(above(pos, up + 2))).every((state) => state === '');
    return all.filter((pos) => open(pos) && fits(pos, at)).sort((a, b) => distance(a, center) - distance(b, center));
  };
  /** Lasca uma peca de argila e a recolhe. */
  const mould = (cells) => {
    hold(CLAY);
    use();
    game.carve(cells);
    game.until(() => call(['screen']).slots?.find(({ slot }) => slot === CARVED)?.item);
    call(['click-slot', CARVED]);
    // Entregue a peca, o servidor fecha a tela.
    game.until(() => call(['screen'], { allowError: true })?.screen !== 'container', 200);
  };
  /** Leva para longe, sobre um bloco solto, e espera o lugar carregar: `reach` so ve o que esta perto. */
  const travel = ([x, y, z]) => {
    command(`tp @s ${x + 0.5} ${y} ${z + 0.5}`);
    game.wait(100);
  };
  const is = (pos, block) => game.block(pos).includes(block);

  let camp;
  command('difficulty peaceful');
  command('weather clear');
  // Tempo para cada regiao ser gerada em volta do jogador.
  call(['tp', startX + REGION, 200, startZ]);
  game.wait(100);
  camp = [startX + REGION + CAMP[0], CAMP[1], startZ + CAMP[2]];
  reach(camp);
  command('gamemode survival');
  game.wait(5);
  check('comeca sem nenhum item', Object.keys(call(['inventory']).counts).length === 0);

  // -- graveto e pedra
  // Dois no acendedor, quatro nos cabos de pedra e um na picareta de cobre.
  gather(() => near(TWIG), STICK, 7);
  check('recolhe 7 gravetos do chao', count(STICK) >= 7, count(STICK));
  gather(() => near(ROCK), ROCK, 5);
  check('recolhe 5 pedras do chao', count(ROCK) >= 5, count(ROCK));
  make([STICK, [1, 2]]);
  // A pedra so abre a tela com o clique no ar: com folhas ao alcance, ela tenta virar bloco.
  reach(camp);
  const [[cx, cy, cz]] = site(camp, (pos, at) => EARTH.test(at(pos)));
  command(`tp @s ${cx + 0.5} ${cy + 1} ${cz + 0.5}`);
  game.wait(5);
  // Um machado dura 48 golpes, e as folhas no caminho tambem gastam: dois.
  for (const tool of ['axe', 'axe', 'hammer', 'knife']) {
    game.knap(ROCK, HEADS[tool]);
    make([`${STONE_TOOL(tool)}_head`, [0]], [STICK, [3]]);
  }
  check('lasca e monta dois machados, martelo e faca de pedra, e o acendedor',
    count(STONE_TOOL('axe')) === 2 && [STONE_TOOL('hammer'), STONE_TOOL('knife'), FIRESTARTER].every((item) => count(item) === 1),
    call(['inventory']).counts);

  // -- madeira e pedregulho
  const dry = (pos, at) => ![above(pos), ...sides(pos)].some((side) => LIQUID.test(at(side)));
  const trunks = around((pos, at) => at(pos).startsWith(LOG));
  const wood = 8 + STACKS.reduce((sum, logs) => sum + logs, 0);
  gather(trunks, LOG, wood, STONE_TOOL('axe'));
  check(`junta ${wood} toras com os machados de pedra`, count(LOG) >= wood, { toras: count(LOG), machados: count(STONE_TOOL('axe')) });
  const exposed = around((pos, at) => STONE.test(at(pos)) && passes(at(above(pos))) && dry(pos, at));
  gather(exposed, COBBLE, 5, STONE_TOOL('hammer'));
  check('o martelo junta 5 pedregulhos', count(COBBLE) >= 5, count(COBBLE));

  // -- argila e palha
  gather(around((pos, at) => at(pos) === 'minecraft:clay' && dry(pos, at)), CLAY, 10);
  if (count(CLAY) < 10) {
    diving = true;
    gather(() => near('minecraft:clay'), CLAY, 10);
    diving = false;
    reach(camp);
  }
  check('junta 10 bolas de argila', count(CLAY) >= 10, count(CLAY));
  gather(() => near('minecraft:short_grass'), STRAW, 8, STONE_TOOL('knife'));
  check('corta capim ate ter 8 palhas', count(STRAW) >= 8, count(STRAW));
  // O capim pode ter levado o jogador para longe. Se faltar cobre no acampamento, procura as
  // pedrinhas em cima dos veios, onde a conta diz que nascem, a comecar pelos do ponto de partida do
  // mundo, que fica em terra. Debaixo da agua elas nao nascem.
  reach(camp);
  game.until(() => near(COPPER).length > 0, 200);
  gather(() => near(COPPER), COPPER, 9);
  const veins = veinsAround(SEED, 'surface_native_copper', Math.floor(startX / 16), Math.floor(startZ / 16), 24);
  let [visited, wet] = [0, 0];
  for (const { center: [vx, , vz] } of veins.slice(0, 30)) {
    if (count(COPPER) >= 9) break;
    visited += 1;
    // No alto ate o lugar carregar, sem cair, e depois no chao dele.
    command('gamemode spectator');
    travel([vx, 160, vz]);
    command(`execute positioned ${vx} 0 ${vz} positioned over motion_blocking_no_leaves run tp @s ~0.5 ~ ~0.5`);
    game.wait(5);
    if (LIQUID.test(game.block(below(player().map(Math.floor))))) { wet += 1; continue; }
    command('gamemode survival');
    game.wait(20);
    gather(() => near(COPPER), COPPER, 9);
  }
  command('gamemode survival');
  if (visited) travel(camp);
  check('recolhe 9 pedacos de cobre do chao, em cima dos veios', count(COPPER) >= 9, { cobre: count(COPPER), veios: visited, naAgua: wet });

  // Dali em diante so importa o acampamento: menos mundo carregado, relogio mais rapido. Volta
  // antes de reduzir, senao o cliente esquece os blocos de la.
  reach(camp);
  call(['render-distance', 4]);

  // -- carvoaria: uma vala de tres blocos na terra, com terra por cima
  const earthy = (at) => (pos) => EARTH.test(at(pos));
  const trench = ([x, y, z]) => STACKS.map((_, i) => [x + i, y, z]);
  const [first] = site(camp, (pos, at) => {
    const pits = trench(pos);
    const walls = pits.flatMap((pit) => [below(pit), ...sides(pit)]);
    return [...pits, ...walls].every(earthy(at)) && pits.every((pit) => passes(at(above(pit))));
  });
  if (!first) throw new Error('sem lugar para a carvoaria');
  const pits = trench(first);
  for (const pit of pits) {
    if (survey(above(pit), 0, 0, 0).at(above(pit))) dig(above(pit));
    dig(pit);
  }
  call(['collect', 8], { allowError: true });
  for (const [i, pit] of pits.entries()) {
    const start = count(LOG);
    reach(pit, () => {
      hold(LOG);
      game.sneak(below(pit), undefined, { allowError: true });
      return is(pit, PILE);
    });
    put(pit, [LOG, STACKS[i] - 1]);
    if (start - count(LOG) !== STACKS[i]) throw new Error(`a pilha ${i} levou ${start - count(LOG)} toras`);
  }
  // So a pilha segura a terra de cima, e ela usa o clique comum: o jogador se agacha. Com fogo em
  // cima, o clique acerta o fogo, e a terra entra no lugar dele.
  const cover = (pit) => {
    reach(pit, () => [pit, above(pit)].some((at) => {
      hold(DIRT);
      game.sneak(at, undefined, { allowError: true });
      return is(above(pit), DIRT);
    }));
    if (!is(above(pit), DIRT)) throw new Error(`a pilha em ${pit.join(' ')} ficou sem tampa`);
  };
  pits.slice(1).forEach(cover);
  kindle(pits[0], () => is(pits[0], 'stage=lit'));
  check('o acendedor acende a primeira pilha', is(pits[0], 'stage=lit'), game.block(pits[0]).slice(0, 160));
  // O fogo sai por cima, e a terra toma o lugar dele. Destampada, a pilha pode se perder a qualquer
  // tick; o teste nao mede sorte, entao o relogio do mundo para enquanto o jogador tampa.
  command('tick freeze');
  cover(pits[0]);
  command('tick unfreeze');
  game.wait(80);
  check('o fogo passa para as pilhas cobertas', pits.every((pit) => is(pit, 'stage=lit')));
  picture('log-pile');

  // -- ceramica
  mould(VESSEL_CUT);
  mould(PICKAXE_CUT);
  check('lasca o vaso e o molde de picareta', count(RAW_VESSEL) === 1 && count(RAW_MOLD) === 1, call(['inventory']).counts);
  const [kiln] = site(camp, (pos, at) => [pos, below(pos), ...sides(pos)].every((side) => EARTH.test(at(side)))
    && pits.every((pit) => distance(pos, pit) > 9));
  if (survey(above(kiln), 0, 0, 0).at(above(kiln))) dig(above(kiln));
  dig(kiln);
  put(below(kiln), [RAW_VESSEL, 1]);
  put(kiln, [RAW_MOLD, 1], [STRAW, 8], [LOG, 8]);
  kindle(kiln, () => is(kiln, 'stage=lit'));
  check('o acendedor acende o forno em uma cova na terra', is(kiln, 'stage=lit'), game.block(kiln).slice(0, 160));
  picture('kiln');
  sprint(FIRED + 10);
  put(kiln, [undefined, 2]);
  check('o forno entrega o vaso e o molde', count(VESSEL) === 1 && count(MOLD) === 1, call(['inventory']).counts);
  hold(COPPER);
  swapHands();
  hold(VESSEL);
  use();
  check('o vaso ainda quente do forno nao aceita minerio', !!game.message(/too hot/) && count(COPPER) === 9, count(COPPER));
  sprint(CHARRED - FIRED);
  check('as pilhas viram carvao', pits.every((pit) => is(pit, HEAP)), pits.map((pit) => /layers\\?"?\s*[:=]\s*\\?"?(\d)/.exec(game.block(pit))?.[1] ?? 0));
  hold(VESSEL);
  use();
  check('o vaso frio guarda o cobre', !!game.message(/Vessel: 0 °C, 9 items/), game.message(/Vessel: .*/)?.[0]);

  // -- forja
  for (const pit of pits) {
    dig(above(pit));
    if (is(pit, HEAP)) dig(pit);
  }
  call(['collect', 8], { allowError: true });
  game.wait(5);
  const charcoal = count(CHARCOAL);
  check('40 toras rendem de 10 a 17 carvoes', charcoal >= 10 && charcoal <= 17, charcoal);
  // Piso de pedregulho no lugar da terra e quatro paredes em volta, a ceu aberto.
  const [floor] = site(camp, (pos, at) => EARTH.test(at(pos)) && sides(pos).every((side) => EARTH.test(at(side)) && passes(at(above(side))))
    && [...pits, kiln].every((other) => distance(pos, other) > 9));
  const forge = above(floor);
  // Cava de cima: de dentro da cova da carvoaria, ele tiraria a terra que segura a parede.
  const [stand] = sides(forge);
  command(`tp @s ${stand[0] + 0.5} ${stand[1]} ${stand[2] + 0.5}`);
  game.wait(5);
  if (survey(forge, 0, 0, 0).at(forge)) dig(forge);
  dig(floor);
  for (const at of [floor, ...sides(forge)]) place(at, COBBLE);
  put(floor, [CHARCOAL, 1]);
  put(forge, [CHARCOAL, 6]);
  kindle(forge, () => game.isLit(forge));
  check('sete carvoes entre pedregulhos viram forja acesa', is(forge, 'frg:charcoal_forge') && game.isLit(forge), game.block(forge).slice(0, 160));
  put(forge, [VESSEL, 1], [CHARCOAL, 3]);
  check('o vaso entra na forja com 3 carvoes', count(VESSEL) === 0 && count(CHARCOAL) === charcoal - 10, call(['inventory']).counts);
  picture('forge');
  // Derrete no tick 4722 e segue esquentando, para dar tempo de verter.
  sprint(5100);
  hold(MOLD);
  swapHands();
  put(forge, [undefined, 1]);
  hold(VESSEL);
  use('--hold', 8);
  const poured = /Metal:(\d+)/.exec(call(['inventory']).offhand?.components)?.[1];
  check('o cobre enche o molde da picareta', poured === '144', poured);
  swapHands();
  // O metal precisa endurecer antes de sair.
  sprint(1200);
  use();
  check('o molde entrega a cabeca', count(HEAD) === 1, call(['inventory']).counts);

  // -- ferramenta
  make([HEAD, [0]], [STICK, [3]]);
  check('cabeca e graveto viram a picareta de cobre', count(PICKAXE) === 1 && count(HEAD) === 0, call(['inventory']).counts);
  // Uma parede da forja: pedra limpa e a vista, entao um golpe so.
  const cobble = game.owned(COBBLE);
  dig(sides(forge)[0], PICKAXE);
  // Recolhido ou no chao: a coleta as vezes para a menos de um bloco do item.
  game.until(() => game.owned(COBBLE) === cobble + 1);
  const uses = () => slots().find((slot) => slot.item === PICKAXE)?.durability_left;
  check('a picareta quebra pedra e gasta 1 dos 660 usos', game.owned(COBBLE) === cobble + 1 && uses() === 659, { usos: uses(), pedras: game.owned(COBBLE) - cobble });
  picture('pickaxe');
  game.reopen();
  check('a picareta continua com o jogador depois de reabrir o mundo', uses() === 659, { usos: uses() });
}, { draws: true, platform: false });
