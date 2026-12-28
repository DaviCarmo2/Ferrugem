// Da resina pegajosa a trefila, no jogo de verdade: a cola que a prensa tira na bacia quente, a
// bomba que a leva ao bocal, o circuito montado pelo braco e pelo bocal, e a bancada. Grava imagens.
// Uso: node tools/ingame/circuit.mjs PASTA_DA_BUILD [--world NOME]
// PASTA_DA_BUILD e a que o native-build criou, com horizon-client, horizon-ctl e o mod.
import { join } from 'node:path';
import { RECIPES, full } from './bench.mjs';
import { play } from './harness.mjs';

const [CRANK, COG] = ['frg:hand_crank', 'frg:steel_cogwheel'];
const [BASIN, PRESS, PUMP, SPOUT, DEPOT, ARM, FORGE] = ['basin', 'vacuum_chamber', 'steel_mechanical_pump', 'spout', 'depot', 'deployer', 'charcoal_forge'].map(full);
const [RESIN, WRENCH, GLUE, GLUE_BUCKET, BUCKET] = ['frg:sticky_resin', 'frg:copper_wrench', 'frg:glue', 'frg:glue_bucket', 'minecraft:bucket'];
const [BOARD, HALF, CIRCUIT, PLATE] = ['resin_printed_circuit_board', 'unfinished_basic_electronic_circuit', 'basic_electronic_circuit', 'steel_plate'].map(full);
const PARTS = ['resistor', 'resistor', 'vacuum_tube', 'vacuum_tube', 'electron_tube'].map(full);
/** Descida da prensa, trabalho dela com a resina, e o que a bomba leva por tick. */
const [FALL, WORK, FLOW] = [20, 241, 16];

await play('circuit', (game, pos) => {
  const { call, check, command, count, wait } = game;
  const [x, y, z] = pos;
  const set = (at, block) => { command(`setblock ${at.join(' ')} ${block}`); wait(2); };
  const picture = (what) => call(['screenshot', join(game.home, `circuit-${what}-${game.stamp}.png`)]);
  const read = (at, path = '') => (command(`data get block ${at.join(' ')} ${path}`).chat ?? []).join(' ').match(/block data: (.*)/)?.[1];
  const number = (at, path) => Number(/^-?\d+/.exec(read(at, path) ?? '')?.[0] ?? 0);
  const glue = (at) => { const said = read(at, 'fluids[0]') ?? ''; return said.includes(GLUE) ? Number(/Amount: ?(\d+)/.exec(said)?.[1] ?? 0) : 0; };
  const items = (at) => read(at, 'Items') ?? '';
  const poke = (at, item, face = 'up') => { call(['select', item ?? game.emptySlot()]); call(['interact', ...at, face]); wait(4); };
  const stand = (...to) => { command(`tp @s ${to.join(' ')}`); wait(5); };
  /** Segura a manivela por `ticks` do mundo, como quem clica sem parar. */
  const turn = (at, ticks) => { command(`data merge block ${at.join(' ')} {InUse:${ticks}}`); game.sprint(ticks + 2); };
  const facing = (at) => /facing[^a-z]*(north|south|east|west)/.exec(game.block(at))?.[1];

  // A forja em um degrau de pedra, a bacia em cima dela, a prensa dois blocos acima. Ao lado, a
  // bomba e o bocal, que fica dois blocos acima do suporte.
  command('gamemode survival');
  command(`fill ${x - 1} ${y} ${z - 1} ${x + 1} ${y + 1} ${z + 1} minecraft:stone`);
  const [forge, basin, press] = [[x, y + 1, z], [x, y + 2, z], [x, y + 4, z]];
  const [pump, spout, below] = [[x + 1, y + 2, z], [x + 2, y + 2, z], [x + 2, y, z]];
  const [pressCrank, pumpCrank] = [[x - 1, y + 5, z], [x + 2, y + 3, z]];
  const heat = (degrees, burns = degrees) => set(forge, `${FORGE}[lit=true]{DataVersion:1,Temperature:${degrees}000,BurnTemperature:${burns}000,BurnTicks:1800,Lit:1b,Fuel:[${Array(4).fill('"minecraft:charcoal"').join(',')}]}`);
  for (const [at, block] of [[basin, BASIN], [press, PRESS], [[x - 1, y + 4, z], `${COG}[axis=y]`], [pressCrank, `${CRANK}[facing=up]`],
    [pump, `${PUMP}[facing=east]`], [spout, SPOUT], [below, DEPOT], [[x + 1, y + 3, z], `${COG}[axis=x]`], [pumpCrank, `${CRANK}[facing=east]`]]) set(at, block);
  game.give([RESIN, 2], [WRENCH, 1], [BUCKET, 1], ['minecraft:stick', 1]);
  const perch = [x + 0.5, y + 2, z + 1.7];
  stand(...perch);
  poke(basin, 'minecraft:stick');
  poke(basin, RESIN);
  check('a bacia leva a pilha de resina, e nada que ela nao use', count(RESIN) === 0 && count('minecraft:stick') === 1 && /sticky_resin/.test(items(basin)) && /count: 2/.test(items(basin)), items(basin));
  heat(300, 300);
  turn(pressCrank, 40);
  check('sem calor, a prensa nao desce', number(press, 'Depth') === 0 && glue(basin) === 0, number(press, 'Depth'));
  heat(1300);
  turn(pressCrank, FALL + WORK - 8);
  const early = glue(basin);
  picture('melting');
  turn(pressCrank, 12);
  check(`em ${FALL} ticks descendo e ${WORK} puxando o ar, uma resina da 100 mB de cola`, early === 0 && glue(basin) === 100 && /count: 1/.test(items(basin)), { antes: early, cola: glue(basin), itens: items(basin) });
  heat(1300);
  turn(pressCrank, 2 * FALL + WORK + 10);
  check('a segunda completa 200 mB, e a bacia fica sem resina', glue(basin) === 200 && !/sticky_resin/.test(items(basin)), { cola: glue(basin), itens: items(basin) });
  poke(basin, BUCKET);
  check('um balde nao leva menos que 1000 mB', count(BUCKET) === 1 && glue(basin) === 200, glue(basin));

  // A bomba.
  turn(pumpCrank, 5);
  const [left, sent] = [glue(basin), glue(spout)];
  check(`a bomba leva ${FLOW} mB por tick da bacia ao bocal, sem perder nada`, left + sent === 200 && sent >= 4 * FLOW && sent <= 6 * FLOW, { bacia: left, bocal: sent });
  picture('pump');
  poke(pump, WRENCH, 'south');
  turn(pumpCrank, 20);
  check('a chave de boca a vira, e a cola volta', facing(pump) === 'west' && glue(basin) === 200 && glue(spout) === 0, { lado: facing(pump), bacia: glue(basin) });
  poke(pump, WRENCH, 'south');
  turn(pumpCrank, 20);
  check('virada de novo, o bocal fica com toda a cola', facing(pump) === 'east' && glue(spout) === 200 && glue(basin) === 0, { bocal: glue(spout), bacia: glue(basin) });
  poke(spout, 'minecraft:stick', 'south');
  check('o bocal diz quanto tem', !!game.message(/Spout: 200 of 1000 mB of glue/), game.message(/Spout.*/)?.[0]);

  // O braco, em outro suporte.
  const [depot, arm, side] = [[x + 5, y, z], [x + 5, y + 2, z], [x + 5, y + 2, z + 1]];
  for (const [at, block] of [[depot, DEPOT], [arm, `${ARM}[facing=north]`], [side, `${CRANK}[facing=south]`]]) set(at, block);
  const hold = (item) => { command(`item replace block ${arm.join(' ')} container.0 with ${item ?? 'minecraft:air'}`); wait(2); };
  const damage = (at) => /damage": ?(\d)/.exec(items(at))?.[1] ?? '?';
  stand(x + 3.6, y, z + 2);
  game.give([BOARD, 2]);
  /** Aplica cada peca de `parts`, na ordem, e diz o que falta depois de cada uma. */
  const apply = (parts) => parts.map((part) => { hold(part); turn(side, 40); return damage(depot); });
  poke(depot, BOARD);
  const steps = apply(PARTS);
  check('o braco poe dois resistores, duas valvulas a vacuo e uma eletronica', steps.join() === '6,5,4,3,2' && items(depot).includes(HALF), { faltam: steps, suporte: items(depot) });
  apply([PLATE]);
  check('antes da cola, a chapa nao entra', damage(depot) === '2' && /steel_plate/.test(items(arm)), damage(depot));
  poke(depot);
  poke(below, HALF);
  const pouring = game.until(() => /pours[^a-z]*true/.test(game.block(spout)), 20);
  picture('pouring');
  game.until(() => damage(below) === '1');
  check('o bocal derrama 50 mB no circuito', !!pouring && damage(below) === '1' && glue(spout) === 150, { jorrou: !!pouring, falta: damage(below), bocal: glue(spout) });
  wait(30);
  check('e so uma vez', glue(spout) === 150 && /pours[^a-z]*false/.test(game.block(spout)), glue(spout));
  poke(below);
  poke(depot, HALF);
  apply([PLATE]);
  check('a chapa de aco fecha o circuito basico', items(depot).includes(CIRCUIT) && !items(depot).includes(HALF), items(depot));
  poke(depot);
  picture('circuit');
  // O segundo, sem parar em cada passo.
  poke(depot, BOARD);
  apply(PARTS);
  poke(depot);
  poke(below, HALF);
  game.until(() => damage(below) === '1');
  wait(10);
  poke(below);
  poke(depot, HALF);
  apply([PLATE]);
  poke(depot);
  check('o segundo circuito gasta mais 50 mB', count(CIRCUIT) === 2 && glue(spout) === 100, { circuitos: count(CIRCUIT), bocal: glue(spout) });
  game.reopen();
  check('mundo reaberto, o bocal guarda a cola', glue(spout) === 100, glue(spout));

  // Com balde, o bocal enche e esvazia inteiro.
  stand(x + 3.4, y + 1, z + 1.6);
  command(`setblock ${x + 3} ${y} ${z + 1} minecraft:stone`);
  command(`data merge block ${spout.join(' ')} {fluids:[{Fluid:"${GLUE}",Amount:1000}]}`);
  wait(3);
  stand(x + 3.5, y + 1, z + 1.6);
  poke(spout, BUCKET, 'south');
  const taken = { baldes: count(GLUE_BUCKET), bocal: glue(spout) };
  poke(spout, GLUE_BUCKET, 'south');
  check('o balde leva a cola do bocal e a devolve', taken.baldes === 1 && taken.bocal === 0 && glue(spout) === 1000 && count(BUCKET) === 1, { ...taken, depois: glue(spout) });

  // A trefila, na bancada, com os dois circuitos.
  const bench = [x + 4, y, z - 3];
  set(bench, 'minecraft:crafting_table');
  stand(x + 3.5, y, z - 1.6);
  for (const item of [RESIN, WRENCH, BUCKET, 'minecraft:stick']) command(`clear @s ${item}`);
  const [, grid] = RECIPES.wiremill;
  game.give(...grid.filter(([item]) => full(item) !== CIRCUIT).map(([item, slots]) => [full(item), slots.length]));
  game.click(bench);
  wait(4);
  for (const [item, slots] of grid) game.fill(full(item), slots);
  picture('wiremill');
  game.craft();
  check('quatro motores, dois cabos, a carcaca e os dois circuitos dao a trefila', count('frg:wiremill') === 1 && count(CIRCUIT) === 0, { trefilas: count('frg:wiremill'), circuitos: count(CIRCUIT) });

  // Tudo de perto, e os itens.
  command('gamemode creative');
  set(below, DEPOT);
  stand(x + 2.6, y + 2, z + 4.4);
  call(['look-at', x + 1.6, y + 2.4, z + 0.5]);
  wait(10);
  picture('overview');
  command('clear @s');
  for (const item of [PUMP, SPOUT, 'frg:fluid_tank', GLUE_BUCKET, RESIN, 'frg:resistor', BOARD, HALF, CIRCUIT, 'frg:wiremill']) call(['give', item, 1]);
  call(['open-inventory']);
  wait(10);
  picture('items');
  call(['close']);
}, { draws: true });
