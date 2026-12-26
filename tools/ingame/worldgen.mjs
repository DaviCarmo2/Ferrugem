// Procura cobre solto no mundo gerado, visitando regioes distantes, sem janela.
// Uso: node tools/ingame/worldgen.mjs PASTA_DA_BUILD [--world NOME]
// PASTA_DA_BUILD e a que o native-build criou, com horizon-client, horizon-ctl e o mod.
import { play } from './harness.mjs';

const COPPER = 'tfg:small_native_copper';
const REGIONS = 6;
const STEP = 512;

await play('worldgen', (game, [x, , z]) => {
  const { call, check } = game;
  const spots = [];
  const pieces = [];
  for (let i = 0; i < REGIONS; i += 1) {
    call(['tp', x + STEP * (i + 1), 200, z]);
    // Tempo para a regiao ser gerada em volta do jogador.
    game.wait(100);
    const found = call(['find-block', COPPER, 128]);
    spots.push(found.count);
    // Com a regiao ainda carregada, o chao de cada pedaco.
    pieces.push(...found.nearest.map(({ pos: [px, py, pz] }) => call(['block', px, py - 1, pz]).block));
  }
  const total = spots.reduce((sum, count) => sum + count, 0);
  check('ha cobre solto em alguma regiao', total > 0, { por_regiao: spots });
  check('os mais proximos de cada regiao estao em chao firme, fora do gelo', pieces.length > 0 && !pieces.some((ground) => /:(air|water|.*ice)$/.test(ground)),
    { conferidos: pieces.length, chao: [...new Set(pieces)] });
});
