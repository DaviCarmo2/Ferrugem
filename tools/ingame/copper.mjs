// Faz um lingote de cobre no jogo de verdade, sem janela: vaso, forja, molde.
// Uso: node tools/ingame/copper.mjs PASTA_DA_BUILD [--world NOME]
// PASTA_DA_BUILD e a que o native-build criou, com horizon-client, horizon-ctl e o mod.
import { play } from './harness.mjs';

const CHARCOAL = 'minecraft:charcoal';
const FLINT = 'minecraft:flint_and_steel';
const ORE = 'tfg:small_native_copper';
const VESSEL = 'tfg:ceramic_vessel';
const MOLD = 'tfg:ceramic_ingot_mold';
const INGOT = 'minecraft:copper_ingot';
// Tick em que nove minerios derretem, em docs/reference/copper_chain.json.
const MELTS_AT = 4722;

await play('copper', (game, pos) => {
  const [x, y, z] = pos;
  // Sobre a parede sul: sopra um bloco abaixo.
  const bellows = [x, y + 1, z + 1];
  const { call, check, use, sprint, emptySlot } = game;

  const swapHands = () => { call(['key', 'f', 'tap']); game.wait(5); };
  const vesselSeen = () => {
    const seen = game.message(/Vessel: (\d+) °C, (\d+) ores, (\d+) mB of copper, (no metal|solid|molten)/);
    return seen && { temperature: Number(seen[1]), ores: Number(seen[2]), metal: Number(seen[3]), state: seen[4] };
  };
  const moldSeen = () => {
    const seen = game.message(/Mold: (\d+) °C, (\d+) of 144 mB/);
    return seen && { temperature: Number(seen[1]), metal: Number(seen[2]) };
  };
  /** Le o componente salvo no item, sem clicar. */
  const moldData = (stack) => {
    const seen = /Metal:(\d+),Temperature:(\d+)L/.exec(stack?.components);
    return seen && { metal: Number(seen[1]), temperature: Number(seen[2]) / 1e6 };
  };
  const forgeSeen = () => {
    const seen = game.message(/Charcoal Forge: (\d+) °C, (\d+) charcoal, (lit|unlit)/);
    return seen && { temperature: Number(seen[1]), charcoal: Number(seen[2]), flame: seen[3] };
  };
  const look = () => {
    game.click(pos, 'minecraft:stick');
    game.wait(5);
    return { forge: forgeSeen(), vessel: vesselSeen() };
  };
  const held = (item) => { call(['select', item]); use(); };

  game.give(['tfg:bellows', 1], [CHARCOAL, 8], [FLINT, 1], [ORE, 9], [VESSEL, 1], [MOLD, 1], ['minecraft:stick', 1]);
  for (const wall of [[x - 1, y, z], [x + 1, y, z], [x, y, z + 1], [x, y, z - 1]]) game.command(`setblock ${wall.join(' ')} minecraft:stone`);
  game.command(`setblock ${pos.join(' ')} tfg:charcoal_pile[layers=7]`);
  // Em cima da parede oeste, olhando para dentro.
  call(['tp', x - 0.5, y + 1, z + 0.5]);
  game.command('gamemode survival');
  game.wait(5);
  call(['place', ...bellows, '--item', 'tfg:bellows']);
  check('o fole fica sobre a parede', game.block(bellows).includes('tfg:bellows'));

  call(['select', ORE]);
  swapHands();
  held(VESSEL);
  let vessel = vesselSeen();
  check('o vaso guarda os 9 minerios da outra mao', vessel?.ores === 9 && game.count(ORE) === 0, vessel);

  // Com o mundo congelado, so os ticks pedidos correm: da para achar o tick da fusao.
  game.command('tick freeze');
  game.click(pos, FLINT);
  game.wait(5);
  check('a pilha entre paredes vira forja acesa', game.block(pos).includes('tfg:charcoal_forge') && game.isLit(pos));
  game.click(pos, VESSEL);
  game.wait(5);
  check('o vaso entra na forja e sai da mao', game.count(VESSEL) === 0);
  for (let i = 0; i < 6; i += 1) { game.click(pos, CHARCOAL); game.wait(3); }
  check('a forja aceita 5 carvoes e recusa o sexto', game.count(CHARCOAL) === 3, game.count(CHARCOAL));
  sprint(MELTS_AT - 2);
  let seen = look();
  check('dois ticks antes do previsto ainda nao derreteu', seen.vessel?.ores === 9 && seen.vessel?.metal === 0, seen);
  sprint(4);
  seen = look();
  check('derrete no tick previsto pela referencia', seen.vessel?.metal === 144 && seen.vessel?.state === 'molten' && seen.vessel?.ores === 0, seen);
  check('gastou 3 dos 5 carvoes', seen.forge?.charcoal === 2, seen.forge);
  sprint(900);
  seen = look();
  check('a forja para em 1350 graus', seen.forge?.temperature === 1350, seen.forge);

  game.click(bellows);
  sprint(100);
  seen = look();
  check('o fole passa de 1350 graus', seen.forge?.temperature > 1350, seen.forge);
  game.command('tick unfreeze');

  // Verte um pouco, solta, e confere que nada sumiu.
  call(['select', MOLD]);
  swapHands();
  call(['select', emptySlot()]);
  game.click(pos);
  game.wait(5);
  check('de mao vazia, retira o vaso mesmo com o molde na outra mao', game.count(VESSEL) === 1, game.count(VESSEL));
  check('retirar o vaso nao aciona o molde', !moldSeen(), moldSeen());
  call(['select', VESSEL]);
  use('--hold', 3);
  swapHands();
  use();
  const half = moldSeen();
  swapHands();
  check('molde incompleto nao desenforma', game.count(INGOT) === 0);
  // Com molde na outra mao o clique verteria mais: o estado do vaso sai da forja.
  game.click(pos, VESSEL);
  game.wait(5);
  vessel = look().vessel;
  check('soltar o botao para de verter', half?.metal > 30 && half?.metal < 100, half);
  check('verter conserva o metal', vessel?.metal + half?.metal === 144, { vaso: vessel, molde: half });

  const charcoal = game.count(CHARCOAL);
  const unburnt = look().forge?.charcoal;
  call(['select', emptySlot()]);
  call(['break', ...pos]);
  call(['tp', x + 0.5, y, z + 0.5]);
  game.wait(40);
  check('quebrar a forja devolve o vaso, as 7 camadas e o que nao queimou', game.count(VESSEL) === 1
    && game.count(CHARCOAL) - charcoal === 7 + unburnt, { vaso: game.count(VESSEL), carvao: game.count(CHARCOAL) - charcoal, sobrou: unburnt });

  call(['select', VESSEL]);
  // Sobra tempo de proposito: o botao segue apertado depois de completar.
  use('--hold', 6);
  let { offhand } = call(['inventory']);
  const full = moldData(offhand);
  check('completa o molde e nao desenforma sozinho', full?.metal === 144 && game.count(INGOT) === 0, full);

  game.reopen();
  ({ offhand } = call(['inventory']));
  const back = moldData(offhand);
  check('metal e calor do molde persistem', back?.metal === 144 && back?.temperature === full?.temperature, { antes: full, depois: back });
  swapHands();
  use();
  check('solido, entrega 1 lingote de cobre', game.count(INGOT) === 1, game.count(INGOT));
  const broke = Boolean(game.message(/The mold broke/));
  check('o molde volta vazio ou quebra', game.count(MOLD) === (broke ? 0 : 1), broke ? 'quebrou' : 'inteiro');
  if (!broke) {
    held(MOLD);
    check('o molde usado nao guarda metal', moldSeen()?.metal === 0 && game.count(INGOT) === 1, moldSeen());
  }
});
