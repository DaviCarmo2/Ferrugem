#!/usr/bin/env node
/**
 * Prova no jogo a serra, as ripas e o barril: agua de cal na hora, argamassa com o barril fechado,
 * balde nos dois sentidos, e o barril fechado que se carrega cheio.
 *
 *   node tools/ingame/barrel.mjs .runtime/launcher/versions/native-0342a42-XXXXXXXXXXXX
 */
import { join } from 'node:path';
import { play } from './harness.mjs';

const BARREL = 'frg:barrel';
const SAW = 'frg:copper_saw';
const LUMBER = 'frg:lumber';
const FLUX = 'frg:flux';
const MORTAR = 'frg:mortar';
const SAND = 'minecraft:sand';
const [WATER, LIME, BUCKET] = ['minecraft:water_bucket', 'frg:limewater_bucket', 'minecraft:bucket'];
const STICK = 'minecraft:stick';
/** O espaco do barril, na numeracao da ferramenta, e o botao que fecha. */
const SLOT = 300;
const SCREEN = [176, 166];
const SEAL = [56, 56];

await play('barrel', (game, pos) => {
  const { call, check, command, count, wait } = game;
  const [x, y, z] = pos;
  const read = (path) => (command(`data get block ${pos.join(' ')} ${path}`).chat ?? []).join(' ').match(/block data: (.*)/)?.[1];
  const tank = () => { const said = read('fluids[0]') ?? ''; return [said.match(/Fluid: ?"([^"]*)"/)?.[1], Number(said.match(/Amount: ?(\d+)/)?.[1] ?? 0)]; };
  const now = () => { command('time query gametime'); wait(2); return Number(game.message(/time is (\d+)/i)?.[1]); };
  const picture = (what) => call(['screenshot', join(game.home, `barrel-${what}-${game.stamp}.png`)]);
  const close = () => { call(['close']); wait(5); };
  const sealed = () => /sealed\\?"?\s*[:=]\s*\\?"?true/.test(game.block(pos));
  const slot = () => (call(['screen']).slots ?? []).find((seen) => seen.slot === SLOT);
  const toggle = () => {
    call(['select', game.emptySlot()]);
    call(['look-at', x + 0.5, y + 0.8, z + 0.5]);
    call(['key', 'shift', 'down']);
    wait(3);
    call(['use-item']);
    call(['key', 'shift', 'up']);
    wait(5);
  };
  const put = (item) => {
    call(['click-slot', game.slots().find((seen) => seen.item === item).slot]);
    call(['click-slot', SLOT]);
    wait(5);
  };

  /** Recolhe o que esta no chao e volta ao posto, para nao ficar no lugar do barril. */
  const collect = () => {
    call(['collect', 6], { allowError: true });
    command(`tp @s ${x - 1.5} ${y} ${z + 0.5}`);
    wait(5);
  };
  /** Monta na bancada, que fica duas casas atras: pares [item, espacos da grade]. */
  const bench = [x, y, z + 2];
  const assemble = (...parts) => {
    command(`setblock ${bench.join(' ')} minecraft:crafting_table`);
    game.click(bench, STICK);
    wait(5);
    for (const [item, slots] of parts) game.fill(item, slots);
    game.craft();
  };

  // Da lamina ao barril.
  game.give(['frg:copper_saw_blade', 1], [STICK, 2], ['minecraft:oak_log', 1]);
  assemble(['frg:copper_saw_blade', [0]], [STICK, [1]]);
  check('lamina e graveto dao a serra', count(SAW) === 1, count(SAW));
  assemble([SAW, [0]], ['minecraft:oak_log', [1]]);
  const saw = game.slots().find((seen) => seen.item === SAW);
  check('uma tora e a serra dao oito ripas, e a serra volta gasta', count(LUMBER) === 8 && /damage/.test(JSON.stringify(saw)), { ripas: count(LUMBER), serra: saw });
  assemble([LUMBER, [0, 2, 3, 5, 6, 7, 8]]);
  check('sete ripas dao um barril', count(BARREL) === 1 && count(LUMBER) === 1, { barril: count(BARREL), ripas: count(LUMBER) });

  // Agua de balde e fundente. No criativo, o balde nao se gasta.
  command('gamemode survival');
  call(['place', ...pos, '--item', BARREL]);
  command('clear @s');
  game.give([WATER, 1], [FLUX, 3], [SAND, 5], [STICK, 1]);
  game.click(pos, WATER);
  wait(5);
  check('o balde enche mil mB de agua', tank().join() === 'minecraft:water,1000' && count(BUCKET) === 1, { tanque: tank(), balde: count(BUCKET) });
  game.click(pos, STICK);
  wait(5);
  put(FLUX);
  wait(5);
  check('dois fundentes viram a agua em agua de cal, e o terceiro sobra', tank().join() === 'frg:limewater,1000' && slot()?.item === FLUX && slot()?.count === 1, { tanque: tank(), espaco: slot() });
  picture('limewater');
  call(['click-slot', SLOT]);
  call(['click-slot', game.slots().find((seen) => !seen.item).slot]);
  put(SAND);
  close();
  game.click(pos, BUCKET);
  wait(5);
  check('o balde vazio leva a agua de cal', count(LIME) === 1 && tank()[1] === 0, { balde: count(LIME), tanque: tank() });
  game.click(pos, LIME);
  wait(5);
  check('e a devolve', count(BUCKET) === 1 && tank().join() === 'frg:limewater,1000', tank());

  // Fechado: argamassa em 8000 ticks.
  toggle();
  check('agachado de mao vazia, o barril fecha', !!game.until(() => sealed() && /sand/.test(read('Held') ?? '')), { bloco: game.block(pos).slice(0, 120), dentro: read('Held') });
  game.click(pos, BUCKET);
  wait(5);
  check('fechado, o balde nao tira nada', count(LIME) === 0 && tank()[1] === 1000, tank());
  close();
  game.click(pos, STICK);
  wait(5);
  picture('sealed');
  close();
  const since = Number((read('Since') ?? '').replace('L', ''));
  const began = now();
  command(`data merge block ${pos.join(' ')} {Since: ${began - 7_900}L}`);
  wait(40);
  const early = read('Held') ?? '';
  game.until(() => /mortar/.test(read('Held') ?? ''), 200);
  const took = now() - (began - 7_900);
  check('cinco areias viram 80 argamassas depois de 8000 ticks', began - since < 400 && !/mortar/.test(early) && /mortar/.test(read('Held') ?? '') && took > 8_000 && took < 8_060, { comecou: began - since, levou: took, dentro: read('Held') });
  check('cada areia gasta 100 mB', tank().join() === 'frg:limewater,500', tank());

  // Fechado, vai inteiro para a mao.
  command('clear @s');
  call(['break', ...pos]);
  game.until(() => game.owned(BARREL) === 1);
  collect();
  const carried = game.slots().find((seen) => seen.item === BARREL);
  check('quebrado fechado, o barril leva o que tem', count(BARREL) === 1 && count(MORTAR) === 0 && /limewater/.test(JSON.stringify(carried)) && /mortar/.test(JSON.stringify(carried)), JSON.stringify(carried)?.slice(0, 300));
  call(['place', ...pos, '--item', BARREL]);
  wait(5);
  check('posto de novo, continua fechado e cheio', sealed() && tank().join() === 'frg:limewater,500', { fechado: sealed(), tanque: tank() });
  game.reopen();
  check('mundo reaberto, continua igual', sealed() && tank().join() === 'frg:limewater,500' && /mortar/.test(read('Held') ?? ''), { tanque: tank(), dentro: read('Held') });

  // O botao da tela abre.
  game.give([STICK, 1]);
  game.click(pos, STICK);
  wait(5);
  game.press(SCREEN, SEAL);
  wait(10);
  check('o botao abre, e a argamassa volta para o espaco', !!game.until(() => !sealed() && slot()?.item === MORTAR && slot()?.count === 64), slot());
  picture('mortar');
  close();

  // Aberto na chuva, junta agua so se couber no que ja tem; quebrado, o liquido se perde.
  call(['break', ...pos]);
  game.until(() => game.owned(MORTAR) === 80);
  collect();
  const empty = game.slots().find((seen) => seen.item === BARREL);
  check('quebrado aberto, solta os itens e perde o liquido', count(MORTAR) === 80 && !/limewater/.test(JSON.stringify(empty)), { argamassa: count(MORTAR), barril: JSON.stringify(empty)?.slice(0, 160) });
  call(['place', ...pos, '--item', BARREL]);
  // O que nao e receita tambem fica guardado, com tudo o que a pilha tem.
  command(`give @s ${SAW}[damage=7]`);
  wait(5);
  game.click(pos, STICK);
  wait(5);
  put(SAW);
  close();
  toggle();
  game.until(() => /damage/.test(read('Held') ?? ''));
  const worn = read('Held') ?? '';
  toggle();
  wait(5);
  game.click(pos, STICK);
  wait(5);
  game.until(() => slot()?.item);
  const back = slot();
  close();
  check('uma serra gasta entra e sai com o mesmo desgaste', /damage": ?7/.test(worn) && back?.item === SAW && /7/.test(JSON.stringify(back)), { dentro: worn, espaco: back });
  command('weather rain');
  game.until(() => tank()[1] >= 5, 300);
  check('aberto na chuva, junta agua', tank()[0] === 'minecraft:water' && tank()[1] >= 5, tank());
  command('weather clear');
}, { draws: true });
