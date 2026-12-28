// A forca da manivela, no jogo de verdade: carcacas, eixo e roda dentada, prensa sobre a bacia
// quente e o braco mecanico montando o mecanismo de precisao. Grava imagens.
// Uso: node tools/ingame/press.mjs PASTA_DA_BUILD [--world NOME]
// PASTA_DA_BUILD e a que o native-build criou, com horizon-client, horizon-ctl e o mod.
import { join } from 'node:path';
import { play } from './harness.mjs';

const [CRANK, SHAFT, COG] = ['frg:hand_crank', 'frg:steel_shaft', 'frg:steel_cogwheel'];
const [BASIN, PRESS, DEPOT, ARM, FORGE] = ['frg:basin', 'frg:vacuum_chamber', 'frg:depot', 'frg:deployer', 'frg:charcoal_forge'];
const [WRENCH, RUBBER, LATEX, BUCKET] = ['frg:copper_wrench', 'frg:raw_rubber', 'frg:vulcanized_latex', 'frg:vulcanized_latex_bucket'];
const [PLATE, UNFINISHED, MECHANISM] = ['frg:gold_plate', 'frg:incomplete_precision_mechanism', 'frg:precision_mechanism'];
const STEPS = ['frg:gold_small_spring', 'frg:brass_small_gear', 'frg:wrought_iron_bolt'];
const LOG = 'minecraft:stripped_oak_log';
const [BOARD, HALF_TUBE, TUBE] = ['frg:resin_circuit_board', 'frg:unfinished_vacuum_tube', 'frg:vacuum_tube'];
const TUBE_STEPS = ['frg:steel_bolt', 'frg:copper_wire', 'frg:copper_wire', 'frg:glass_tube'];
/** Descida da cabeca da prensa, e o trabalho dela com a borracha e com a valvula. */
const [FALL, WORK, SUCK] = [20, 145, 49];

await play('press', (game, pos) => {
  const { call, check, command, count, wait } = game;
  const [x, y, z] = pos;
  const set = (at, block) => { command(`setblock ${at.join(' ')} ${block}`); wait(2); };
  const picture = (what) => call(['screenshot', join(game.home, `press-${what}-${game.stamp}.png`)]);
  const read = (at, path = '') => (command(`data get block ${at.join(' ')} ${path}`).chat ?? []).join(' ').match(/block data: (.*)/)?.[1];
  const number = (at, path) => Number(/^-?\d+/.exec(read(at, path) ?? '')?.[0] ?? NaN);
  const merge = (at, data) => { command(`data merge block ${at.join(' ')} ${data}`); wait(2); };
  const poke = (at, item, face = 'up') => { call(['select', item ?? game.emptySlot()]); call(['interact', ...at, face]); wait(4); };
  const stand = (...to) => { command(`tp @s ${to.join(' ')}`); wait(5); };
  const spins = (at) => /turning[^a-z]*true/.test(game.block(at));
  /** Segura a manivela por `ticks` do mundo, como quem clica sem parar. */
  const turn = (at, ticks) => { merge(at, `{InUse:${ticks}}`); game.sprint(ticks + 2); };

  // Carcacas: a chapa na tora descascada.
  command('gamemode survival');
  const [log, dark] = [[x + 3, y, z - 3], [x + 3, y, z - 4]];
  set(log, LOG);
  set(dark, 'minecraft:stripped_warped_stem');
  stand(x + 1.5, y, z - 3);
  game.give(['frg:wrought_iron_plate', 2], ['frg:black_steel_plate', 1], [WRENCH, 1], [CRANK, 2], [BUCKET, 1]);
  poke(log, 'frg:wrought_iron_plate', 'west');
  poke(dark, 'frg:black_steel_plate', 'west');
  check('a chapa de ferro forjado e a de aco negro revestem a tora descascada', game.block(log).includes('frg:andesite_casing') && game.block(dark).includes('frg:shadow_steel_casing')
    && count('frg:wrought_iron_plate') === 1 && count('frg:black_steel_plate') === 0, { ferro: count('frg:wrought_iron_plate'), negro: count('frg:black_steel_plate') });
  poke(log, 'frg:wrought_iron_plate', 'west');
  check('em outro bloco a chapa nao faz nada', count('frg:wrought_iron_plate') === 1 && game.block(log).includes('frg:andesite_casing'));

  // A prensa: forja no piso, bacia em cima, prensa dois blocos acima, roda ao lado.
  const [forge, basin, press, cog, crank, low] = [[x, y - 1, z], [x, y, z], [x, y + 2, z], [x + 1, y + 2, z], [x + 1, y + 3, z], [x + 1, y + 1, z]];
  set([x, y - 2, z], 'minecraft:stone');
  const heat = (degrees, burns = 1350) => set(forge, `${FORGE}[lit=true]{DataVersion:1,Temperature:${degrees}000,BurnTemperature:${burns}000,BurnTicks:1800,Lit:1b,Fuel:[${Array(4).fill('"minecraft:charcoal"').join(',')}]}`);
  for (const [at, block] of [[basin, BASIN], [press, PRESS], [cog, `${COG}[axis=y]`], [low, `${SHAFT}[axis=y]`]]) set(at, block);
  // De um degrau de dois blocos, para ver o topo de tudo.
  command(`fill ${x + 1} ${y} ${z + 2} ${x + 2} ${y + 1} ${z + 3} minecraft:stone`);
  const perch = [x + 1.6, y + 2, z + 2.4];
  stand(...perch);
  poke(cog, CRANK);
  check('a manivela se prende no topo da roda dentada', game.block(crank).includes(CRANK) && /facing[^a-z]*up/.test(game.block(crank)) && count(CRANK) === 1, game.block(crank).slice(0, 160));
  poke(basin, BUCKET);
  check('a bacia recebe um balde de latex vulcanizado', number(basin, 'fluids[0].Amount') === 1000 && count('minecraft:bucket') === 1, read(basin, 'fluids[0]'));
  poke(basin, 'frg:wrought_iron_plate');
  check('e diz quanto tem', !!game.message(/Basin: 1000 of 1000 mB/));
  command('tick freeze');
  poke(crank);
  const held = number(crank, 'InUse');
  command('tick unfreeze');
  // Ler tres blocos leva mais que um clique: segura a manivela um pouco mais.
  merge(crank, '{InUse:60}');
  const moves = [cog, low, crank].map(spins);
  picture('turning');
  game.until(() => !spins(cog), 100);
  check('cada clique gira por dez ticks a roda, o eixo e a manivela', held === 10 && moves.every(Boolean) && ![cog, low, crank].some(spins), { ticks: held, girando: moves });

  // Sem pressao ou sem calor, nada acontece.
  heat(1300);
  turn(crank, 60);
  const idle = read(press, 'Depth');
  poke(press, WRENCH, 'south');
  const said = game.message(/Now pressurizing/)?.[0];
  check('ela comeca puxando o ar, e a chave de boca a faz apertar', (idle ?? '0') === '0' && number(press, 'Presses') === 1 && !!said && /damage/.test(game.slots().find((seen) => seen.item === WRENCH)?.components ?? ''), { parada: idle ?? 'nada', mensagem: said });
  // Com o fogo em 1350 ela passaria dos 533 graus em poucos ticks.
  heat(500, 500);
  turn(crank, 30);
  const cold = number(press, 'Depth');
  check('com a bacia morna ela nao desce', cold === 0 && number(basin, 'fluids[0].Amount') === 1000, cold);
  heat(1300);
  const now = () => { command('time query gametime'); wait(2); return Number(game.message(/time is (\d+)/i)?.[1]); };
  turn(crank, FALL + 60);
  const half = { fundo: number(press, 'Depth'), falta: number(press, 'Left'), mb: number(basin, 'fluids[0].Amount') };
  call(['look-at', x + 0.5, y + 1.6, z + 0.5]);
  wait(5);
  picture('pressing');
  check('aquecida, a cabeca desce e trabalha', half.fundo === 20 && half.falta > 70 && half.falta < 100 && half.mb === 1000 && /down[^a-z]*true/.test(game.block(press)), half);
  wait(40);
  check('sem manivela, ela para no meio', number(press, 'Left') === half.falta, number(press, 'Left'));
  poke(press, WRENCH, 'south');
  check('e a chave nao troca o modo com ela embaixo', number(press, 'Presses') === 1);
  game.reopen();
  const kept = { fundo: number(press, 'Depth'), falta: number(press, 'Left') };
  check('mundo reaberto, o trabalho continua de onde parou', kept.fundo === 20 && kept.falta === half.falta, kept);
  heat(1300);
  turn(crank, half.falta - 5);
  const early = read(basin, 'Items') ?? '';
  turn(crank, 10);
  const late = { itens: read(basin, 'Items'), mb: number(basin, 'fluids[0].Amount') };
  check(`depois de ${FALL} ticks descendo e ${WORK} apertando, 250 mB dao uma borracha crua`, !/raw_rubber/.test(early) && /raw_rubber/.test(late.itens ?? '') && late.mb === 750, late);
  turn(crank, 3 * (2 * FALL + WORK) + 40);
  const all = { itens: read(basin, 'Items'), mb: number(basin, 'fluids[0].Amount') };
  check('o balde inteiro da quatro', /count: 4/.test(all.itens ?? '') && !(all.mb > 0), all);
  stand(...perch);
  poke(basin);
  check('de mao vazia, a borracha sai', count(RUBBER) === 4 && !/raw_rubber/.test(read(basin, 'Items') ?? ''), count(RUBBER));

  // Peso demais: seis prensas em tres rodas pedem 96 de 64.
  const far = z - 3;
  for (const dx of [-5, -4, -3]) {
    set([x + dx, y + 1, far], `${COG}[axis=y]`);
    for (const dz of [-1, 1]) set([x + dx, y + 1, far + dz], PRESS);
  }
  const strong = [x - 4, y + 2, far];
  set(strong, `${CRANK}[facing=up]`);
  set([x - 2, y, far], 'minecraft:stone');
  set([x - 2, y + 1, far], 'minecraft:stone');
  stand(x - 1.5, y + 2, far + 0.5);
  poke(strong);
  wait(3);
  const stuck = { girou: spins([x - 4, y + 1, far]), aviso: game.message(/Too heavy for the crank/)?.[0] };
  picture('overloaded');
  for (const dz of [-1, 1]) set([x - 5, y + 1, far + dz], 'minecraft:air');
  wait(20);
  poke(strong);
  // Ler as tres rodas leva mais que os dez ticks do clique.
  merge(strong, '{InUse:60}');
  const freed = [-5, -4, -3].map((dx) => spins([x + dx, y + 1, far]));
  check('seis prensas pesam demais para uma manivela, e quatro nao', !stuck.girou && !!stuck.aviso && freed.every(Boolean), { seis: stuck, quatro: freed });
  command(`fill ${x - 5} ${y} ${far - 1} ${x - 2} ${y + 2} ${far + 1} minecraft:air`);

  // O braco mecanico, com a manivela de lado.
  const [depot, arm, side] = [[x - 3, y, z], [x - 3, y + 2, z], [x - 3, y + 2, z + 1]];
  for (const [at, block] of [[depot, DEPOT], [arm, `${ARM}[facing=north]`]]) set(at, block);
  stand(x - 1.2, y, z + 2);
  poke(arm, CRANK, 'south');
  check('a manivela se prende no lado do braco', game.block(side).includes(CRANK) && /facing[^a-z]*south/.test(game.block(side)), game.block(side).slice(0, 160));
  game.give([PLATE, 2], ...STEPS.map((step) => [step, 4]));
  poke(depot, PLATE);
  check('o suporte leva uma chapa de cada vez', count(PLATE) === 1 && /gold_plate/.test(read(depot, 'Items') ?? '') && /full[^a-z]*true/.test(game.block(depot)), read(depot, 'Items'));
  const hold = (item) => { command(`item replace block ${arm.join(' ')} container.0 with ${item ?? 'minecraft:air'}`); wait(2); };
  poke(arm, STEPS[1], 'east');
  turn(side, 40);
  const wrong = read(depot, 'Items') ?? '';
  check('fora de ordem, o braco nao aplica nada', /gold_plate/.test(wrong) && /count: 4/.test(read(arm, 'Items') ?? ''), { suporte: wrong, braco: read(arm, 'Items') });
  poke(arm, STEPS[0], 'east');
  check('o braco troca o que segura', count(STEPS[1]) === 4 && count(STEPS[0]) === 0 && !!game.message(/Held by the arm: 4/), { devolveu: count(STEPS[1]) });
  merge(side, '{InUse:14}');
  game.until(() => /down[^a-z]*true/.test(game.block(arm)), 20);
  picture('deployer');
  game.until(() => !(number(side, 'InUse') > 0));
  turn(side, 30);
  const first = read(depot, 'Items') ?? '';
  check('a primeira aplicacao comeca o mecanismo, e gasta uma mola', first.includes(UNFINISHED) && /damage": 8/.test(first) && /count: 3/.test(read(arm, 'Items') ?? ''), { suporte: first, braco: read(arm, 'Items') });
  const seen = [];
  for (let step = 1; step < 9; step += 1) {
    hold(STEPS[step % 3]);
    turn(side, 40);
    seen.push(/damage": (\d)/.exec(read(depot, 'Items') ?? '')?.[1] ?? 'pronto');
    if (step === 4) { poke(depot); poke(depot, UNFINISHED); }
  }
  check('nove aplicacoes, em tres voltas, dao o mecanismo de precisao', seen.join() === '7,6,5,4,3,2,1,pronto' && (read(depot, 'Items') ?? '').includes(MECHANISM), { faltam: seen, suporte: read(depot, 'Items') });
  picture('mechanism');
  poke(depot);
  check('de mao vazia, ele sai do suporte', count(MECHANISM) === 1 && count(UNFINISHED) === 0 && /full[^a-z]*false/.test(game.block(depot)), { mecanismos: count(MECHANISM) });

  // A valvula a vacuo: quatro pecas no suporte, e o ar puxado na bacia, sem calor.
  game.give([BOARD, 1]);
  poke(depot, BOARD);
  const left = [];
  for (const step of TUBE_STEPS) {
    hold(step);
    turn(side, 40);
    left.push(/damage": (\d)/.exec(read(depot, 'Items') ?? '')?.[1] ?? '?');
  }
  check('o braco aplica pino, dois fios e o vidro na placa de resina', left.join() === '4,3,2,1' && (read(depot, 'Items') ?? '').includes(HALF_TUBE), { faltam: left, suporte: read(depot, 'Items') });
  hold('frg:glass_tube');
  turn(side, 40);
  check('o passo que falta nao e do braco', /damage": 1/.test(read(depot, 'Items') ?? '') && /glass_tube/.test(read(arm, 'Items') ?? ''), read(depot, 'Items'));
  hold();
  poke(depot);
  set(forge, 'minecraft:stone');
  stand(...perch);
  poke(basin, HALF_TUBE);
  check('a valvula inacabada entra na bacia', count(HALF_TUBE) === 0 && (read(basin, 'Items') ?? '').includes(HALF_TUBE), read(basin, 'Items'));
  turn(crank, FALL + SUCK + 20);
  check('apertando, a prensa nao mexe nela', number(press, 'Depth') === 0 && (read(basin, 'Items') ?? '').includes(HALF_TUBE), { fundo: number(press, 'Depth') });
  poke(press, WRENCH, 'south');
  turn(crank, FALL + SUCK - 8);
  const airy = read(basin, 'Items') ?? '';
  picture('vacuum');
  turn(crank, 12);
  const sealed = read(basin, 'Items') ?? '';
  check(`puxando o ar por ${SUCK} ticks, sem calor, ela vira uma valvula a vacuo`, number(press, 'Presses') === 0 && airy.includes(HALF_TUBE) && sealed.includes(TUBE) && !sealed.includes(HALF_TUBE), { antes: airy, depois: sealed });
  poke(basin);
  check('de mao vazia, a valvula sai da bacia', count(TUBE) === 1 && !(read(basin, 'Items') ?? '').includes(TUBE), count(TUBE));
  stand(x - 1.2, y, z + 2);

  // Quebrados, devolvem o que guardavam. A picareta precisa de um lugar na barra.
  for (const item of [...STEPS, RUBBER, MECHANISM, TUBE]) command(`clear @s ${item}`);
  game.give(['minecraft:iron_pickaxe', 1]);
  poke(depot, PLATE);
  call(['select', 'minecraft:iron_pickaxe']);
  call(['break', ...depot]);
  check('o suporte quebrado solta a peca', !!game.until(() => game.owned(DEPOT) === 1 && game.owned(PLATE) === 1), { suportes: game.owned(DEPOT), chapas: game.owned(PLATE) });

  // Uma imagem de perto de tudo, de dia.
  command('gamemode creative');
  set(depot, DEPOT);
  stand(x - 0.5, y + 1, z + 4.4);
  call(['look-at', x - 0.8, y + 1.5, z + 0.5]);
  wait(10);
  picture('overview');
  command('clear @s');
  for (const item of [CRANK, SHAFT, COG, BASIN, PRESS, DEPOT, ARM, 'frg:andesite_casing', 'frg:shadow_steel_casing', 'frg:ulv_machine_casing', RUBBER, UNFINISHED, MECHANISM, BOARD, HALF_TUBE, TUBE]) call(['give', item, 1]);
  call(['open-inventory']);
  wait(10);
  picture('items');
  call(['close']);
}, { draws: true });
