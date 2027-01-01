// Procura os quinze veios onde a conta diz que nascem, no mundo gerado, e quebra os blocos deles.
// Grava imagens.
// Uso: node tools/ingame/veins.mjs PASTA_DA_BUILD [--world NOME]
// PASTA_DA_BUILD e a que o native-build criou, com horizon-client, horizon-ctl e o mod.
import { join } from 'node:path';
import { play } from './harness.mjs';
import { VEINS, cells, holds, richness, veinsAround } from './vein-map.mjs';

/** A semente dos mundos de teste, em harness.mjs. */
const SEED = 7;
const COPPER = 'frg:copper_pickaxe';
const STONE = 'minecraft:stone_pickaxe';
/**
 * Minerio, sinal, densidade e que parte do veio e deste minerio, de docs/reference/STEEL.md. Os que
 * so nascem em parte dos biomas tem `high`, com os biomas de la, ou `some`. Os fundos, com `deep` em
 * vein-map.mjs, tem a altura do mundo e quase nunca deixam sinal fora das cavernas.
 */
/** Os biomas de montanha e de colina do jogo base, e onde procurar cada um. */
const HILLS = ['windswept_hills', 'windswept_forest', 'windswept_gravelly_hills', 'savanna_plateau', 'windswept_savanna', 'meadow', 'cherry_grove'];
const HEIGHTS = ['meadow', 'cherry_grove', 'grove', 'snowy_slopes', 'frozen_peaks', 'jagged_peaks', 'stony_peaks', 'windswept_hills', 'windswept_forest', 'windswept_gravelly_hills'];
const KINDS = {
  surface_native_copper: { ore: 'native_copper', density: 0.2 },
  surface_bismuth: { ore: 'bismuthinite', density: 0.25, some: true },
  surface_sphalerite: { ore: 'sphalerite', density: 0.25 },
  surface_hematite: { ore: 'hematite', density: 0.3 },
  surface_limonite: { ore: 'limonite', density: 0.25 },
  surface_magnetite: { ore: 'magnetite', density: 0.25 },
  surface_nickel: { ore: 'garnierite', density: 0.15 },
  surface_gold: { ore: 'native_gold', density: 0.25 },
  surface_cobaltite: { ore: 'cobaltite', density: 0.1 },
  surface_mica: { ore: 'mica', density: 0.1 },
  high_tin: { ore: 'cassiterite', density: 0.3, high: HEIGHTS },
  high_lead: { ore: 'native_silver', density: 0.2 * 0.4, high: HEIGHTS },
  high_realgar: { ore: 'realgar', density: 0.25 * (10 / 71), high: HILLS },
  deep_magnetite_olivine: { ore: 'fullers_earth', density: 0.27 * (24 / 55) },
  deep_sapphire: { ore: 'sapphire', density: 0.22 * (29 / 50) },
};
/** Altura da agua. */
const SEA = 63;
const chunk = (at) => Math.floor(at / 16);
/** Ate onde `find-block` conta em volta do jogador, em cada eixo: e uma caixa, nao uma bola. */
const SIGHT = 64;
/** Quantos blocos da forma de um veio fundo se olham para saber quanto dela e caverna. */
const SAMPLES = 120;

await play('veins', (game, [x0, , z0]) => {
  const { call, check, command, wait } = game;
  /** Imagem sem a barra nem o texto do chat, que taparia o chao. */
  const picture = (what) => {
    call(['key', 'f1', 'tap']);
    wait(5);
    call(['screenshot', join(game.home, `veins-${what}-${game.stamp}.png`)]);
    call(['key', 'f1', 'tap']);
    wait(3);
  };
  const grades = (ore) => ['poor', 'normal', 'rich'].map((grade) => `frg:${grade}_${ore}`);
  /**
   * Leva o jogador ao chao da coluna, sem contar a agua nem as folhas, e devolve a altura dele. Um
   * mapa de altura do jogo conta as folhas, e o outro, a agua: o chao e o mais baixo dos dois.
   */
  const ground = (x, z) => Math.min(...['motion_blocking_no_leaves', 'ocean_floor'].map((map) => {
    command(`execute positioned ${x} 0 ${z} positioned over ${map} run tp @s ~0.5 ~ ~0.5`);
    wait(3);
    return Math.floor(call(['state']).player.position[1]);
  }));
  /** Se onde o jogador esta e um destes biomas. */
  const isIn = (biomes) => biomes.some((biome) => (command(`execute if biome ~ ~ ~ minecraft:${biome}`).chat ?? []).some((line) => /passed/i.test(line)));
  /** Vai ao veio e conta o que ha dele no mundo. */
  const visit = (name, vein) => {
    const { ore, density, high } = KINDS[name];
    const [cx, cy, cz] = vein.center;
    command(`tp @s ${cx} 160 ${cz}`);
    wait(120);
    const floor = ground(cx, cz);
    const mountain = high && isIn(high);
    const { deep } = VEINS[name];
    if (deep) { command(`tp @s ${cx} ${cy} ${cz}`); wait(5); }
    const found = call(['find-block', `frg:${ore}_ore`, SIGHT]);
    const signs = call(['find-block', `frg:small_${ore}`, SIGHT]);
    // A busca acha tambem os vizinhos, entao a conta soma a parte de cada veio que ela alcanca.
    const [eye, lift] = [call(['state']).player.position.map(Math.floor), deep ? 0 : floor];
    let shape = 0;
    for (const other of veinsAround(SEED, name, chunk(cx), chunk(cz), 8)) {
      for (const [x, y, z] of cells(name, other)) {
        const far = [x - eye[0], y + lift - eye[1] - 1, z - eye[2]];
        if (Math.max(...far.map(Math.abs)) <= SIGHT) shape += richness(other, [x, y, z]);
      }
    }
    // Uma caverna grande tira muito de um veio fundo. O que e pedra ou o proprio minerio fica.
    let rock = 1;
    if (deep) {
      const all = [...cells(name, vein)];
      const some = Array.from({ length: SAMPLES }, (_, at) => all[Math.floor((at + 0.5) * all.length / SAMPLES)]);
      rock = some.filter((at) => !/air|water|lava/.test(call(['block', ...at]).block)).length / SAMPLES;
    }
    return { vein, floor, mountain, found, signs, rock, expected: Math.round(shape * density * rock) };
  };

  command('gamemode spectator');
  command('time set noon');
  command('effect give @s minecraft:night_vision infinite 0 true');
  /** De que minerios se achou o sinal em uma caverna. */
  const caves = {};
  for (const [name, { ore, high, some }] of Object.entries(KINDS)) {
    const { deep } = VEINS[name];
    // Os das montanhas so nascem nelas.
    const homes = [];
    if (high) {
      for (const biome of ['windswept_hills', 'meadow', 'cherry_grove', high === HILLS ? 'savanna_plateau' : 'grove']) {
        command(`execute positioned ${x0} 100 ${z0} run locate biome minecraft:${biome}`);
        wait(5);
        const at = game.message(new RegExp(`nearest minecraft:${biome} is at \\[(-?\\d+), -?[\\d~]+, (-?\\d+)\\]`));
        if (at) homes.push([Number(at[1]), Number(at[2])]);
      }
    } else homes.push([x0, z0]);
    const near = homes.map(([x, z]) => veinsAround(SEED, name, chunk(x), chunk(z), high ? 8 : 30).slice(0, high ? 4 : 10)).flat();
    const seen = [];
    // Debaixo da agua o sinal nao nasce: visita ate achar dois veios em terra, e na montanha se for o caso.
    const fits = ({ floor, mountain, signs }) => (deep ? signs.count > 0 : floor > SEA && (!high || mountain));
    for (const vein of near) if (seen.filter(fits).length < 2) seen.push(visit(name, vein));
    const show = seen.map(({ vein, floor, mountain, found, signs, rock, expected }) => ({ centro: vein.center, chao: floor, montanha: mountain, rocha: rock < 1 ? Number(rock.toFixed(2)) : undefined, conta: expected, achados: found.count, sinais: signs.count }));
    // Terra, agua, cavernas e a beira da montanha tiram parte do veio.
    const whole = seen.filter(({ found, expected }) => found.count >= expected * 0.5 && found.count <= expected * 1.6);
    check(`ha ${ore} onde a conta poe os veios, e na quantidade dela`, whole.length > 0 && (high || some || whole.length >= seen.length / 2), show);
    // Um veio cujo meio esta na montanha nunca falta, mesmo cortado na beira dela.
    if (high) check(`nenhum veio de ${ore} falta na montanha`, seen.some(({ mountain }) => mountain) && seen.every(({ mountain, found }) => !mountain || found.count > 0));
    const best = whole.sort((a, b) => b.signs.count - a.signs.count)[0];
    if (!best) continue;
    const [cx, , cz] = best.vein.center;
    command(`tp @s ${cx} 160 ${cz}`);
    wait(60);
    const { size } = VEINS[name];
    const around = veinsAround(SEED, name, chunk(cx), chunk(cz), 8);
    const placed = best.found.nearest.slice(0, 12).map(({ pos: [x, y, z] }) => {
      const top = deep ? 0 : ground(x, z);
      return around.some((vein) => holds(vein, [x, y - top, z]));
    });
    // Um tronco na coluna muda a altura do chao depois do veio pronto.
    check(`os blocos de ${ore} caem dentro da forma calculada`, placed.filter(Boolean).length >= placed.length * 0.75, placed);
    const marks = best.signs.nearest.map(({ pos: [x, , z] }) => around.some(({ center }) => Math.max(Math.abs(x - center[0]), Math.abs(z - center[2])) <= size + 15));
    check(`e o ${ore} pequeno fica ${deep ? 'nas cavernas em volta' : 'em cima'} do veio`, marks.length > 0 && marks.every(Boolean), { sinais: best.signs.count, perto: marks.filter(Boolean).length });
    if (best.signs.count) {
      const [sx, sy, sz] = best.signs.nearest[0].pos;
      command(`tp @s ${sx - 2} ${sy + 0.5} ${sz + 0.5} -90 40`);
      wait(20);
      picture(`${ore}-sinal`);
    }
    // O sinal das cavernas fica na altura do mundo que o veio diz, longe da superficie.
    const { minY, maxY } = VEINS[name];
    command(`tp @s ${cx} ${(minY + maxY) / 2 + 12} ${cz}`);
    wait(5);
    caves[ore] = call(['find-block', `frg:small_${ore}`, SIGHT]).nearest.filter(({ pos }) => pos[1] < best.floor - 20).length;
    // Sem a rocha em volta, o veio aparece.
    const top = deep ? best.vein.center[1] + 20 : ground(cx, cz);
    const reach = Math.min(size, deep ? 17 : 20);
    // Um `fill` mexe em 32 768 blocos, no maximo, e o recusado so avisa na conversa.
    const refused = [];
    for (const rock of ['stone', 'dirt', 'granite', 'diorite', 'andesite', 'gravel', 'grass_block', 'snow_block', 'sand', 'water', 'deepslate', 'tuff']) {
      for (const [from, to] of [[-45, -29], [-28, -12], [-11, 3]]) {
        const { chat = [] } = command(`fill ${cx - reach} ${top + from} ${cz - reach} ${cx + reach} ${top + to} ${cz + reach} minecraft:air replace minecraft:${rock}`);
        if (/too many/i.test(chat.join(' '))) refused.push(rock);
      }
    }
    check(`a rocha em volta do veio de ${ore} sai da imagem`, !refused.length, refused);
    wait(40);
    command(`tp @s ${cx - reach + 1} ${top - 10} ${cz + 0.5} -90 10`);
    wait(20);
    picture(`${ore}-veio`);
  }

  check('quase todo veio deixa sinais tambem nas cavernas', Object.values(caves).filter(Boolean).length >= 11, caves);

  // Longe das montanhas nao ha estanho nem prata, mesmo onde a conta os poria.
  const flat = ['high_tin', 'high_lead'].flatMap((name) => veinsAround(SEED, name, chunk(x0), chunk(z0), 12).slice(0, 3)
    .map((vein) => {
      command(`tp @s ${vein.center[0]} 160 ${vein.center[2]}`);
      wait(100);
      const top = ground(vein.center[0], vein.center[2]);
      return { veio: name, centro: vein.center, montanha: isIn(HEIGHTS), achados: call(['find-block', `frg:${KINDS[name].ore}_ore`, 48]).count, chao: top };
    }));
  const low = flat.filter(({ montanha }) => !montanha);
  check('fora da montanha nao ha estanho nem prata', low.length > 0 && low.every(({ achados }) => achados === 0), flat);

  // O que cada bloco da, e com que picareta.
  const [x, y, z] = [x0, 200, z0];
  command(`tp @s ${x} 200 ${z}`);
  wait(60);
  command(`fill ${x - 4} ${y - 1} ${z - 4} ${x + 6} ${y - 1} ${z + 4} minecraft:stone`);
  command('gamemode survival');
  command(`tp @s ${x} ${y} ${z}`);
  command('clear @s');
  game.give([COPPER, 1], [STONE, 1]);
  const dig = (ore, tool, times) => {
    call(['select', tool]);
    for (let i = 0; i < times; i += 1) {
      command(`setblock ${x + 2} ${y} ${z} frg:${ore}_ore`);
      wait(3);
      call(['break', x + 2, y, z]);
    }
    wait(10);
    const got = grades(ore).map((item) => game.owned(item));
    command('kill @e[type=item]');
    for (const item of grades(ore)) command(`clear @s ${item}`);
    wait(5);
    return got;
  };
  const sum = (counts) => counts.reduce((total, count) => total + count, 0);
  const green = dig('garnierite', COPPER, 6);
  check('a picareta de cobre tira um minerio bruto de cada garnierita', sum(green) === 6, green);
  // Seis cavadas nao distinguem 60% de 20%; o sorteio do mesmo saque, sim.
  for (let i = 0; i < 100; i += 1) command('loot give @s loot frg:blocks/garnierite_ore');
  wait(5);
  const drawn = grades('garnierite').map((item) => game.count(item));
  check('de cem, uns sessenta sao normais, vinte pobres e vinte ricos', sum(drawn) === 100 && drawn[1] >= 45 && drawn[1] <= 75 && drawn[0] >= 8 && drawn[2] >= 8, drawn);
  for (const item of grades('garnierite')) command(`clear @s ${item}`);
  const refused = dig('garnierite', STONE, 2);
  check('a de pedra nao a colhe', sum(refused) === 0, refused);
  const others = ['native_gold', 'native_silver', 'cassiterite', 'cobaltite', 'mica', 'fullers_earth', 'sapphire', 'realgar', 'native_copper', 'bismuthinite', 'sphalerite', 'hematite', 'limonite', 'magnetite'].map((ore) => sum(dig(ore, STONE, 2)));
  check('mas colhe os outros catorze', others.length === 14 && others.every((count) => count === 2), others);
}, { draws: true, platform: false });
