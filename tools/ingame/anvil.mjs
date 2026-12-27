// Solda e forja cobre nas bigornas do jogo de verdade, clicando na tela, e grava imagens dela.
// Uso: node tools/ingame/anvil.mjs PASTA_DA_BUILD [--world NOME]
// PASTA_DA_BUILD e a que o native-build criou, com horizon-client, horizon-ctl e o mod.
import { join } from 'node:path';
import { play } from './harness.mjs';

const HAMMER = 'tfg:stone_hammer';
const FLUX = 'tfg:flux';
const INGOT = 'minecraft:copper_ingot';
const DOUBLE = 'tfg:copper_double_ingot';
const PLATE = 'tfg:copper_plate';
const HEAD = 'tfg:copper_pickaxe_head';
const PICKAXE = 'tfg:copper_pickaxe';
const STICK = 'minecraft:stick';
const HAMMER_USES = 48;

// Medidas da tela, em src/anvil.rs, e o numero que o jogo da ao primeiro espaco de um menu.
const SCREEN = [176, 207];
const [MAIN, SECOND, HAMMER_SLOT, FLUX_SLOT] = [300, 301, 302, 303];
const cell = (index) => [61 + 18 * (index % 4), 58 + 18 * Math.floor(index / 4)];
const PLAN = [30, 54];
const WELD = [146, 54];
/** Trabalho e celula de cada golpe. */
const STEPS = {
  hitLight: [-3, 0], hitMedium: [-6, 1], punch: [2, 2], bend: [7, 3],
  hitHard: [-9, 4], draw: [-15, 5], upset: [13, 6], shrink: [16, 7],
};
// Alvos da semente 7, calculados fora do mod com o sorteio do jogo base.
const TARGETS = { plate: 79, pickaxe: 105 };

/** Menor sequencia de golpes ate `target` que termina em um dos `endings`, sem sair da barra. */
function solve(target, endings) {
  const plans = endings.flatMap((ending) => {
    const goal = target - ending.reduce((sum, name) => sum + STEPS[name][0], 0);
    const from = new Map([[0, []]]);
    for (const [work, path] of from) {
      if (work === goal) return [[...path, ...ending]];
      for (const [name, [change]] of Object.entries(STEPS)) {
        const next = work + change;
        if (next >= 0 && next <= 150 && !from.has(next)) from.set(next, [...path, name]);
      }
    }
    return [];
  });
  const stays = plans.filter((plan) => {
    let work = 0;
    return plan.every((name) => { work += STEPS[name][0]; return work >= 0 && work <= 150; });
  });
  return stays.sort((a, b) => a.length - b.length)[0];
}

await play('anvil', (game, pos) => {
  const { call, check, command, wait } = game;
  const [x, y, z] = pos;
  const set = (block) => { command(`setblock ${pos.join(' ')} ${block}`); wait(3); };
  const screen = () => call(['screen']).slots ?? [];
  const slot = (number) => screen().find((seen) => seen.slot === number);
  const picture = (what) => call(['screenshot', join(game.home, `anvil-${what}-${game.stamp}.png`)]);
  const press = (at) => { game.press(SCREEN, at); wait(4); };
  const close = () => { call(['close']); wait(5); };
  /** O aviso que a tela mostra agora, lido do bloco. */
  const notice = () => {
    command(`data get block ${pos.join(' ')} Notice`);
    wait(2);
    return game.message(/block data: "(\w+)"/)?.[1];
  };
  const stackOf = (item) => game.slots().find((seen) => seen.item === item);
  const temperature = (stack) => Number(/Temperature:(\d+)L/.exec(stack?.components)?.[1] ?? 0) / 1e6;
  /** Leva o item do inventario para o espaco da bigorna aberta. */
  const put = (item, to) => {
    call(['click-slot', stackOf(item).slot]);
    call(['click-slot', to]);
    // O que nao coube volta para onde estava.
    if (call(['menu']).carried?.item) call(['click-slot', stackOf(item)?.slot ?? game.slots().find((seen) => !seen.item).slot]);
    wait(4);
  };
  const take = (from) => { call(['click-slot', from, 'shift']); wait(5); };
  const strike = (names) => { for (const name of names) press(cell(STEPS[name][1])); };
  /** Entrega pecas quentes agora: o aquecimento e provado em hot-metal.mjs. */
  const hot = (item, degrees, count = 1) => {
    command('time query gametime');
    wait(2);
    const now = Number(game.message(/time is (\d+)/i)?.[1]);
    command(`give @s ${item}[tfg:heat={Temperature:${degrees}000000L,MeasuredAt:${now}L}] ${count}`);
    wait(5);
  };

  game.give([HAMMER, 1], ['minecraft:dripstone_block', 1], [STICK, 3]);
  command('gamemode survival');
  set('minecraft:stone');
  game.click(pos, HAMMER);
  wait(3);
  check('o martelo nao muda a pedra comum', game.block(pos).includes('minecraft:stone'));
  set('minecraft:granite');
  game.click(pos, HAMMER);
  wait(3);
  check('o martelo abre uma bigorna no granito', /rock_anvil/.test(game.block(pos)) && /granite/.test(game.block(pos)), game.block(pos).slice(0, 120));

  call(['open-inventory']);
  wait(5);
  game.fill('minecraft:dripstone_block', [0]);
  game.fill(HAMMER, [1]);
  game.craft();
  // Na grade do inventario o martelo gasto volta para a mochila ao fechar.
  check('uma pedra calcaria vira 2 fundentes e gasta 1 uso do martelo', game.count(FLUX) === 2
    && stackOf(HAMMER)?.durability_left === HAMMER_USES - 1, { fundente: game.count(FLUX), martelo: stackOf(HAMMER)?.durability_left });

  // Solda na bigorna de pedra.
  game.give([INGOT, 2]);
  game.click(pos, STICK);
  wait(5);
  check('a bigorna de pedra abre a tela', slot(MAIN) !== undefined && slot(FLUX_SLOT) !== undefined);
  put(STICK, MAIN);
  check('o espaco da peca recusa um graveto', !slot(MAIN)?.item, slot(MAIN));
  put(INGOT, MAIN);
  check('cada espaco leva um lingote so', slot(MAIN)?.count === 1 && game.count(INGOT) === 1, slot(MAIN));
  put(INGOT, SECOND);
  put(HAMMER, HAMMER_SLOT);
  put(FLUX, FLUX_SLOT);
  press(WELD);
  check('lingotes frios nao soldam', slot(MAIN)?.item === INGOT && notice() === 'weld_cold');
  take(MAIN);
  take(SECOND);
  close();
  command(`clear @s ${INGOT}`);
  hot(INGOT, 1000, 2);
  game.click(pos, STICK);
  wait(5);
  for (const to of [MAIN, SECOND]) put(INGOT, to);
  picture('weld');
  press(WELD);
  const welded = slot(MAIN);
  check('dois lingotes quentes e um fundente soldam em um duplo', welded?.item === DOUBLE && !slot(SECOND)?.item && slot(FLUX_SLOT)?.count === 1,
    { peca: welded?.item, fundente: slot(FLUX_SLOT)?.count });
  check('a solda guarda o calor e nao gasta o martelo', temperature(welded) > 900 && slot(HAMMER_SLOT)?.durability_left === HAMMER_USES - 1,
    { calor: temperature(welded), martelo: slot(HAMMER_SLOT)?.durability_left });
  strike(['punch']);
  picture('notice');
  check('a bigorna de pedra nao forja cobre', slot(MAIN)?.item === DOUBLE && notice() === 'too_weak');
  close();

  // Quebrar a bigorna devolve o que esta nela.
  game.give(['minecraft:iron_pickaxe', 1]);
  call(['select', 'minecraft:iron_pickaxe']);
  call(['break', ...pos]);
  call(['collect', 6], { allowError: true });
  wait(10);
  const rocks = game.owned('tfg:loose_rock');
  check('quebrada, solta de 1 a 4 pedras e o que estava nela', rocks >= 1 && rocks <= 4 && game.owned(DOUBLE) === 1 && game.owned(HAMMER) === 1,
    { pedras: rocks, duplo: game.owned(DOUBLE), martelo: game.owned(HAMMER) });

  // A bigorna de cobre: sete lingotes duplos.
  set('minecraft:crafting_table');
  command(`clear @s ${DOUBLE}`);
  game.give([DOUBLE, 7]);
  game.click(pos, STICK);
  wait(5);
  game.fill(DOUBLE, [0, 1, 2, 4, 6, 7, 8]);
  game.craft();
  check('sete lingotes duplos fazem a bigorna de cobre', game.count('tfg:copper_anvil') === 1 && game.count(DOUBLE) === 0);
  set('minecraft:air');
  call(['place', ...pos, '--item', 'tfg:copper_anvil']);
  wait(5);
  check('a bigorna de cobre fica no chao', game.block(pos).includes('tfg:copper_anvil'), game.block(pos).slice(0, 120));

  // As duas lado a lado, para conferir os modelos.
  command(`setblock ${x} ${y} ${z + 1} tfg:rock_anvil[rock=granite]`);
  wait(5);
  picture('blocks');
  command(`setblock ${x} ${y} ${z + 1} minecraft:air`);

  // Chapa: uma receita so, plano escolhido sozinho.
  const open = () => { game.click(pos, STICK); wait(5); };
  game.give([DOUBLE, 1]);
  open();
  put(DOUBLE, MAIN);
  put(HAMMER, HAMMER_SLOT);
  strike(['punch']);
  check('peca fria nao aceita golpe', notice() === 'cold' && slot(HAMMER_SLOT)?.durability_left === HAMMER_USES - 1);
  take(MAIN);
  close();
  command(`clear @s ${DOUBLE}`);
  hot(DOUBLE, 1070);
  open();
  put(DOUBLE, MAIN);
  const toPlate = solve(TARGETS.plate, [['hitLight', 'hitLight', 'hitLight'], ['hitLight', 'hitLight', 'hitMedium'], ['hitHard', 'hitHard', 'hitHard'], ['hitLight', 'hitMedium', 'hitMedium']]);
  strike(toPlate.slice(0, -1));
  check('um golpe antes do fim, ainda e o lingote duplo', slot(MAIN)?.item === DOUBLE && /Work:/.test(slot(MAIN)?.components), slot(MAIN)?.components);
  picture('plate');
  strike(toPlate.slice(-1));
  const plate = slot(MAIN);
  check('as batidas no alvo da semente fazem a chapa, ainda quente', plate?.item === PLATE && temperature(plate) > 648,
    { peca: plate?.item, golpes: toPlate, calor: temperature(plate) });
  let hammer = HAMMER_USES - 1 - toPlate.length;
  check('cada golpe gasta 1 uso do martelo', slot(HAMMER_SLOT)?.durability_left === hammer, slot(HAMMER_SLOT)?.durability_left);
  take(MAIN);

  // Cabeca de picareta: quatro receitas possiveis, a primeira escolha.
  command(`clear @s ${INGOT}`);
  hot(INGOT, 1070, 2);
  put(INGOT, MAIN);
  picture('choices');
  const toHead = solve(TARGETS.pickaxe, [['bend', 'draw', 'punch'], ['draw', 'bend', 'punch']]);
  press(cell(0));
  picture('plan');
  strike(toHead.slice(0, 3));
  take(MAIN);
  const worked = game.slots().find((seen) => /Work:/.test(seen.components ?? ''));
  check('a peca comecada sai com o trabalho nela', /Total:3/.test(worked?.components ?? ''), worked?.components);
  call(['click-slot', worked.slot]);
  call(['click-slot', MAIN]);
  wait(5);
  close();
  game.reopen();
  open();
  picture('worked');
  check('trabalho, plano e martelo persistem', /Total:3/.test(slot(MAIN)?.components ?? '') && slot(HAMMER_SLOT)?.durability_left === hammer - 3, slot(MAIN)?.components);
  strike(toHead.slice(3));
  const head = slot(MAIN);
  check('os golpes certos fazem a cabeca com bonus perfeito', head?.item === HEAD && /forging_bonus["\s:=]*4/.test(head?.components),
    { peca: head?.item, golpes: toHead, componentes: head?.components });
  take(MAIN);

  // Fora da barra, a peca se perde.
  put(INGOT, MAIN);
  press(cell(0));
  strike(['hitLight']);
  check('o primeiro golpe para tras e perdoado', slot(MAIN)?.item === INGOT && !/Work:/.test(slot(MAIN)?.components ?? ''));
  press(PLAN);
  check('trocar o plano volta para a escolha', !/Work:/.test(slot(MAIN)?.components ?? ''));
  press(cell(1));
  strike(['punch', 'draw']);
  check('abaixo de zero a peca se perde', !slot(MAIN)?.item && notice() === 'ruined', slot(MAIN));
  close();

  // A ferramenta herda o bonus.
  call(['open-inventory']);
  wait(5);
  game.fill(HEAD, [0]);
  game.fill(STICK, [3]);
  game.craft();
  const tool = stackOf(PICKAXE);
  check('a picareta herda o bonus da cabeca', /forging_bonus["\s:=]*4/.test(tool?.components ?? ''), tool?.components);
  // A dica da picareta, para conferir texto e cor: clicar duas vezes devagar deixa o ponteiro nela.
  call(['open-inventory']);
  wait(5);
  for (let i = 0; i < 2; i += 1) {
    game.press([176, 166], [16 + 18 * tool.slot, 150]);
    wait(20);
  }
  picture('tooltip');
  close();
  set('minecraft:stone');
  call(['select', PICKAXE]);
  const { ticks } = call(['break', ...pos]);
  // 1,5 de dureza x 30 / (6 x 1,8), arredondado para cima: 5. Sem bonus sao 8. Com a maquina
  // ocupada, a contagem pode passar um tick.
  check('com o bonus a pedra sai em 5 ticks, e nao em 8', ticks === 5 || ticks === 6, ticks);

  // O bonus perfeito poupa metade do desgaste, por sorteio. Em 16 blocos, todos ou nenhum e
  // 1 chance em 32 mil.
  const before = stackOf(PICKAXE).durability_left;
  for (let i = 0; i < 16; i += 1) {
    set('minecraft:netherrack');
    call(['break', ...pos]);
  }
  wait(10);
  const spent = before - stackOf(PICKAXE).durability_left;
  check('o bonus poupa parte do desgaste', spent > 0 && spent < 16, `${spent} usos em 16 blocos`);
}, { draws: true });
