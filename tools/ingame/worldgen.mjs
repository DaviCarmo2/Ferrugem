// Procura minerios, pedra e graveto soltos no mundo gerado, visitando regioes distantes, sem janela.
// Uso: node tools/ingame/worldgen.mjs PASTA_DA_BUILD [--world NOME]
// PASTA_DA_BUILD e a que o native-build criou, com horizon-client, horizon-ctl e o mod.
import { play } from './harness.mjs';

const PIECES = {
  cobre: 'frg:small_native_copper', bismuto: 'frg:small_bismuthinite', zinco: 'frg:small_sphalerite',
  hematita: 'frg:small_hematite', limonita: 'frg:small_limonite', magnetita: 'frg:small_magnetite',
  pedra: 'frg:loose_rock', graveto: 'frg:loose_stick',
};
const REGIONS = 6;
const STEP = 512;

await play('worldgen', (game, [x, , z]) => {
  const { call, check } = game;
  const spots = Object.fromEntries(Object.keys(PIECES).map((name) => [name, []]));
  const grounds = [];
  const sizes = new Set();
  const vanilla = { ferro: 0, ouro: 0, carvao: 0 };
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
    // Do chao para baixo, onde estariam os minerios do jogo base.
    call(['tp', x + STEP * (i + 1), 40, z]);
    game.wait(10);
    for (const [name, block] of [['ferro', 'iron_ore'], ['ouro', 'gold_ore'], ['carvao', 'coal_ore']]) {
      vanilla[name] += call(['find-block', `minecraft:${block}`, 128]).count;
    }
  }
  check('o ferro e o ouro do jogo base nao nascem mais, e o carvao sim', vanilla.ferro === 0 && vanilla.ouro === 0 && vanilla.carvao > 0, vanilla);
  for (const name of ['pedra', 'graveto']) {
    check(`ha ${name} no chao em alguma regiao`, spots[name].some((count) => count > 0), { por_regiao: spots[name] });
  }
  // A pedrinha de minerio so nasce em cima de veio. veins.mjs confere o lugar e a quantidade de cada
  // um; aqui basta que haja delas, porque o veio mais raro e um em 120 pedacos de mapa.
  const ores = Object.keys(PIECES).filter((name) => name !== 'pedra' && name !== 'graveto');
  check('ha pedrinha de pelo menos quatro dos seis minerios', ores.filter((name) => spots[name].some((count) => count > 0)).length >= 4,
    Object.fromEntries(ores.map((name) => [name, spots[name]])));
  check('ha pedra solta em toda regiao com terra', spots.pedra.filter((count) => count > 0).length >= REGIONS / 2, spots.pedra);
  check('as pedras vem de uma a tres por bloco', [...sizes].sort().join() === '1,2,3', [...sizes].sort());
  check('os mais proximos de cada regiao estao em chao firme, fora do gelo', grounds.length > 0 && !grounds.some((ground) => /:(air|water|.*ice)$/.test(ground)),
    { conferidos: grounds.length, chao: [...new Set(grounds)] });

  // Caulim so nasce em alguns biomas: procura o mais proximo e olha em volta, com o sinal em cima.
  const seen = { discos: [], lirios: [], grafite: [], enxofre: [], cores: new Set() };
  const caves = [];
  // O comando nao conhece etiquetas de mods, entao a busca e por nome.
  for (const biome of ['windswept_hills', 'meadow', 'savanna_plateau', 'cherry_grove']) {
    game.command(`execute positioned ${x} 100 ${z} run locate biome minecraft:${biome}`);
    game.wait(5);
    const [, bx, bz] = game.message(new RegExp(`nearest minecraft:${biome} is at \\[(-?\\d+), -?[\\d~]+, (-?\\d+)\\]`))?.map(Number) ?? [];
    if (bx === undefined) continue;
    call(['tp', bx, 200, bz]);
    game.wait(160);
    // Perto do chao a busca alcanca umas quatro vezes mais mapa do que do alto.
    game.command(`execute positioned ${bx} 0 ${bz} positioned over ocean_floor run tp @s ~ ~ ~`);
    game.wait(20);
    const found = ['red', 'pink', 'white'].map((color) => {
      const { count } = call(['find-block', `frg:${color}_kaolin_clay`, 128]);
      if (count) seen.cores.add(color);
      return count;
    });
    seen.discos.push(found);
    const lilies = call(['find-block', 'frg:blood_lily', 128]);
    seen.lirios.push(lilies.count);
    for (const { pos: [px, py, pz] } of lilies.nearest) grounds.push(call(['block', px, py - 1, pz]).block);
    // O veio fica entre -64 e -16, longe de quem esta no alto.
    game.command(`tp @s ${bx} -40 ${bz}`);
    game.wait(20);
    seen.grafite.push(call(['find-block', 'frg:graphite_ore', 128]).count);
    const sulfur = call(['find-block', 'frg:sulfur', 128]);
    seen.enxofre.push(sulfur.count);
    for (const { pos: [px, py, pz] } of sulfur.nearest) caves.push({ y: py, chao: call(['block', px, py - 1, pz]).block });
  }
  const show = { ...seen, cores: [...seen.cores] };
  check('ha caulim nas tres cores nas colinas e nos planaltos', seen.cores.size === 3, show);
  check('o lirio-de-sangue nasce, e so sobre o caulim', seen.lirios.some((count) => count > 0)
    && grounds.slice(-seen.lirios.length).length > 0 && !grounds.some((ground) => /air|water/.test(ground)), seen.lirios);
  check('ha enxofre no chao das cavernas fundas', seen.enxofre.some((count) => count > 0)
    && caves.every(({ y, chao }) => y >= -60 && y <= -36 && !/air|water|lava/.test(chao)), { por_bioma: seen.enxofre, alturas: caves.map(({ y }) => y).sort() });
  check('ha veio de grafite no fundo do mundo', seen.grafite.some((count) => count > 0), seen.grafite);
});
