// Joga com a fogueira no jogo de verdade, sem janela, e confere o que acontece. Ela comeca
// apagada e vazia, por comando; montar com gravetos e acendedor fica em setup.mjs.
// Uso: node tools/ingame/fire-pit.mjs PASTA_DA_BUILD [--world NOME]
// PASTA_DA_BUILD e a que o native-build criou, com horizon-client, horizon-ctl e o mod.
import { play } from './harness.mjs';

const LOG = 'minecraft:oak_log';
const FLINT = 'minecraft:flint_and_steel';
const ASH = 'tfg:wood_ash';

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

  // Cada tora que queima deixa uma cinza, metade das vezes. Sao 80 sorteios: fora de 20 a 60, so
  // uma vez em cem mil.
  const ash = () => Number((game.command(`data get block ${pos.join(' ')} Ash`).chat ?? []).join(' ').match(/block data: (\d+)/)?.[1]);
  let left = 0;
  for (let i = 0; i < 20; i += 1) {
    game.command(`data merge block ${pos.join(' ')} {Burnt:4,Ash:0}`);
    game.wait(2);
    left += ash();
  }
  game.check('metade das toras queimadas deixa cinza', left >= 20 && left <= 60, `${left} de 80`);
  for (let i = 0; i < 12; i += 1) { game.command(`data merge block ${pos.join(' ')} {Burnt:4}`); game.wait(2); }
  game.check('a fogueira guarda ate oito cinzas', ash() === 8, ash());
  game.click(pos, game.emptySlot());
  game.wait(5);
  game.check('acesa, ninguem tira a cinza', game.count(ASH) === 0 && ash() === 8, { mao: game.count(ASH), fogueira: ash() });
  game.command(`data merge block ${pos.join(' ')} {BurnTicks:1,Fuel:[]}`);
  game.until(() => !game.isLit(pos));
  game.click(pos, game.emptySlot());
  game.wait(5);
  const raked = game.count(ASH);
  game.check('apagada, a mao vazia tira as oito', raked === 8 && ash() === 0, { mao: raked, fogueira: ash() });
  game.command(`data merge block ${pos.join(' ')} {Ash:3}`);
  back.logs = 2;
  for (let i = 0; i < back.logs; i += 1) click(LOG);

  const logs = game.count(LOG);
  game.call(['select', game.emptySlot()]);
  game.call(['break', ...pos]);
  game.wait(10);
  game.call(['collect', 6], { allowError: true });
  game.wait(20);
  game.check('quebrar devolve as toras nao queimadas', game.count(LOG) - logs === back?.logs, `${logs} -> ${game.count(LOG)}`);
  game.check('e solta a cinza', game.count(ASH) === raked + 3, game.count(ASH));
});
