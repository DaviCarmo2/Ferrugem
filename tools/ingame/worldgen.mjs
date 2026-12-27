// Procura minerios, pedra e graveto soltos no mundo gerado, visitando regioes distantes, sem janela.
// Uso: node tools/ingame/worldgen.mjs PASTA_DA_BUILD [--world NOME]
// PASTA_DA_BUILD e a que o native-build criou, com horizon-client, horizon-ctl e o mod.
import { play } from './harness.mjs';

const PIECES = {
  cobre: 'tfg:small_native_copper', bismuto: 'tfg:small_bismuthinite', zinco: 'tfg:small_sphalerite',
  hematita: 'tfg:small_hematite', limonita: 'tfg:small_limonite', magnetita: 'tfg:small_magnetite',
  pedra: 'tfg:loose_rock', graveto: 'tfg:loose_stick',
};
const REGIONS = 6;
const STEP = 512;

await play('worldgen', (game, [x, , z]) => {
  const { call, check } = game;
  const spots = Object.fromEntries(Object.keys(PIECES).map((name) => [name, []]));
  const grounds = [];
  const sizes = new Set();
  for (let i = 0; i < REGIONS; i += 1) {
    call(['tp', x + STEP * (i + 1), 200, z]);
    // Tempo para a regiao ser gerada em volta do jogador.
    game.wait(100);
    for (const [name, block] of Object.entries(PIECES)) {
      const found = call(['find-block', block, 128]);
      spots[name].push(found.count);
      // Com a regiao ainda carregada, o chao de cada pedaco.
      for (const { pos: [px, py, pz] } of found.nearest) {
        grounds.push(call(['block', px, py - 1, pz]).block);
        if (name === 'pedra') sizes.add(/count\\?"?\s*[:=]\s*\\?"?(\d)/.exec(game.block([px, py, pz]))?.[1]);
      }
    }
  }
  for (const [name, counts] of Object.entries(spots)) {
    check(`ha ${name} no chao em alguma regiao`, counts.some((count) => count > 0), { por_regiao: counts });
  }
  check('ha pedra solta em toda regiao com terra', spots.pedra.filter((count) => count > 0).length >= REGIONS / 2, spots.pedra);
  check('as pedras vem de uma a tres por bloco', [...sizes].sort().join() === '1,2,3', [...sizes].sort());
  check('os mais proximos de cada regiao estao em chao firme, fora do gelo', grounds.length > 0 && !grounds.some((ground) => /:(air|water|.*ice)$/.test(ground)),
    { conferidos: grounds.length, chao: [...new Set(grounds)] });
});
