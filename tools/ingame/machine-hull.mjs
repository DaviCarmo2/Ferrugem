// Do barro a caldeira e do estanho a carcaca, no jogo de verdade: tijolo comum, casco, caixa, canos,
// fio e cabo de estanho, tudo pelas receitas do pack. Mede a perda do cabo e confere que ele nao da
// choque. A placa de borracha entra por comando, porque ainda nao tem origem. Grava imagens.
// Uso: node tools/ingame/machine-hull.mjs PASTA_DA_BUILD [--world NOME]
// PASTA_DA_BUILD e a que o native-build criou, com horizon-client, horizon-ctl e o mod.
import { join } from 'node:path';
import { play } from './harness.mjs';

const STICK = 'minecraft:stick';
const [CLAY, RAW_BRICK, BRICK, BRICKS] = ['minecraft:clay_ball', 'tfg:unfired_brick', 'minecraft:brick', 'minecraft:bricks'];
const [FORM, MORTAR, STRAW, LOG] = ['tfg:brick_wooden_form', 'tfg:mortar', 'tfg:straw', 'minecraft:oak_log'];
const [HAMMER, WRENCH, CUTTER] = ['tfg:stone_hammer', 'tfg:copper_wrench', 'tfg:copper_wire_cutter'];
const [WROUGHT, STEEL, BLACK, RED, TIN, ALLOY] = ['wrought_iron', 'steel', 'black_steel', 'red_steel', 'tin', 'tin_alloy'].map((metal) => `tfg:${metal}_plate`);
const [PIPE, ROD, CRUCIBLE, RUBBER] = ['tfg:tin_alloy_small_pipe', 'tfg:steel_rod', 'tfg:crucible', 'tfg:rubber_plate'];
const [BRICKED, CASING, HULL] = ['tfg:steel_brick_casing', 'tfg:lv_machine_casing', 'tfg:lv_machine_hull'];
const [BOILER, TURBINE, MILL] = ['tfg:steam_boiler', 'tfg:steam_turbine', 'tfg:wiremill'];
const [COPPER_WIRE, WIRE, CABLE] = ['tfg:copper_wire', 'tfg:tin_wire', 'tfg:tin_cable'];
const PACKET = 32;

await play('machine-hull', (game, pos) => {
  const { call, check, command, count, wait } = game;
  const [x, y, z] = pos;
  const set = (at, block) => command(`setblock ${at.join(' ')} ${block}`);
  const read = (at, path) => (command(`data get block ${at.join(' ')} ${path}`).chat ?? []).join(' ').match(/block data: (.*)/)?.[1];
  const picture = (what) => call(['screenshot', join(game.home, `machine-hull-${what}-${game.stamp}.png`)]);
  const has = (item) => JSON.stringify(game.slots().find((seen) => seen.item === item) ?? null);
  /** Monta na bancada, que fica duas casas atras: pares [item, espacos da grade]. */
  const bench = [x, y, z + 2];
  const lay = (...parts) => {
    set(bench, 'minecraft:crafting_table');
    game.click(bench, STICK);
    wait(5);
    for (const [item, slots] of parts) game.fill(item, slots);
  };
  const assemble = (...parts) => { lay(...parts); game.craft(); };
  const worn = (tool) => count(tool) === 1 && /damage/.test(has(tool));

  // O tijolo cru, pela forma e pela argila lascada.
  command('gamemode survival');
  game.give([CLAY, 10], [FORM, 1], [STICK, 1]);
  assemble([CLAY, [0, 1, 2, 3, 5]], [FORM, [4]]);
  check('cinco argilas e a forma dao tres tijolos crus, e a forma fica', count(RAW_BRICK) === 3 && count(FORM) === 1 && count(CLAY) === 5, { tijolos: count(RAW_BRICK), forma: count(FORM), argila: count(CLAY) });
  game.knap(CLAY, ['XXXXX', '     ', 'XXXXX', '     ', 'XXXXX']);
  check('cinco argilas lascadas dao mais tres', count(RAW_BRICK) === 6 && count(CLAY) === 0, { tijolos: count(RAW_BRICK), argila: count(CLAY) });

  // No forno de cova, de quatro em quatro.
  const walls = [[x - 1, y, z], [x + 1, y, z], [x, y, z + 1], [x, y, z - 1]];
  for (const wall of walls) set(wall, 'minecraft:stone');
  command(`tp @s ${x - 0.5} ${y + 1} ${z + 0.5}`);
  command('clear @s');
  wait(5);
  game.give([RAW_BRICK, 4], [STRAW, 8], [LOG, 8], ['minecraft:flint_and_steel', 1]);
  game.click([x, y - 1, z], RAW_BRICK);
  wait(3);
  for (let i = 0; i < 3; i += 1) { game.click(pos, RAW_BRICK); wait(3); }
  check('quatro tijolos crus cabem na cova', count(RAW_BRICK) === 0, count(RAW_BRICK));
  for (let i = 0; i < 8; i += 1) game.click(pos, STRAW);
  for (let i = 0; i < 8; i += 1) game.click(pos, LOG);
  game.click(pos, 'minecraft:flint_and_steel');
  wait(3);
  command('time query gametime');
  wait(2);
  command(`data merge block ${pos.join(' ')} {LitAt:${Number(game.message(/time is (\d+)/i)?.[1]) - 7990}L}`);
  game.until(() => !game.block(pos).includes('lit'), 100);
  set([x, y + 1, z], 'minecraft:air');
  call(['break', ...pos], { allowError: true });
  game.until(() => game.owned(BRICK) === 4);
  check('e saem tijolos do jogo base', game.owned(BRICK) === 4, game.owned(BRICK));
  for (const wall of walls) set(wall, 'minecraft:air');
  const reset = () => { command('clear @s'); command('kill @e[type=item]'); wait(5); game.give([STICK, 1]); };
  command(`tp @s ${x + 0.5} ${y} ${z + 3.5}`);
  reset();

  // O bloco de tijolos: a receita do pack no lugar da do jogo base.
  game.give([BRICK, 9], [MORTAR, 4]);
  // O cliente adivinha o resultado antes de o servidor responder. Quem decide e o servidor.
  const held = (item) => { command(`clear @s ${item} 0`); wait(2); return Number(game.message(/Found (\d+) matching|No items were found/)?.[1] ?? 0); };
  lay([BRICK, [0, 1, 3, 4]]);
  wait(20);
  const shown = (call(['screen']).slots ?? []).find((seen) => seen.slot === 200)?.item;
  game.craft();
  wait(20);
  check('quatro tijolos sem argamassa nao dao nada', held(BRICKS) === 0 && held(BRICK) === 9, { blocos: held(BRICKS), tijolos: held(BRICK), grade: shown ?? 'vazia' });
  assemble([BRICK, [0, 2, 4, 6, 8]], [MORTAR, [1, 3, 5, 7]]);
  check('cinco tijolos e quatro argamassas dao quatro blocos', count(BRICKS) === 4 && count(MORTAR) === 0, { blocos: count(BRICKS), argamassa: count(MORTAR) });

  // A caldeira.
  game.give([WROUGHT, 5], [HAMMER, 1], [WRENCH, 1], [ALLOY, 2]);
  assemble([WROUGHT, [0, 1, 2, 3, 5]], [HAMMER, [4]], [BRICKS, [6, 7, 8]]);
  check('cinco chapas de ferro forjado e tres blocos de tijolo dao o casco', count(BRICKED) === 1 && worn(HAMMER), { casco: count(BRICKED), martelo: has(HAMMER) });
  for (let i = 0; i < 2; i += 1) assemble([WRENCH, [0]], [ALLOY, [1]], [HAMMER, [2]]);
  check('cada chapa de liga de estanho da um cano pequeno', count(PIPE) === 2 && worn(HAMMER) && worn(WRENCH), { canos: count(PIPE), chave: has(WRENCH) });
  command(`clear @s ${HAMMER}`);
  command(`clear @s ${BRICKS}`);
  game.give([STEEL, 2], [BLACK, 1], [ROD, 2], [CRUCIBLE, 1]);
  lay([ROD, [0, 2]], [BLACK, [1]], [STEEL, [3, 5]], [CRUCIBLE, [4]], [PIPE, [6, 8]], [BRICKED, [7]]);
  picture('boiler-recipe');
  game.craft();
  check('casco, canos, cadinho, chapas e hastes dao a caldeira', count(BOILER) === 1 && [ROD, BLACK, STEEL, CRUCIBLE, PIPE, BRICKED].every((item) => count(item) === 0), { caldeira: count(BOILER) });
  game.give(['minecraft:water_bucket', 1]);
  // A bancada fica no caminho do clique.
  set(bench, 'minecraft:air');
  call(['place', ...pos, '--item', BOILER]);
  wait(5);
  game.click(pos, 'minecraft:water_bucket');
  wait(5);
  check('ela vai ao chao e recebe agua', game.block(pos).includes(BOILER) && read(pos, 'fluids[0].Amount') === '1000', read(pos, 'fluids[0].Amount'));

  // Do estanho ao cabo, da caixa a carcaca.
  reset();
  game.give([TIN, 2], [CUTTER, 1], [RUBBER, 2], [WRENCH, 1]);
  for (let i = 0; i < 2; i += 1) assemble([TIN, [0]], [CUTTER, [1]]);
  check('cada chapa de estanho da um fio, e o alicate fica', count(WIRE) === 2 && worn(CUTTER), { fios: count(WIRE), alicate: has(CUTTER) });
  for (let i = 0; i < 2; i += 1) assemble([WIRE, [0]], [RUBBER, [1]]);
  check('o fio com uma placa de borracha vira cabo', count(CABLE) === 2 && count(WIRE) === 0 && count(RUBBER) === 0, count(CABLE));
  game.give([STEEL, 9], [RED, 2]);
  assemble([STEEL, [0, 1, 2, 3, 5, 6, 7, 8]], [WRENCH, [4]]);
  check('oito chapas de aco e a chave dao a caixa', count(CASING) === 1 && worn(WRENCH), { caixa: count(CASING), chave: has(WRENCH) });
  command(`clear @s ${WRENCH}`);
  command(`clear @s ${CUTTER}`);
  lay([RED, [0, 2]], [STEEL, [1]], [CABLE, [3, 5]], [CASING, [4]]);
  picture('hull-recipe');
  game.craft();
  check('caixa, cabos e chapas de aco vermelho dao a carcaca', count(HULL) === 1 && [RED, STEEL, CABLE, CASING].every((item) => count(item) === 0), count(HULL));
  set(pos, 'minecraft:air');
  set(bench, 'minecraft:air');
  call(['place', ...pos, '--item', HULL]);
  wait(5);
  game.give(['minecraft:iron_pickaxe', 1]);
  call(['select', 'minecraft:iron_pickaxe']);
  const ticks = call(['break', ...pos]).ticks;
  game.until(() => game.owned(HULL) === 1);
  check('ela vai ao chao e volta com a picareta', game.owned(HULL) === 1, { carcaca: game.owned(HULL), ticks });
  reset();

  // Os fios no mundo: turbina a oeste, seis blocos de linha e a trefila a leste.
  command('gamemode creative');
  const [turbine, mill] = [[x - 4, y, z], [x + 3, y, z]];
  const line = [-3, -2, -1, 0, 1, 2].map((dx) => [x + dx, y, z]);
  const energy = (at) => Number(read(at, 'Energy') ?? NaN);
  const merge = (at, data) => command(`data merge block ${at.join(' ')} ${data}`);
  const arrives = (wires) => {
    for (const at of [turbine, mill, ...line]) set(at, 'minecraft:air');
    set(turbine, `${TURBINE}[facing=east]`);
    set(mill, `${MILL}[facing=north]`);
    line.forEach((at, i) => set(at, wires[i % wires.length]));
    wait(3);
    merge(turbine, `{Energy:${10 * PACKET}}`);
    wait(20);
    return { sobrou: energy(turbine), chegou: energy(mill) };
  };
  for (const [name, wires, loss] of [['nu perde 2', [WIRE], 2], ['com borracha perde 1', [CABLE], 1]]) {
    const seen = arrives(wires);
    check(`o fio de estanho ${name} por bloco`, seen.sobrou === 0 && seen.chegou === 10 * (PACKET - 6 * loss), seen);
  }
  const mixed = arrives([COPPER_WIRE, WIRE, CABLE]);
  check('os tres fios se ligam na mesma linha', mixed.sobrou === 0 && mixed.chegou === 10 * (PACKET - 2 * (4 + 2 + 1)), mixed);
  command(`tp @s ${x + 0.5} ${y + 1} ${z - 3.5} 0 35`);
  for (const [dx, block] of [[-2, BRICKED], [-1, CASING], [0, HULL], [1, BOILER]]) set([x + dx, y, z + 2], block);
  wait(20);
  picture('wires');

  // Encostado de lado, com a mesma corrente nos dois.
  command('gamerule natural_health_regeneration false');
  command('gamemode survival');
  const health = () => { command('data get entity @s Health'); wait(2); return Number(game.message(/entity data: ([\d.]+)f/)?.[1]); };
  const touched = (wire) => {
    arrives([wire]);
    command(`tp @s ${line[3][0] + 0.5} ${y} ${z - 0.05}`);
    wait(10);
    const before = health();
    merge(mill, '{Energy:0}');
    merge(turbine, `{Energy:${3 * PACKET}}`);
    wait(30);
    const lost = before - health();
    command(`tp @s ${x + 0.5} ${y} ${z - 3.5}`);
    wait(5);
    return { antes: before, perdeu: lost, passou: energy(mill) };
  };
  const covered = touched(CABLE);
  check('o cabo com corrente nao da choque', covered.passou > 0 && covered.perdeu === 0, covered);
  const naked = touched(WIRE);
  check('o fio de estanho nu da', naked.passou > 0 && naked.perdeu > 0, naked);

  command('clear @s');
  for (const item of [CLAY, RAW_BRICK, BRICK, 'tfg:rose_gold_ingot', 'tfg:weak_red_steel_ingot', 'tfg:high_carbon_red_steel_ingot', 'tfg:red_steel_ingot', 'tfg:red_steel_double_ingot', RED, 'tfg:red_steel_double_plate',
    'tfg:red_steel_tuyere', 'tfg:red_steel_anvil', 'tfg:red_steel_axe', 'tfg:tin_double_ingot', TIN, 'tfg:tin_alloy_ingot', 'tfg:tin_alloy_double_ingot', ALLOY, PIPE, ROD, RUBBER, WIRE, CABLE, COPPER_WIRE, BRICKED, CASING, HULL]) call(['give', item, 1]);
  call(['open-inventory']);
  wait(10);
  picture('items');
  call(['close']);
}, { draws: true });
