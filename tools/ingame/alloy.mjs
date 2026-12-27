// Liga bronze de bismuto no vaso, no jogo de verdade, sem janela: tres minerios, forja e molde.
// Uso: node tools/ingame/alloy.mjs PASTA_DA_BUILD [--world NOME]
// PASTA_DA_BUILD e a que o native-build criou, com horizon-client, horizon-ctl e o mod.
import { play } from './harness.mjs';
import { melting } from './melting.mjs';

const CHARCOAL = 'minecraft:charcoal';
const FLINT = 'minecraft:flint_and_steel';
const [COPPER, BISMUTH, ZINC] = ['tfg:small_native_copper', 'tfg:small_bismuthinite', 'tfg:small_sphalerite'];
const VESSEL = 'tfg:ceramic_vessel';
const MOLD = 'tfg:ceramic_ingot_mold';
const AXE_MOLD = 'tfg:ceramic_axe_head_mold';
const INGOT = 'tfg:bismuth_bronze_ingot';
/** Quando cada minerio derrete e no que a mistura vira, por uma conta a parte da do mod. */
const STEPS = melting({ cobre: 6, bismuto: 2, zinco: 2 });
const NAMES = { bismuto: 'bismuth', desconhecido: 'unknown metal', 'bronze de bismuto': 'bismuth bronze' };

await play('alloy', (game, pos) => {
  const [x, y, z] = pos;
  const { call, check, command, count, sprint, swapHands, use, wait } = game;

  const vesselSeen = () => {
    const seen = game.message(/Vessel: (\d+) °C, (\d+) items, (?:(\d+) mB of ([a-z ]+), (solid|molten)|no metal)/);
    return seen && { temperature: Number(seen[1]), ores: Number(seen[2]), mb: Number(seen[3] ?? 0), metal: seen[4] ?? null, state: seen[5] ?? null };
  };
  const look = () => { game.click(pos, 'minecraft:stick'); wait(5); return vesselSeen(); };
  /** Guarda no vaso os minerios `item`, que passam pela outra mao. */
  const load = (item) => {
    call(['select', item]);
    swapHands();
    call(['select', VESSEL]);
    use();
  };
  const now = () => { command('time query gametime'); wait(2); return Number(game.message(/time is (\d+)/i)?.[1]); };

  // Quebrado, o minerio solto vira item.
  for (const ore of [BISMUTH, ZINC]) {
    command(`setblock ${pos.join(' ')} ${ore}`);
    wait(3);
    call(['break', ...pos]);
  }
  command('gamemode survival');
  call(['collect', 6], { allowError: true });
  command('clear @s');
  for (const ore of [BISMUTH, ZINC]) {
    command(`setblock ${pos.join(' ')} ${ore}`);
    wait(3);
    call(['break', ...pos]);
  }
  game.until(() => game.owned(BISMUTH) + game.owned(ZINC) === 2);
  check('os minerios soltos quebram com a mao e deixam o item', game.owned(BISMUTH) === 1 && game.owned(ZINC) === 1,
    { bismuto: game.owned(BISMUTH), zinco: game.owned(ZINC) });
  call(['collect', 6], { allowError: true });
  command('clear @s');

  game.give([VESSEL, 1], [COPPER, 6], [BISMUTH, 2], [ZINC, 2], [CHARCOAL, 5], [FLINT, 1], ['minecraft:stick', 1]);
  for (const ore of [COPPER, BISMUTH, ZINC]) load(ore);
  const listed = game.message(/Inside: .*/)?.[0];
  check('o vaso guarda os tres minerios e diz quanto ha de cada', vesselSeen()?.ores === 10
    && listed === 'Inside: 6 Small Native Copper, 2 Small Bismuthinite, 2 Small Sphalerite', listed);

  // Agachado e com a outra mao livre, devolve a ultima pilha: da para corrigir a proporcao.
  call(['select', VESSEL]);
  call(['look', 0, -90]);
  call(['key', 'shift', 'down']);
  wait(3);
  call(['use-item']);
  call(['key', 'shift', 'up']);
  wait(5);
  check('agachado, o vaso frio devolve a ultima pilha', count(ZINC) === 2 && vesselSeen()?.ores === 8, { zinco: count(ZINC), vaso: vesselSeen() });
  load(ZINC);

  for (const wall of [[x - 1, y, z], [x + 1, y, z], [x, y, z + 1], [x, y, z - 1]]) command(`setblock ${wall.join(' ')} minecraft:stone`);
  command(`setblock ${pos.join(' ')} tfg:charcoal_pile[layers=7]`);
  call(['tp', x - 0.5, y + 1, z + 0.5]);
  wait(5);
  // Com o mundo congelado, so os ticks pedidos correm: da para achar o tick de cada fusao.
  command('tick freeze');
  game.click(pos, FLINT);
  wait(3);
  game.click(pos, VESSEL);
  wait(3);
  for (let i = 0; i < 5; i += 1) { game.click(pos, CHARCOAL); wait(3); }
  let done = 0;
  for (const [index, { tick, name, amount }] of STEPS.entries()) {
    const before = STEPS[index - 1]?.amount ?? 0;
    sprint(tick - 2 - done);
    const early = look();
    sprint(4);
    done = tick + 2;
    const seen = look();
    check(`no tick ${tick} a mistura vira ${name}`, early?.mb === before && seen?.mb === amount && seen.metal === NAMES[name] && seen.state === 'molten',
      { antes: early, depois: seen });
  }
  command('tick unfreeze');

  // Tira o vaso e verte. O molde que ja tem cobre recusa o bronze.
  call(['select', game.emptySlot()]);
  game.click(pos);
  wait(5);
  const time = now();
  command(`give @s ${MOLD}[tfg:mold={Metal:50,Temperature:0L,MeasuredAt:${time}L}]`);
  wait(5);
  call(['select', MOLD]);
  swapHands();
  call(['select', VESSEL]);
  use('--hold', 1);
  const held = call(['inventory']).offhand?.components;
  check('um molde com cobre recusa o bronze', !!game.message(/This mold does not take this metal: bismuth bronze/) && /Metal:50\b/.test(held), held);
  // O vaso continua na mao: so o molde da outra troca.
  command(`item replace entity @s weapon.offhand with ${MOLD}`);
  wait(5);
  use('--hold', 10);
  const mold = call(['inventory']).offhand?.components;
  check('o vaso enche o molde de bronze', /Kind:"bismuth_bronze"/.test(mold) && /Metal:144\b/.test(mold), mold);
  // Com o molde cheio na outra mao, o vaso so mostra o estado.
  use();
  check('sobram 16 mB de bronze no vaso', vesselSeen()?.mb === 16 && vesselSeen()?.metal === 'bismuth bronze', vesselSeen());

  game.reopen();
  sprint(400);
  swapHands();
  use();
  check('depois de reabrir o mundo, o molde entrega o lingote de bronze', count(INGOT) === 1, count(INGOT));

  // Molde de cabeca so leva metal de ferramenta.
  const later = now();
  command('clear @s');
  command(`give @s ${VESSEL}[tfg:vessel={Ores:[],Metal:144,Parts:[{Kind:"zinc",Weight:144000000L}],Temperature:900000000L,MeasuredAt:${later}L}]`);
  game.give([AXE_MOLD, 1]);
  call(['select', AXE_MOLD]);
  swapHands();
  call(['select', VESSEL]);
  use('--hold', 1);
  check('o molde de machado recusa o zinco', !!game.message(/This mold does not take this metal: zinc/) && !/Metal:[1-9]/.test(call(['inventory']).offhand?.components ?? ''));
});
