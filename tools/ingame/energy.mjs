// Primeira energia no jogo de verdade: caldeira, turbina, fio de cobre e trefila, da agua fria aos
// dois fios, com perda, choque, fio queimado, caldeira seca e mundo reaberto. Grava imagens.
// Uso: node tools/ingame/energy.mjs PASTA_DA_BUILD [--world NOME]
// PASTA_DA_BUILD e a que o native-build criou, com horizon-client, horizon-ctl e o mod.
import { join } from 'node:path';
import { play } from './harness.mjs';

const BOILER = 'frg:steam_boiler';
const TURBINE = 'frg:steam_turbine';
const MILL = 'frg:wiremill';
const WIRE = 'frg:copper_wire';
const INGOT = 'minecraft:copper_ingot';
const CHARCOAL = 'minecraft:charcoal';
const STICK = 'minecraft:stick';

// Medidas das telas, em src/panel.rs, src/boiler.rs, src/turbine.rs e src/wiremill.rs.
const SCREEN = [176, 166];
const [FIRST, SECOND] = [300, 301];
const DIAL = [88, 61];
const PACKET = 32;
const LOSS = 4;
const CAPACITY = 64 * PACKET;

await play('energy', (game, [x, y, z]) => {
  const { call, check, command, wait } = game;
  // A linha corre para leste, um bloco ao sul do jogador: caldeira, turbina, fio e trefila.
  const boiler = [x - 1, y, z + 2];
  const turbine = [x, y, z + 2];
  const wire = [x + 1, y, z + 2];
  const mill = [x + 2, y, z + 2];
  const set = (pos, block) => command(`setblock ${pos.join(' ')} ${block}`);
  const merge = (pos, data) => command(`data merge block ${pos.join(' ')} ${data}`);
  const read = (pos, path) => {
    command(`data get block ${pos.join(' ')} ${path}`);
    wait(2);
    return Number(game.message(/block data: (-?\d+)|Found no elements/)?.[1] ?? NaN);
  };
  const energy = (pos) => read(pos, 'Energy');
  const property = (pos, name) => new RegExp(`${name}\\\\?"?\\s*[:=]\\s*\\\\?"?(\\w+)`).exec(game.block(pos))?.[1];
  const picture = (what) => call(['screenshot', join(game.home, `energy-${what}-${game.stamp}.png`)]);
  const slot = (number) => (call(['screen']).slots ?? []).find((seen) => seen.slot === number);
  const open = (pos) => { game.click(pos, STICK); wait(5); };
  const close = () => { call(['close']); wait(5); };
  const press = (at, button) => { game.press(SCREEN, at, button); wait(4); };
  const stackOf = (item) => game.slots().find((seen) => seen.item === item);
  const put = (item, to) => {
    call(['click-slot', stackOf(item).slot]);
    call(['click-slot', to]);
    if (call(['menu']).carried?.item) call(['click-slot', stackOf(item)?.slot ?? game.slots().find((seen) => !seen.item).slot]);
    wait(4);
  };
  const steam = (pos, amount) => merge(pos, `{fluids:[{Fluid:"frg:steam",Amount:${amount}}]}`);
  const gametime = () => {
    command('time query gametime');
    wait(2);
    return Number(game.message(/game time is (\d+)/)?.[1]);
  };
  const health = () => {
    command('data get entity @s Health');
    wait(2);
    return Number(game.message(/entity data: ([\d.]+)f/)?.[1]);
  };
  // Pelo servidor: o `tp` do horizon-ctl anda pelo cliente e e recusado quando esbarra em bloco solido.
  const stand = (pos, z = 0.5) => { command(`tp @s ${pos[0] + 0.5} ${pos[1]} ${pos[2] + z}`); wait(5); };

  // O fio se liga sozinho, pela mao do jogador.
  game.give([WIRE, 8], [STICK, 1], [CHARCOAL, 8], [INGOT, 4], ['minecraft:water_bucket', 2]);
  set(turbine, `${TURBINE}[facing=east]`);
  set(mill, `${MILL}[facing=north]`);
  wait(3);
  call(['select', WIRE]);
  call(['interact', ...mill, 'west']);
  wait(5);
  check('com um fio na mao, a trefila abre a tela e nada e posto', slot(FIRST) !== undefined && game.block(wire).includes('minecraft:air'), game.block(wire).slice(0, 80));
  close();
  call(['place', ...wire, '--item', WIRE, '--sneak']);
  wait(5);
  const sides = () => ['north', 'east', 'south', 'west', 'up', 'down'].filter((side) => property(wire, side) === 'true').join(' ');
  check('o fio posto entre a turbina e a trefila se liga as duas', sides() === 'east west', sides());
  set(turbine, `${TURBINE}[facing=south]`);
  wait(3);
  check('o fio solta a turbina que nao esta de frente', sides() === 'east', sides());
  set(turbine, `${TURBINE}[facing=east]`);
  wait(3);
  check('e volta a se ligar quando ela vira', sides() === 'east west', sides());

  // Perda: dez pacotes prontos, sem vapor.
  merge(turbine, `{Energy:${10 * PACKET}}`);
  wait(20);
  check('com um fio, dez pacotes de 32 chegam com 28', energy(turbine) === 0 && energy(mill) === 10 * (PACKET - LOSS),
    { turbina: energy(turbine), trefila: energy(mill) });
  set(wire, 'minecraft:air');
  wait(3);
  merge(turbine, `{Energy:${10 * PACKET}}`);
  merge(mill, '{Energy:0}');
  wait(20);
  check('sem fio nada passa', energy(turbine) === 10 * PACKET && energy(mill) === 0, { turbina: energy(turbine), trefila: energy(mill) });
  set(wire, `${MILL}[facing=north]`);
  wait(20);
  check('encostada na frente da turbina, a trefila recebe o pacote inteiro', energy(turbine) === 0 && energy(wire) === 10 * PACKET,
    { turbina: energy(turbine), trefila: energy(wire) });
  set(wire, WIRE);
  wait(3);

  // Da agua fria ao vapor.
  set(boiler, `${BOILER}[facing=north]`);
  wait(3);
  command('gamemode survival');
  game.click(boiler, 'minecraft:water_bucket');
  wait(5);
  check('o balde enche o tanque e volta vazio', read(boiler, 'fluids[0].Amount') === 1000 && game.count('minecraft:bucket') === 1,
    { agua: read(boiler, 'fluids[0].Amount'), balde: game.count('minecraft:bucket') });
  open(boiler);
  check('a caldeira abre a tela', slot(FIRST) !== undefined);
  put(STICK, FIRST);
  check('o espaco de combustivel recusa um graveto', !slot(FIRST)?.item, slot(FIRST));
  const unlit = gametime();
  put(CHARCOAL, FIRST);
  wait(5);
  check('o carvao acende a caldeira e um sai da pilha', game.isLit(boiler) && slot(FIRST)?.count === 7, slot(FIRST));
  const lit = gametime();
  close();
  game.sprint(1300);
  // Um grau ao acender e mais um a cada 12 ticks de fogo.
  const least = 1 + Math.floor((gametime() - lit) / 12);
  const warm = read(boiler, 'Temperature');
  const most = 2 + Math.floor((gametime() - unlit) / 12);
  check('com 1.300 ticks de fogo passa dos 100 °C, no ritmo de um grau a cada 12', warm > 100 && warm >= least && warm <= most, { least, warm, most });
  check('o vapor chega a turbina encostada', read(turbine, 'fluids[0].Amount') > 0, read(turbine, 'fluids[0].Amount'));
  check('cada carvao dura 600 ticks', read(boiler, 'BurnTotal') === 600);

  // Perto do topo, a linha inteira.
  merge(boiler, '{Temperature:990}');
  game.sprint(300);
  check('a energia do vapor atravessa o fio ate a trefila', energy(mill) > 500, energy(mill));
  open(boiler);
  press([126, 40]);
  picture('boiler');
  close();
  open(turbine);
  press([104, 40]);
  picture('turbine');
  close();

  // A trefila.
  open(mill);
  put(INGOT, FIRST);
  wait(20);
  check('sem circuito a trefila nao comeca', slot(FIRST)?.count === 4 && !game.isLit(mill), slot(FIRST));
  press(DIAL);
  wait(5);
  check('com o circuito 1 ela comeca e gasta um lingote', slot(FIRST)?.count === 3 && game.isLit(mill), { entrada: slot(FIRST), circuito: read(mill, 'Circuit') });
  picture('wiremill');
  game.until(() => slot(SECOND)?.item, 100);
  check('um lingote vira dois fios de cobre', slot(SECOND)?.item === WIRE && slot(SECOND)?.count === 2, slot(SECOND));
  game.sprint(300);
  check('ela segue ate o ultimo lingote e para', slot(SECOND)?.count === 8 && !slot(FIRST)?.item && !game.isLit(mill), slot(SECOND));
  put(STICK, SECOND);
  check('a saida nao aceita nada', slot(SECOND)?.item === WIRE, slot(SECOND));
  call(['click-slot', SECOND, 'shift']);
  wait(5);
  check('os fios vao para o inventario', game.count(WIRE) >= 15, game.count(WIRE));

  // Sem energia o trabalho volta.
  game.give([INGOT, 2]);
  command(`setblock ${wire.join(' ')} minecraft:air`);
  merge(mill, '{Energy:100}');
  put(INGOT, FIRST);
  wait(40);
  check('sem energia o trabalho volta quase ao comeco', read(mill, 'Progress') <= 1 && read(mill, 'Wait') > 0,
    { progresso: read(mill, 'Progress'), espera: read(mill, 'Wait') });
  picture('starved');
  close();
  set(wire, WIRE);
  game.sprint(200);
  check('com o fio de volta ela termina sozinha', read(mill, 'Items[{Slot:1b}].count') >= 2, read(mill, 'Items[{Slot:1b}].count'));
  // De frente para o fio, com a linha inteira na imagem.
  stand([wire[0], y, z - 2]);
  call(['look', 0, 20]);
  wait(5);
  picture('line');

  // O mundo reaberto continua de onde parou.
  const before = { agua: read(boiler, 'fluids[0].Amount'), calor: read(boiler, 'Temperature'), circuito: read(mill, 'Circuit') };
  game.reopen();
  const after = { agua: read(boiler, 'fluids[0].Amount'), calor: read(boiler, 'Temperature'), circuito: read(mill, 'Circuit') };
  check('agua, calor e circuito persistem', Math.abs(after.agua - before.agua) <= 30 && Math.abs(after.calor - before.calor) <= 20 && after.circuito === 1, { before, after });
  merge(mill, '{Energy:0}');
  steam(turbine, 6400);
  wait(60);
  check('a linha volta a passar energia', energy(mill) > 500, energy(mill));

  // Choque.
  command('gamerule natural_health_regeneration false');
  set(boiler, 'minecraft:air');
  // O vapor sai primeiro: com ele, a turbina zerada comeca outra rodada, e a energia dela fica
  // presa ate a trefila ter espaco.
  steam(turbine, 0);
  wait(15);
  merge(turbine, '{Energy:0,RunLeft:0}');
  merge(mill, '{Energy:0}');
  wait(40);
  check('sem vapor, a linha fica vazia', energy(turbine) === 0 && energy(mill) === 0, [energy(turbine), energy(mill)]);
  const whole = health();
  // Encostado de lado, como quem anda ate o fio.
  stand(wire, -0.05);
  wait(20);
  check('fio sem corrente nao fere', health() === whole, { antes: whole, depois: health() });
  // Poucos pacotes: um segundo de corrente cheia ja mata.
  merge(turbine, `{Energy:${3 * PACKET}}`);
  wait(30);
  const hurt = health();
  // 0,4 por pacote no ultimo segundo, com meio segundo de folga entre golpes: 1,2 + 1,2 + 0,8.
  check('tres pacotes por um fio nu tiram 3,2 de vida', Math.abs(whole - hurt - 3.2) < 0.01, { antes: whole, depois: hurt });
  command('gamemode creative');
  stand([x - 2, y, z]);

  // Duas turbinas em um fio de um ampere.
  const other = [wire[0], y, wire[2] + 1];
  const third = [wire[0], y, wire[2] - 1];
  set(other, `${TURBINE}[facing=north]`);
  set(third, `${MILL}[facing=north]`);
  wait(3);
  for (const pos of [turbine, other]) merge(pos, `{Energy:${CAPACITY}}`);
  for (const pos of [mill, third]) merge(pos, '{Energy:0}');
  // O fio some no tick 68 de sobrecarga seguida. As reservas de 64 pacotes nao bastam: repoe.
  wait(40);
  check('dois amperes ainda nao queimaram o fio', game.block(wire).includes(WIRE), game.block(wire).slice(0, 80));
  for (const pos of [turbine, other]) merge(pos, `{Energy:${CAPACITY}}`);
  for (const pos of [mill, third]) merge(pos, '{Energy:0}');
  wait(45);
  check('dois amperes em um fio de um o queimam', !game.block(wire).includes(WIRE), game.block(wire).slice(0, 80));

  // Caldeira quente e seca que recebe agua.
  const dry = [x + 4, y, z - 3];
  set(dry, `${BOILER}[facing=north]`);
  wait(3);
  merge(dry, '{Temperature:500}');
  wait(15);
  check('quente e sem agua, ela fica seca', read(dry, 'Dry') === 1);
  merge(dry, '{fluids:[{Fluid:"minecraft:water",Amount:1000},{Fluid:"minecraft:empty",Amount:0}]}');
  wait(20);
  check('a agua na caldeira seca a explode', !game.block(dry).includes(BOILER), game.block(dry).slice(0, 80));

  // Quebrada, devolve o aparelho e o que esta nele.
  // Antes, apaga o fogo que o fio deixou ao lado: ele queima uma em cada quatro pecas largadas ali.
  set(wire, 'minecraft:air');
  game.give(['minecraft:iron_pickaxe', 1]);
  command('gamemode survival');
  command('kill @e[type=item]');
  stand([x + 1, y, z]);
  const loose = game.owned(MILL);
  call(['select', 'minecraft:iron_pickaxe']);
  call(['break', ...third]);
  wait(10);
  check('com picareta a trefila volta como item', game.owned(MILL) === loose + 1, game.owned(MILL));
}, { draws: true });
