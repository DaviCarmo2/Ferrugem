// Queima ceramica no forno de cova, no jogo de verdade, sem janela.
// Uso: node tools/ingame/pit-kiln.mjs PASTA_DA_BUILD [--world NOME]
// PASTA_DA_BUILD e a que o native-build criou, com horizon-client, horizon-ctl e o mod.
import { play } from './harness.mjs';

const FLINT = 'minecraft:flint_and_steel';
const LOG = 'minecraft:oak_log';
const STRAW = 'tfg:straw';
const RAW_VESSEL = 'tfg:unfired_ceramic_vessel';
const RAW_MOLD = 'tfg:unfired_ceramic_ingot_mold';
// Marcos da queima, em src/sim/pit_kiln.rs.
const FIRED_AT = 7107;
const ENDS_AT = 8000;

await play('pit-kiln', (game, pos) => {
  const { call, check, command, sprint } = game;
  const [x, y, z] = pos;
  const floor = [x, y - 1, z];
  const top = [x, y + 1, z];
  const east = [x + 1, y, z];
  const set = (at, block) => command(`setblock ${at.join(' ')} ${block}`);
  const gametime = () => {
    command('time query gametime');
    game.wait(2);
    return Number(game.message(/time is (\d+)/i)?.[1]);
  };
  /** O que esta salvo no forno. */
  const saved = () => {
    command(`data get block ${pos.join(' ')}`);
    game.wait(2);
    const text = game.message(/has the following block data: (.*)/)?.[1] ?? '';
    const number = (name) => Number(new RegExp(`${name}: ?(-?\\d+)`).exec(text)?.[1] ?? NaN);
    return {
      pieces: [...text.matchAll(/Item: ?"([^"]+)"/g)].map((found) => found[1]),
      straw: number('Straw'),
      logs: (text.match(/minecraft:oak_log/g) ?? []).length,
      litAt: number('LitAt'),
    };
  };
  const stage = () => /stage\\?"?\s*[:=]\s*\\?"?(\w+)/.exec(game.block(pos))?.[1];
  const add = (item, times) => { for (let i = 0; i < times; i++) game.click(pos, item); game.wait(3); };
  const light = () => { game.click(pos, FLINT); game.wait(3); };
  const start = (item) => { game.click(floor, item); game.wait(3); };
  const emptyHand = () => { call(['select', game.emptySlot()]); call(['interact', ...pos, 'up']); game.wait(3); };

  game.give([RAW_VESSEL, 1], [RAW_MOLD, 2], [STRAW, 20], [LOG, 20], [FLINT, 1]);
  for (const wall of [[x - 1, y, z], [x, y, z + 1], [x, y, z - 1]]) set(wall, 'minecraft:stone');
  // Em cima da parede oeste, olhando para dentro da cova.
  call(['tp', x - 0.5, y + 1, z + 0.5]);
  command('gamemode survival');
  game.wait(5);

  start(RAW_VESSEL);
  check('a peca crua pousada no chao comeca o forno', game.block(pos).includes('tfg:pit_kiln') && game.count(RAW_VESSEL) === 0, stage());
  add(LOG, 1);
  check('tora antes da palha nao entra', game.count(LOG) === 20 && stage() === 'pieces');
  add(RAW_MOLD, 2);
  light();
  check('sem combustivel nao acende', !!game.message(/needs 8 straw/) && stage() === 'pieces');
  add(STRAW, 9);
  add(LOG, 9);
  check('entram 8 palhas e 8 toras', game.count(STRAW) === 12 && game.count(LOG) === 12 && stage() === 'logs', saved());
  light();
  check('com um lado aberto nao acende', !!game.message(/solid, fireproof walls/) && stage() === 'logs');
  set(east, 'minecraft:oak_planks');
  light();
  check('parede de madeira nao serve', stage() === 'logs');
  set(east, 'minecraft:stone');
  command('tick freeze');
  light();
  check('cova fechada acende e o fogo aparece em cima', stage() === 'lit' && game.block(top).includes('minecraft:fire'));

  sprint(3000);
  const before = saved();
  game.reopen();
  command('tick freeze');
  const after = saved();
  check('fechar e abrir o mundo preserva a queima', stage() === 'lit' && JSON.stringify(after) === JSON.stringify(before), after);

  const elapsed = () => gametime() - after.litAt;
  sprint(FIRED_AT - 1 - elapsed());
  check(`crua no tick ${FIRED_AT - 1}`, elapsed() === FIRED_AT - 1 && saved().pieces.includes(RAW_VESSEL), elapsed());
  sprint(1);
  check(`pronta no tick ${FIRED_AT}`, saved().pieces.join() === 'tfg:ceramic_vessel,tfg:ceramic_ingot_mold,tfg:ceramic_ingot_mold', saved().pieces);
  sprint(ENDS_AT - 1 - FIRED_AT);
  check(`ainda queima no tick ${ENDS_AT - 1}`, stage() === 'lit' && game.block(top).includes('minecraft:fire'), elapsed());
  sprint(1);
  const ended = saved();
  check(`apaga no tick ${ENDS_AT}, sem palha nem toras`, stage() === 'pieces' && !game.block(top).includes('minecraft:fire')
    && ended.straw === 0 && ended.logs === 0, ended);
  command('tick unfreeze');

  for (let i = 0; i < 3; i++) emptyHand();
  check('a mao vazia tira as tres pecas e o bloco some', game.count('tfg:ceramic_vessel') === 1
    && game.count('tfg:ceramic_ingot_mold') === 2 && !game.block(pos).includes('tfg:pit_kiln'));
  call(['select', 'tfg:ceramic_vessel']);
  game.use();
  const heat = Number(game.message(/Vessel: (\d+) °C/)?.[1]);
  check('o vaso sai quente do forno', heat > 1300 && heat <= 1400, `${heat} °C`);

  game.give([RAW_VESSEL, 1]);
  start(RAW_VESSEL);
  add(STRAW, 8);
  add(LOG, 8);
  light();
  const lit = stage();
  sprint(100);
  set(east, 'minecraft:air');
  game.wait(5);
  const failed = saved();
  check('abrir a cova apaga o fogo e gasta o combustivel, mas a peca fica crua', lit === 'lit' && stage() === 'pieces'
    && failed.pieces.join() === RAW_VESSEL && failed.straw === 0 && failed.logs === 0 && !game.block(top).includes('minecraft:fire'), failed);
  add(STRAW, 3);
  call(['break', ...pos]);
  call(['tp', x + 0.5, y, z + 0.5]);
  game.wait(40);
  check('quebrar o forno apagado devolve a peca e a palha', game.count(RAW_VESSEL) === 1 && game.count(STRAW) === 4,
    { peca: game.count(RAW_VESSEL), palha: game.count(STRAW) });

  call(['tp', x - 0.5, y + 1, z + 0.5]);
  start(RAW_VESSEL);
  const laid = stage() === 'pieces' && game.count(RAW_VESSEL) === 0;
  set(floor, 'minecraft:air');
  game.wait(3);
  check('sem chao, o forno desmonta e solta a peca', laid && !game.block(pos).includes('tfg:pit_kiln')
    && game.owned(RAW_VESSEL) === 1, game.owned(RAW_VESSEL));
});
