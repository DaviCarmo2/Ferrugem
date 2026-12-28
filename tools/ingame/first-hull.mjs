// A primeira carcaca de maquina, no jogo de verdade, de uma vez so: vidro, tiras de madeira, valvulas,
// mecanismo de precisao, prensa, borracha, cabo e carcaca. Nada do que esta fatia ensina a fazer
// entra por comando. O que entra ja foi provado nos outros roteiros: metais, pecas da bigorna,
// ferramentas, breu e baldes de latex vulcanizado. Grava imagens.
// Uso: node tools/ingame/first-hull.mjs PASTA_DA_BUILD [--world NOME]
// PASTA_DA_BUILD e a que o native-build criou, com horizon-client, horizon-ctl e o mod.
import { join } from 'node:path';
import { AXE, CHISEL, CUTTER, DRIVER, FILE, HAMMER, MALLET, MORTAR, RECIPES, SAW, WRENCH, carve, full } from './bench.mjs';
import { play } from './harness.mjs';

const STICK = 'minecraft:stick';
/** O que pode entrar por comando. Se faltar outra coisa, o roteiro para. */
const PROVEN = new Set(['copper_file_head', 'steel_rod', STICK, 'copper_chisel_head', 'bronze_ingot', 'minecraft:granite', 'minecraft:sand', 'minecraft:flint',
  'steel_plate', 'minecraft:stripped_jungle_log', 'conifer_rosin', 'red_alloy_plate', 'steel_bolt', 'wrought_iron_plate', 'wrought_iron_small_gear', 'lumber', 'black_bronze_rod',
  'wrought_iron_ingot', 'minecraft:iron_ingot', 'wrought_iron_double_plate', 'brass_ingot', 'brass_bolt', 'copper_plate', 'steel_screw', 'bismuth_bronze_screw', 'minecraft:oak_planks', 'minecraft:oak_fence',
  'minecraft:cobblestone', 'blue_steel_spring', 'black_steel_plate', 'black_steel_rod', 'steel_brick_casing', 'tin_alloy_small_pipe', 'black_steel_ingot', 'tin_plate', 'red_steel_plate',
  'gold_plate', 'gold_small_spring', 'brass_small_gear', 'wrought_iron_bolt', 'sulfur_powder', 'vulcanized_latex_bucket', 'minecraft:stripped_oak_log', 'handstone'].map(full));
/** Entradas e saida das maquinas a vapor. */
const [LEFT, RIGHT, OUTPUT] = [300, 301, 302];
const ASSEMBLY = ['gold_small_spring', 'brass_small_gear', 'wrought_iron_bolt'].map(full);
/** Quantos aglomerados, valvulas e borrachas cruas o caminho pede. */
const [TUBES, RUBBER] = [3, 12];

await play('first-hull', (game, pos) => {
  const { call, check, command, wait } = game;
  const count = (item) => game.count(full(item));
  const [x, y, z] = pos;
  const set = (at, block) => { command(`setblock ${at.join(' ')} ${block}`); wait(2); };
  const picture = (what) => call(['screenshot', join(game.home, `first-hull-${what}-${game.stamp}.png`)]);
  const read = (at, path = '') => (command(`data get block ${at.join(' ')} ${path}`).chat ?? []).join(' ').match(/block data: (.*)/)?.[1];
  const stand = (...to) => { command(`tp @s ${to.join(' ')}`); wait(5); };
  /** Poe na mao um item de qualquer lugar da mochila, ou esvazia a mao. O jogo so escolhe na barra. */
  const hold = (item) => {
    const { hotbar, main } = call(['inventory']);
    const wanted = (seen) => (item ? seen.item === full(item) : !seen.item);
    const last = hotbar.length - 1;
    const near = hotbar.find(wanted);
    if (!near) {
      const far = main.find(wanted);
      if (!far) throw new Error(`${item ?? 'espaco vazio'} nao esta na mochila`);
      call(['open-inventory']);
      wait(3);
      for (const from of [far.slot, last, far.slot]) call(['click-slot', from]);
      call(['close']);
      wait(3);
    }
    call(['select', (near ?? hotbar[last]).slot + 1]);
  };
  const poke = (at, item, face = 'up') => { hold(item); call(['interact', ...at, face]); wait(4); };
  /** Poe um bloco da mochila no chao. Agachado, para o aparelho vizinho nao abrir. */
  const lay = (at, item) => { hold(item); call(['place', ...at, '--sneak']); wait(4); };
  const slot = (number) => (call(['screen']).slots ?? []).find((seen) => seen.slot === number);
  const need = (...items) => {
    const short = items.map(([item, amount]) => [full(item), amount - count(item)]).filter(([, amount]) => amount > 0);
    for (const [item] of short) if (!PROVEN.has(item)) throw new Error(`falta ${item}, que o caminho devia ter feito`);
    if (short.length) game.give(...short);
  };
  /** Limpa da mochila o que sobrou e nao serve mais. */
  const drop = (...items) => { for (const item of items) command(`clear @s ${full(item)}`); wait(3); };

  const bench = [x - 2, y, z + 3];
  const make = (result, times = 1) => {
    const [amount, grid] = RECIPES[result];
    for (let i = 0; i < times; i += 1) {
      need(...grid.map(([item, slots]) => [item, slots.length]));
      const before = count(result);
      hold(HAMMER);
      call(['interact', ...bench, 'up']);
      wait(4);
      for (const [item, slots] of grid) game.fill(full(item), slots);
      game.craft();
      if (count(result) - before !== amount) throw new Error(`a bancada nao deu ${result}`);
    }
  };
  /** Poe na maquina, espera e recolhe. O molde volta com `keep`. */
  const brew = (at, inputs, result, amount, ticks) => {
    command(`data merge block ${at.join(' ')} {fluids:[{Fluid:"frg:steam",Amount:16000}]}`);
    hold(HAMMER);
    call(['interact', ...at, 'south']);
    wait(5);
    inputs.forEach((item, i) => { call(['click-slot', game.slots().find((seen) => seen.item === full(item)).slot]); call(['click-slot', LEFT + i]); wait(3); });
    game.sprint(ticks);
    game.until(() => slot(OUTPUT)?.count === amount, 100);
    const made = slot(OUTPUT);
    for (const from of [OUTPUT, LEFT, RIGHT]) if (slot(from)?.item) { call(['click-slot', from, 'shift']); wait(3); }
    call(['close']);
    wait(4);
    check(`${amount} ${result} da maquina a vapor`, made?.item === full(result) && count(result) >= amount, made);
  };
  const turn = (crank, ticks) => { command(`data merge block ${crank.join(' ')} {InUse:${ticks}}`); game.sprint(ticks + 2); };

  command('gamemode survival');
  set(bench, 'minecraft:crafting_table');
  stand(x + 0.5, y, z + 1.5);
  game.give(...[HAMMER, DRIVER, CUTTER, WRENCH, SAW, AXE].map((tool) => [full(tool), 1]));
  for (const tool of [FILE, CHISEL, MORTAR]) make(tool);

  // Madeira: tiras, molho no barril, mo, aglomerado.
  make('hardwood_strip', 2);
  const [barrel, quern] = [[x + 1, y, z + 3], [x + 2, y, z + 3]];
  set(barrel, 'frg:barrel');
  command(`data merge block ${barrel.join(' ')} {fluids:[{Fluid:"minecraft:water",Amount:1000}]}`);
  poke(barrel, HAMMER);
  call(['click-slot', game.slots().find((seen) => seen.item === 'frg:hardwood_strip').slot]);
  call(['click-slot', LEFT]);
  call(['close']);
  wait(5);
  hold();
  game.sneak(barrel);
  game.sprint(12_010);
  command('time set noon');
  hold();
  game.sneak(barrel);
  poke(barrel, HAMMER);
  for (const seen of (call(['screen']).slots ?? []).filter((held) => held.item === 'frg:soaked_hardwood_strip' && held.slot >= 300)) call(['click-slot', seen.slot, 'shift']);
  call(['close']);
  wait(5);
  check('oito tiras de molho por 12 000 ticks no barril ficam encharcadas', count('soaked_hardwood_strip') === 8 && count('hardwood_strip') === 0, count('soaked_hardwood_strip'));
  set(quern, `frg:quern[handstone=true]{Items:[{Slot:0b,id:"frg:handstone",count:1},{Slot:1b,id:"frg:soaked_hardwood_strip",count:${count('soaked_hardwood_strip')}}]}`);
  drop('soaked_hardwood_strip');
  for (let turns = 0; turns < 8; turns += 1) { command(`data merge block ${quern.join(' ')} {Turning:90}`); game.sprint(92); }
  const ground = /small_hardwood_dust/.test(read(quern, 'Items') ?? '') && Number(/count: (\d+)[^}]*small_hardwood_dust|small_hardwood_dust[^}]*count: (\d+)/.exec(read(quern, 'Items'))?.slice(1).find(Boolean));
  check('a mo tira dezesseis punhados delas', ground === 16, read(quern, 'Items'));
  // O monte sai pela base da mo; em cima ficam a pedra e a manivela.
  hold();
  call(['look-at', quern[0] + 0.5, quern[1] + 0.3, quern[2]]);
  wait(3);
  call(['use-item']);
  game.until(() => count('small_hardwood_dust') === 16);
  make('hardwood_dust', 4);
  make('chipboard_composite', 2);
  drop('hardwood_strip');

  // Vidro e moldes.
  for (const powder of ['flint_dust', 'tiny_flint_dust']) make(powder);
  for (let i = 0; i < TUBES; i += 1) { make('quartz_sand_dust'); make('glass_dust'); }
  drop('tiny_flint_dust', 'flint_dust');

  // A mesa de artesao, que faz os moldes.
  make('empty_mold', 2);
  make(MALLET);
  make('treated_lumber', 2);
  make('treated_wood', 3);
  make('artisan_table');
  drop('treated_lumber', 'bismuth_bronze_screw', 'lumber');
  const table = [x, y, z + 3];
  lay(table, 'artisan_table');
  poke(table, HAMMER);
  ['empty_mold', HAMMER, MALLET].forEach((item, i) => {
    call(['click-slot', game.slots().find((seen) => seen.item === full(item)).slot]);
    call(['click-slot', [300, 302, 303][i]]);
    wait(3);
  });
  for (const kind of ['ball_mold', 'plate_mold']) carve(game, kind);
  picture('artisan-table');
  for (const from of [302, 303]) call(['click-slot', from, 'shift']);
  call(['close']);
  wait(4);
  check('a mesa de artesao, feita na bancada, da os dois moldes', count('ball_mold') === 1 && count('plate_mold') === 1 && count('empty_mold') === 0);
  drop(MALLET);

  // As duas maquinas, encostadas na caldeira.
  make('minecraft:piston', 3);
  make('steam_alloy_smelter');
  make('steam_compressor');
  const [boiler, smelter, compressor] = [[x, y, z - 4], [x + 1, y, z - 4], [x - 1, y, z - 4]];
  set(boiler, 'frg:steam_boiler[facing=south]');
  stand(x + 0.5, y, z - 1.2, 180, 30);
  lay(smelter, 'steam_alloy_smelter');
  lay(compressor, 'steam_compressor');
  wait(5);
  const faces = [smelter, compressor].map((at) => /facing[^a-z]*(\w+)/.exec(game.block(at))?.[1]);
  check('a fornalha de ligas e o compressor vao ao chao de frente para quem os poe', faces.join() === 'south,south', faces);
  stand(x + 0.5, y, z - 0.8, 180, 30);
  brew(smelter, ['glass_dust', 'ball_mold'], 'glass_tube', TUBES, TUBES * 162);
  brew(compressor, ['chipboard_composite'], 'wood_plate', 4, 4 * 202);
  picture('machines');

  // Valvulas, eixo e o braco mecanico.
  stand(x + 0.5, y, z + 1.5);
  make('red_alloy_wire', 2 * TUBES);
  make('electron_tube', TUBES);
  make('steel_shaft');
  make('steel_cogwheel', 3);
  make('hand_crank', 2);
  const [andesite, shadow] = [[x + 3, y, z + 1], [x + 3, y, z]];
  need(['minecraft:stripped_oak_log', 0], ['wrought_iron_plate', 1], ['black_steel_plate', 1]);
  for (const log of [andesite, shadow]) set(log, 'minecraft:stripped_oak_log');
  poke(andesite, 'wrought_iron_plate', 'west');
  poke(shadow, 'black_steel_plate', 'west');
  for (const at of [andesite, shadow]) { hold(AXE); call(['break', ...at]); }
  game.until(() => count('andesite_casing') === 1 && count('shadow_steel_casing') === 1, 20);
  for (const at of [andesite, shadow]) { stand(at[0] + 0.5, y, at[2] + 0.5); }
  stand(x + 0.5, y, z + 1.5);
  check('as duas carcacas saem com o machado', count('andesite_casing') === 1 && count('shadow_steel_casing') === 1);
  for (const part of ['depot', 'brass_hand', 'deployer']) make(part);
  drop(CHISEL, MORTAR);
  const [depot, arm, side] = [[x - 4, y, z - 1], [x - 4, y + 2, z - 1], [x - 4, y + 2, z]];
  stand(x - 2.4, y, z + 0.6);
  lay(depot, 'depot');
  // Prende-se a uma pedra atras dele: do chao nao se ve o topo de uma embaixo.
  set([x - 4, y + 2, z - 2], 'minecraft:stone');
  stand(x - 3.5, y, z + 1.6, 180, -20);
  lay(arm, 'deployer');
  set([x - 4, y + 2, z - 2], 'minecraft:air');
  poke(arm, 'hand_crank', 'south');
  need(['gold_plate', 1], ...ASSEMBLY.map((step) => [step, 3]));
  stand(x - 2.2, y, z + 0.8);
  poke(depot, 'gold_plate');
  for (let step = 0; step < 9; step += 1) {
    poke(arm, ASSEMBLY[step % 3], 'east');
    turn(side, 40);
  }
  poke(depot);
  check('o braco monta o mecanismo de precisao', count('precision_mechanism') === 1, read(depot, 'Items'));
  picture('deployer');
  poke(arm, undefined, 'east');
  drop(...ASSEMBLY, 'gold_plate');

  // A prensa, sobre a bacia e a forja acesa.
  stand(x + 0.5, y, z + 1.5);
  for (const part of ['basin', 'fluid_pipe', 'steel_mechanical_pump', 'ulv_machine_casing', 'vacuum_chamber']) make(part);
  drop(FILE, SAW, AXE, 'copper_plate');
  const [forge, basin, press, cog, crank] = [[x + 4, y - 1, z - 2], [x + 4, y, z - 2], [x + 4, y + 2, z - 2], [x + 3, y + 2, z - 2], [x + 3, y + 3, z - 2]];
  set([x + 4, y - 2, z - 2], 'minecraft:stone');
  set(forge, `frg:charcoal_forge[lit=true]{DataVersion:1,Temperature:1300000,BurnTemperature:1350000,BurnTicks:1800,Lit:1b,Fuel:[${Array(5).fill('"minecraft:charcoal"').join(',')}]}`);
  // De um degrau, para ver o topo da roda.
  command(`fill ${x + 2} ${y} ${z} ${x + 3} ${y + 1} ${z} minecraft:stone`);
  stand(x + 3, y + 2, z + 0.4);
  lay(basin, 'basin');
  set([x + 4, y + 1, z - 2], 'minecraft:stone');
  lay(press, 'vacuum_chamber');
  set([x + 3, y + 1, z - 2], 'minecraft:stone');
  hold('steel_cogwheel');
  call(['interact', x + 3, y + 1, z - 2, 'up']);
  wait(4);
  for (const under of [[x + 4, y + 1, z - 2], [x + 3, y + 1, z - 2]]) set(under, 'minecraft:air');
  poke(cog, 'hand_crank');
  poke(press, WRENCH, 'south');
  const built = [basin, press, cog, crank].map((at) => /"block":"([^"]+)/.exec(game.block(at))?.[1]);
  check('bacia, prensa, roda e manivela se montam na mao', built.join() === 'frg:basin,frg:vacuum_chamber,frg:steel_cogwheel,frg:hand_crank' && /axis[^a-z]*y/.test(game.block(cog)), built);
  for (let bucket = 0; bucket < RUBBER / 4; bucket += 1) {
    need(['vulcanized_latex_bucket', 1]);
    poke(basin, 'vulcanized_latex_bucket');
    turn(crank, 4 * 188);
  }
  picture('press');
  poke(basin);
  check('tres baldes de latex vulcanizado dao doze borrachas cruas', count('raw_rubber') === RUBBER, count('raw_rubber'));

  // Lingotes, placas, cabos e a carcaca.
  drop('minecraft:bucket');
  need(['sulfur_powder', 16]);
  stand(x + 0.5, y, z - 0.8, 180, 30);
  brew(smelter, ['sulfur_powder', 'raw_rubber'], 'rubber_ingot', 4, 4 * 102);
  brew(smelter, ['rubber_ingot', 'plate_mold'], 'rubber_plate', 2, 30);
  stand(x + 0.5, y, z + 1.5);
  make('tin_wire', 2);
  make('tin_cable', 2);
  make('lv_machine_casing');
  make('lv_machine_hull');
  check('a primeira carcaca de maquina de baixa tensao, sem receber nada do que a fatia ensina', count('lv_machine_hull') === 1);
  lay([x + 1, y, z], 'lv_machine_hull');
  command('gamemode creative');
  stand(x + 0.5, y + 3, z + 4.6, 180, 35);
  wait(20);
  picture('all');
}, { draws: true });
