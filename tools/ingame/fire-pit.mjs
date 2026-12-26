// Joga com a fogueira no jogo de verdade, sem janela, e confere o que acontece. Ela comeca
// apagada e vazia, por comando; montar com gravetos e acendedor fica em setup.mjs.
// Uso: node tools/ingame/fire-pit.mjs PASTA_DA_BUILD [--world NOME]
// PASTA_DA_BUILD e a que o native-build criou, com horizon-client, horizon-ctl e o mod.
import { play } from './harness.mjs';

const LOG = 'minecraft:oak_log';
const FLINT = 'minecraft:flint_and_steel';

await play('fire-pit', (game, pos) => {
  const click = (item) => {
    game.click(pos, item);
    const ticks = game.ticks();
    game.wait(5);
    const seen = game.message(/Fire Pit: (\d+) °C, (\d+) logs, (lit|unlit)/);
    return seen && { temperature: Number(seen[1]), logs: Number(seen[2]), flame: seen[3], ticks };
  };
  const wear = () => game.call(['inventory']).hotbar.find((slot) => slot.item === FLINT)?.durability_left;

  game.give([LOG, 8], [FLINT, 1]);
  game.command('gamemode survival');
  game.wait(5);

  game.command(`setblock ${pos.join(' ')} tfg:fire_pit`);
  game.wait(3);
  const block = game.block(pos);
  game.check('a fogueira comeca apagada', block.includes('tfg:fire_pit') && !game.isLit(pos), block);

  click(FLINT);
  game.check('sem combustivel nao acende', !game.isLit(pos));

  const before = game.count(LOG);
  let seen;
  for (let i = 0; i < 3; i += 1) seen = click(LOG);
  game.check('guarda 3 toras', seen?.logs === 3, seen);
  const after = game.count(LOG);
  game.check('consome as toras no modo sobrevivencia', before - after === 3, `${before} -> ${after}`);

  seen = click(FLINT);
  game.check('acende com isqueiro', seen?.flame === 'lit' && game.isLit(pos), seen);
  const once = wear();
  game.check('acender gasta 1 de durabilidade', once === 63, once);

  game.wait(60);
  const early = click(FLINT);
  game.wait(100);
  const later = click(FLINT);
  game.check('esquenta com o tempo', later?.temperature > early?.temperature, { early, later });
  game.check('isqueiro em fogueira acesa nao gasta', wear() === once, wear());
  const degrees = later?.temperature - early?.temperature;
  const ticks = later?.ticks - early?.ticks;
  game.check('aquece 1 grau por tick', ticks >= 100 && Math.abs(degrees - ticks) <= 5, `${degrees} graus em ${ticks} ticks`);

  game.reopen();
  game.check('continua acesa depois de reabrir o mundo', game.isLit(pos), game.block(pos));
  const back = click(FLINT);
  game.check('temperatura e toras persistem', back?.temperature >= later?.temperature && back?.logs === later?.logs, { antes: later, depois: back });

  const logs = game.count(LOG);
  game.call(['select', game.emptySlot()]);
  game.call(['break', ...pos]);
  game.wait(10);
  game.call(['collect', 6], { allowError: true });
  game.wait(20);
  game.check('quebrar devolve as toras nao queimadas', game.count(LOG) - logs === back?.logs, `${logs} -> ${game.count(LOG)}`);
});
