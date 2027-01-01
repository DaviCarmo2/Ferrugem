// O alto-forno eletrico, no jogo de verdade: as pecas na bancada, o tijolo de magnesia e a serpentina
// nas maquinas, a estrutura que diz o que falta, a manutencao com as ferramentas do inventario, a
// energia de quatro turbinas por duas portas, e a safira que vira aluminio dentro de um bau. Grava
// imagens.
// Uso: node tools/ingame/blast.mjs PASTA_DA_BUILD [--world NOME]
// PASTA_DA_BUILD e a que o native-build criou, com horizon-client, horizon-ctl e o mod.
import { join } from 'node:path';
import { RECIPES, WRENCH, full } from './bench.mjs';
import { play } from './harness.mjs';

const ORDER = ['copper_crowbar', 'mixer', 'invar_frame', 'heatproof_machine_casing', 'lv_energy_hatch', 'steel_crate', 'maintenance_hatch', 'lv_muffler_hatch', 'electric_blast_furnace', 'aluminium_ingot'];
/** As ferramentas da manutencao, na ordem em que a porta guarda os consertos. */
const TOOLS = [WRENCH, 'copper_screwdriver', 'wooden_mallet', 'stone_hammer', 'copper_wire_cutter', 'copper_crowbar'].map(full);
const STICK = 'minecraft:stick';
const GEM = 'frg:sapphire';
const NUGGET = 'frg:aluminium_nugget';
const FIRST = 300;
/** Cada ferramenta feita. */
const SOUND = 63;

await play('blast', (game, [x, y, z]) => {
  const { call, check, command, count, wait } = game;
  const set = (at, block) => { command(`setblock ${at.join(' ')} ${block}`); wait(2); };
  const picture = (what) => call(['screenshot', join(game.home, `blast-${what}-${game.stamp}.png`)]);
  /** Uma imagem do mundo, sem a barra nem as mensagens por cima. */
  const view = (what) => { call(['key', 'f1', 'tap']); wait(5); picture(what); call(['key', 'f1', 'tap']); wait(5); };
  const read = (at, path) => (command(`data get block ${at.join(' ')} ${path}`).chat ?? []).join(' ').match(/block data: (.*)/)?.[1];
  const number = (at, path) => Number(/-?\d+/.exec(read(at, path) ?? '')?.[0] ?? NaN);
  /** O que ha em cada espaco de um bloco: { espaco: "item,quantos" }. */
  const held = (at) => Object.fromEntries([...(read(at, 'Items') ?? '').matchAll(/\{[^{}]*\}/g)].map(([entry]) => [/Slot: (\d+)/.exec(entry)?.[1], `${/id: "([^"]+)"/.exec(entry)?.[1]},${Number(/count: (\d+)/i.exec(entry)?.[1] ?? 1)}`]));
  const load = (at, slot, item, amount = 1) => command(`item replace block ${at.join(' ')} container.${slot} with ${item} ${amount}`);
  const charge = (at) => command(`data merge block ${at.join(' ')} {Energy:2048}`);
  const steam = (at) => command(`data merge block ${at.join(' ')} {fluids:[{Fluid:"frg:steam",Amount:16000}]}`);
  /** Clica em uma face do bloco com o que houver na mao: a de cima fica tampada na estrutura. */
  const touch = (at, face = 'north') => call(['interact', ...at, face]);
  const put = (item, to) => { call(['click-slot', game.slots().find((seen) => seen.item === item).slot]); call(['click-slot', to]); wait(3); };

  // Da bancada. So o que ela nao faz vem por comando.
  command('gamemode survival');
  const bench = [x - 2, y, z - 2];
  set(bench, 'minecraft:crafting_table');
  command(`tp @s ${x - 1.5} ${y} ${z + 0.2} 180 40`);
  wait(5);
  const broken = [];
  const brought = new Set();
  for (const result of ORDER) {
    const [amount, grid] = RECIPES[result];
    const missing = grid.map(([item, slots]) => [full(item), slots.length - count(full(item))]).filter(([, short]) => short > 0);
    if (missing.length) game.give(...missing);
    for (const [item] of missing) brought.add(item);
    const before = count(full(result));
    game.click(bench);
    wait(4);
    for (const [item, slots] of grid) game.fill(full(item), slots);
    game.craft();
    if (count(full(result)) - before !== amount) broken.push(result);
  }
  const cheated = ORDER.map(full).filter((item) => brought.has(item));
  // A porta de manutencao pede as seis do conserto, a lima e a serra.
  const hatch = [...TOOLS, full('copper_file'), full('copper_saw')];
  const kept = hatch.filter((tool) => count(tool) === 1);
  check('as pecas do forno grande saem da bancada, e as oito ferramentas da porta voltam', !broken.length && !cheated.length && kept.length === hatch.length, { broken, cheated, voltaram: kept.length });
  command('clear @s');
  set(bench, 'minecraft:air');

  // Cada maquina com o que ela faz para o forno. O circuito vai pronto.
  const spot = (dx, dz = -4) => [x + dx, y, z + dz];
  const JOBS = {
    mixer: [spot(-5), 'mixer', {}, [['magnesia'], ['refractory_clay_dust'], ['graphite_dust'], ['sticky_resin', 10]], 9, 'frg:magnesia_refractory_brick_dust,3'],
    tijolo: [spot(-4), 'alloy_smelter', {}, [['magnesia_refractory_brick_dust', 2], ['ingot_mold']], 2, 'frg:magnesia_refractory_brick,2'],
    cuproniquel: [spot(-3), 'alloy_smelter', {}, [['minecraft:copper_ingot'], ['nickel_ingot']], 2, 'frg:cupronickel_ingot,2'],
    invar: [spot(-2), 'alloy_smelter', {}, [['minecraft:iron_ingot', 2], ['nickel_ingot']], 2, 'frg:invar_ingot,3'],
    barro: [spot(-1), 'electric_furnace', {}, [['fire_clay']], 1, 'frg:refractory_clay_dust,1'],
    fio: [spot(0), 'wiremill', { Circuit: 2 }, [['cupronickel_ingot', 2]], 1, 'frg:cupronickel_double_wire,2'],
    'fio fino': [spot(1), 'wiremill', { Circuit: 3 }, [['steel_ingot']], 1, 'frg:steel_fine_wire,8'],
    folha: [spot(2), 'bender', { Circuit: 10 }, [['blue_steel_ingot']], 1, 'frg:blue_steel_foil,4'],
    haste: [spot(3), 'lathe', {}, [['invar_ingot', 2]], 1, 'frg:invar_rod,4'],
    bobina: [spot(4), 'assembler', { Circuit: 1 }, [['magnetic_iron_rod'], ['steel_fine_wire', 16]], 9, 'frg:lv_voltage_coil,1'],
    'safira normal': [spot(5), 'forge_hammer', {}, [['normal_sapphire', 2]], 1, 'frg:sapphire,2'],
    'safira rica': [spot(6), 'forge_hammer', {}, [['rich_sapphire', 2]], 1, 'frg:sapphire,4'],
    chapa: [spot(-5, -2), 'bender', { Circuit: 1 }, [['aluminium_ingot']], 1, 'frg:aluminium_plate,1'],
    serpentina: [spot(-3, -2), 'assembler', {}, [['cupronickel_double_wire', 8], ['blue_steel_foil', 8], ['magnesia_refractory_brick', 4]], 9, 'frg:cupronickel_coil,1'],
  };
  for (const [at, block, nbt, items] of Object.values(JOBS)) {
    set(at, `frg:${block}[facing=south]`);
    if (Object.keys(nbt).length) command(`data merge block ${at.join(' ')} {${Object.entries(nbt).map(([name, value]) => `${name}:${value}`).join()}}`);
    items.forEach(([item, amount = 1], slot) => load(at, slot, full(item), amount));
  }
  const poor = spot(1, -2);
  set(poor, 'frg:forge_hammer[facing=south]');
  load(poor, 0, 'frg:poor_sapphire', 6);
  // O extrator, encostado na montadora, passa a ela a liga de estanho derretida.
  const extractor = spot(-2, -2);
  set(extractor, 'frg:extractor[facing=south]');
  load(extractor, 0, 'frg:tin_alloy_ingot');
  // O forno de coque inteiro, atras de tudo.
  const oven = [x + 4, y, z + 2];
  command(`fill ${oven[0] - 1} ${y - 1} ${oven[2]} ${oven[0] + 1} ${y + 1} ${oven[2] + 2} frg:coke_oven_bricks`);
  set([oven[0], y, oven[2] + 1], 'minecraft:air');
  set(oven, 'frg:coke_oven[facing=north]');
  load(oven, 0, 'frg:fullers_earth_dust', 14);
  command(`tp @s ${x + 0.5} ${y + 1} ${z - 0.5} 180 35`);
  wait(5);
  const all = [...Object.values(JOBS).map(([at]) => at), extractor, poor];
  // Uma carga dura 68 ticks a 30 EU. Parado, o mundo nao a gasta enquanto as outras se enchem.
  command('tick freeze');
  for (let round = 0; round < 14; round += 1) { all.forEach(charge); game.sprint(60); if (round === 1) view('machines'); }
  command('tick unfreeze');
  const wrong = Object.entries(JOBS).map(([name, [at, , , , output, made]]) => [name, held(at)[output], made]).filter(([, got, made]) => got !== made);
  check('as catorze receitas novas dao o que a referencia diz', !wrong.length, wrong);
  check('o molde de lingote fica na fornalha', held(JOBS.tijolo[0])[1] === 'frg:ingot_mold,1' && !held(JOBS.tijolo[0])[0], held(JOBS.tijolo[0]));
  const gems = Number((held(poor)[1] ?? ',0').split(',')[1]);
  check('a safira pobre so da a pedra em parte das vezes', gems <= 6 && !held(poor)[0], gems);
  check('treze pos de terra de pisao dao uma magnesia no forno de coque, sem creosoto', held(oven)[1] === 'frg:magnesia,1' && held(oven)[0] === 'frg:fullers_earth_dust,1' && !number(oven, 'fluids[0].Amount'), { forno: held(oven), creosoto: read(oven, 'fluids') });

  // A estrutura. Quem olha o controlador, virado para o norte, tem o leste a esquerda.
  command(`fill ${x - 5} ${y - 1} ${z - 5} ${x + 7} ${y + 1} ${z + 5} minecraft:air`);
  command(`fill ${x - 8} ${y - 1} ${z - 8} ${x + 8} ${y - 1} ${z + 9} minecraft:stone`);
  command('kill @e[type=item]');
  const core = [x, y, z + 2];
  const [cx, , cz] = core;
  const cell = (across, floor, depth) => [cx + across, y + floor, cz + depth];
  const flaw = () => number(core, 'Flaw');
  const settle = () => { wait(45); return flaw(); };
  set(core, 'frg:electric_blast_furnace[facing=north]');
  command(`tp @s ${x + 0.5} ${y} ${z - 1.5} 0 20`);
  const alone = settle();
  touch(core);
  wait(5);
  picture('alone');
  call(['close']);
  // Uma por uma as partes, e a tela aponta sempre a primeira que falta.
  command(`fill ${cx - 1} ${y} ${cz} ${cx + 1} ${y} ${cz + 2} frg:heatproof_machine_casing replace minecraft:air`);
  const base = settle();
  command(`fill ${cx - 1} ${y + 1} ${cz} ${cx + 1} ${y + 2} ${cz + 2} frg:cupronickel_coil`);
  const filled = settle();
  for (const floor of [1, 2]) set(cell(0, floor, 1), 'minecraft:air');
  command(`fill ${cx - 1} ${y + 3} ${cz} ${cx + 1} ${y + 3} ${cz + 2} frg:heatproof_machine_casing`);
  const lid = settle();
  set(cell(0, 3, 1), 'frg:lv_muffler_hatch');
  const ports = settle();
  // Carcaca 0, serpentina 1, vazio 2 e abafador 3, cada uma com andar e casa.
  const code = (asked, floor, place) => 100 + asked * 36 + floor * 9 + place;
  check('a tela aponta a primeira parte errada: carcaca, serpentina, vazio e abafador', [alone, base, filled, lid].join() === [code(0, 0, 0), code(1, 1, 0), code(2, 1, 4), code(3, 3, 4)].join() && ports === 10, { alone, base, filled, lid, ports });

  const energy = [cell(1, 0, 1), cell(-1, 0, 1)];
  const [input, repair, output, chest] = [cell(1, 0, 0), cell(-1, 0, 0), cell(0, 0, 2), cell(0, 0, 3)];
  set(energy[0], 'frg:lv_energy_hatch[facing=east]');
  set(energy[1], 'frg:lv_energy_hatch[facing=west]');
  set(input, 'frg:lv_input_bus[facing=north]');
  set(output, 'frg:lv_output_bus[facing=south]');
  const four = settle();
  set(repair, 'frg:maintenance_hatch[facing=north]');
  set(chest, 'minecraft:chest');
  const five = settle();
  check('sem a porta de manutencao ela nao fecha, e com as cinco portas, sim', four === 13 && five === 0, { four, five });

  // A manutencao.
  command('gamemode survival');
  command('clear @s');
  load(input, 0, GEM, 1);
  energy.forEach((at) => command(`data merge block ${at.join(' ')} {Energy:1024}`));
  wait(45);
  touch(core);
  wait(5);
  picture('maintenance');
  call(['close']);
  check('com a porta nova ele nao comeca: faltam os seis consertos', number(core, 'Broken') === SOUND && held(input)[0] === `${GEM},1` && !game.isLit(core), { faltam: number(core, 'Broken'), entrada: held(input) });
  game.give(...TOOLS.slice(0, 5).map((tool) => [tool, 1]));
  touch(repair);
  wait(5);
  const almost = [number(repair, 'Fixed'), Boolean(game.message(/Missing: crowbar/)), game.isLit(repair)];
  game.give([TOOLS[5], 1]);
  touch(repair);
  wait(5);
  const done = [number(repair, 'Fixed'), Boolean(game.message(/Everything is in order/)), game.isLit(repair)];
  const wornBy = (tool) => Number(/damage"?: (\d+)/.exec((command(`data get entity @s Inventory[{id:"${tool}"}].components`).chat ?? []).join(' '))?.[1] ?? 0);
  const worn = TOOLS.map(wornBy);
  check('cinco ferramentas consertam cinco problemas, e o pe de cabra, o ultimo, um ponto de cada', almost.join() === '31,true,false' && done.join() === '63,true,true' && worn.every((points) => points === 1), { almost, done, worn });

  // A energia: duas turbinas de cada lado, no fio duplo encostado na frente da porta.
  energy.forEach((at) => command(`data merge block ${at.join(' ')} {Energy:0}`));
  const wires = [cell(2, 0, 1), cell(-2, 0, 1)];
  const turbines = [[cell(3, 0, 1), 'west'], [cell(2, 0, 2), 'north'], [cell(-3, 0, 1), 'east'], [cell(-2, 0, 2), 'north']];
  wires.forEach((at) => set(at, 'frg:copper_double_wire'));
  for (const [at, facing] of turbines) set(at, `frg:steam_turbine[facing=${facing}]`);
  const joins = wires.map((at) => ['west', 'east'].map((side) => new RegExp(`${side}\\\\?"?\\s*[:=]\\s*\\\\?"?true`).test(game.block(at))).join());
  const steamAll = () => turbines.forEach(([at]) => steam(at));
  steamAll();
  game.until(() => game.isLit(core), 200);
  const started = { ligado: game.isLit(core), entrada: held(input), fio: joins };
  check('quatro turbinas acendem o forno, e a safira entra', started.ligado && !started.entrada[0] && joins.every((both) => both === 'true,true'), started);
  command(`tp @s ${x - 5.5} ${y + 3} ${z - 5} -42 0`);
  wait(20);
  view('working');
  command(`tp @s ${x + 0.5} ${y} ${z - 1.5} 0 20`);
  wait(5);
  touch(core);
  wait(5);
  picture('screen');
  call(['close']);
  for (let round = 0; round < 4; round += 1) { steamAll(); game.sprint(90); }
  check('a safira da tres pepitas, que a porta de saida passa ao bau', held(chest)[0] === `${NUGGET},3` && !Object.keys(held(output)).length, { bau: held(chest), saida: held(output) });

  // Pela tela da porta: a entrada aceita, a saida nao.
  command('clear @s');
  game.give([GEM, 3]);
  touch(input);
  wait(5);
  put(GEM, FIRST + 1);
  picture('bus');
  call(['close']);
  wait(5);
  const inside = held(input);
  set(chest, 'minecraft:air');
  game.give([GEM, 1]);
  command(`tp @s ${cx + 0.5} ${y} ${cz + 5} 180 30`);
  wait(5);
  touch(output, 'south');
  wait(5);
  put(GEM, FIRST);
  call(['close']);
  wait(5);
  // Com energia sobrando, o forno ja pode ter pegado a primeira.
  check('a porta de entrada recebe a safira da mao, e a de saida a recusa', [2, 3].some((left) => inside[1] === `${GEM},${left}`) && held(output)[0]?.split(',')[0] !== GEM && count(GEM) === 1, { entrada: inside, saida: held(output) });

  // Tampado, ele termina a que esta fazendo e nao comeca outra.
  command(`tp @s ${x + 0.5} ${y} ${z - 1.5} 0 20`);
  steamAll();
  game.until(() => game.isLit(core), 200);
  set(cell(0, 4, 1), 'minecraft:stone');
  for (let round = 0; round < 5; round += 1) { steamAll(); game.sprint(90); }
  const covered = { tampado: number(core, 'Covered'), ligado: game.isLit(core), entrada: held(input), saida: held(output) };
  touch(core);
  wait(5);
  picture('covered');
  call(['close']);
  check('com o abafador tampado ele termina a que fazia e para', covered.tampado === 1 && !covered.ligado && covered.entrada[1] === `${GEM},2` && covered.saida[0] === `${NUGGET},3`, covered);

  // Livre, recomeca. Sem uma serpentina, perde o que fazia.
  set(cell(0, 4, 1), 'minecraft:air');
  steamAll();
  game.until(() => game.isLit(core), 200);
  game.sprint(40);
  const working = [game.isLit(core), held(input)[1]];
  set(cell(-1, 1, 0), 'minecraft:air');
  const open = [settle(), game.isLit(core), number(core, 'Progress')];
  check('sem uma serpentina ele apaga e perde o que fazia', working.join() === `true,${GEM},1` && open.join() === `${code(1, 1, 2)},false,0`, { working, open });
  set(cell(-1, 1, 0), 'frg:cupronickel_coil');
  steamAll();
  game.until(() => game.isLit(core), 200);
  game.sprint(100);

  // O mundo reaberto no meio do trabalho.
  const before = number(core, 'Progress');
  game.reopen();
  const after = number(core, 'Progress');
  for (let round = 0; round < 5; round += 1) { steamAll(); game.sprint(90); }
  check('mundo reaberto, ele segue de onde parou e entrega', before > 20 && after >= before && held(output)[0] === `${NUGGET},6` && number(repair, 'Fixed') === SOUND, { before, after, saida: held(output) });

  // O po de aluminio gasta 120 EU por tick, por 884 ticks. O fio de cobre nu perde 4 por pacote, e das
  // quatro turbinas so chegam 112. O de cuproniquel perde 2, e chega a conta exata.
  wires.forEach((at) => set(at, 'frg:cupronickel_double_wire'));
  for (let slot = 0; slot < 4; slot += 1) command(`item replace block ${input.join(' ')} container.${slot} with minecraft:air`);
  load(input, 0, 'frg:aluminium_dust');
  for (let round = 0; round < 14 && !Object.values(held(output)).includes('frg:aluminium_ingot,1'); round += 1) { steamAll(); game.sprint(90); }
  check('o po de aluminio vira lingote com quase toda a energia das duas portas', Object.values(held(output)).includes('frg:aluminium_ingot,1'), { saida: held(output), entrada: held(input), progresso: number(core, 'Progress') });

  // Uma so porta de energia, e pelo lado errado.
  const [side, front] = [[x - 5, y, z - 3], [x - 5, y, z - 6]];
  set(side, 'frg:lv_energy_hatch[facing=north]');
  set([side[0] + 1, y, side[2]], 'frg:steam_turbine[facing=west]');
  set(front, 'frg:lv_energy_hatch[facing=east]');
  set([front[0] + 1, y, front[2]], 'frg:steam_turbine[facing=west]');
  steam([side[0] + 1, y, side[2]]);
  steam([front[0] + 1, y, front[2]]);
  wait(60);
  const stored = [side, front].map((at) => number(at, 'Energy') || 0);
  check('a porta de energia so recebe pela frente', stored[0] === 0 && stored[1] >= 900 && stored[1] <= 1024, stored);

  // O caixote.
  const crate = [x + 5, y, z - 3];
  set(crate, 'frg:steel_crate');
  command('clear @s');
  game.give(['minecraft:cobblestone', 64]);
  command(`tp @s ${crate[0] + 0.5} ${y} ${crate[2] - 1.5} 0 35`);
  wait(5);
  touch(crate);
  wait(5);
  const slots = (call(['screen']).slots ?? []).length;
  put('minecraft:cobblestone', FIRST + 53);
  picture('crate');
  call(['close']);
  wait(5);
  check('o caixote de aco guarda 54 pilhas', held(crate)[53] === 'minecraft:cobblestone,64', { espacos: slots, caixote: held(crate) });
  game.give(['minecraft:iron_pickaxe', 1]);
  command('gamemode survival');
  call(['select', 'minecraft:iron_pickaxe']);
  call(['break', ...crate]);
  game.until(() => game.owned('minecraft:cobblestone') === 64, 60);
  check('quebrado, ele cai com tudo o que guardava', game.owned('minecraft:cobblestone') === 64 && game.owned('frg:steel_crate') === 1, { pedras: game.owned('minecraft:cobblestone'), caixotes: game.owned('frg:steel_crate') });

  // Os itens e os blocos, um ao lado do outro.
  command('clear @s');
  for (const item of ['mixer', 'electric_blast_furnace', 'lv_energy_hatch', 'lv_input_bus', 'lv_output_bus', 'maintenance_hatch', 'lv_muffler_hatch', 'heatproof_machine_casing', 'cupronickel_coil', 'invar_frame', 'steel_crate', 'cupronickel_double_wire', 'cupronickel_ingot', 'invar_ingot', 'invar_rod', 'steel_long_rod', 'steel_fine_wire', 'blue_steel_foil', 'lv_voltage_coil', 'copper_crowbar', 'ingot_mold', 'magnesia', 'refractory_clay_dust', 'magnesia_refractory_brick_dust', 'magnesia_refractory_brick', 'fullers_earth_ore', 'normal_fullers_earth', 'crushed_fullers_earth', 'sapphire_ore', 'normal_sapphire', 'sapphire', 'aluminium_nugget', 'aluminium_ingot', 'aluminium_plate', 'tin_alloy_bucket', 'small_sapphire']) call(['give', full(item), 1]);
  call(['open-inventory']);
  wait(10);
  picture('items');
  call(['close']);
  command('gamemode creative');
  const row = ['mixer[facing=north]', 'invar_frame', 'heatproof_machine_casing', 'cupronickel_coil', 'lv_muffler_hatch', 'steel_crate', 'sapphire_ore', 'fullers_earth_ore'];
  row.forEach((block, at) => set([x - 3 + at, y, z - 5], `frg:${block}`));
  ['small_sapphire', 'small_fullers_earth', 'cupronickel_double_wire', 'cupronickel_double_wire'].forEach((block, at) => set([x - 1 + at, y, z - 6], `frg:${block}`));
  command(`tp @s ${x + 0.5} ${y + 1.2} ${z - 8} 0 30`);
  wait(20);
  view('blocks');
}, { draws: true });
