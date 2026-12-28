// A bancada da borracha, no jogo de verdade: das cabecas forjadas e do po ate a prensa,
// o braco mecanico, as maquinas a vapor e a primeira carcaca, tudo pelas receitas do pack.
// Uso: node tools/ingame/rubber-bench.mjs PASTA_DA_BUILD [--world NOME]
// PASTA_DA_BUILD e a que o native-build criou, com horizon-client, horizon-ctl e o mod.
import { AXE, CHISEL, CUTTER, DRIVER, FILE, HAMMER, MALLET, MORTAR, RECIPES, SAW, TOOLS, WRENCH, full } from './bench.mjs';
import { play } from './harness.mjs';

/** A ordem em que cada uma usa o que as outras deixaram. */
const ORDER = [
  FILE, CHISEL, MORTAR, 'quartz_sand_dust', 'flint_dust', 'tiny_flint_dust', 'glass_dust', 'empty_mold',
  MALLET, ...Array(2).fill('treated_lumber'), ...Array(3).fill('treated_wood'), 'artisan_table', 'hardwood_strip', 'hardwood_dust', 'hardwood_dust', 'chipboard_composite',
  ...Array(6).fill('red_alloy_wire'), ...Array(3).fill('electron_tube'), 'steel_shaft',
  ...Array(2).fill('steel_cogwheel'), 'hand_crank', 'basin', 'depot', 'brass_hand', 'deployer', 'fluid_pipe',
  'steel_mechanical_pump', 'ulv_machine_casing', ...Array(3).fill('minecraft:piston'), 'vacuum_chamber',
  'steam_alloy_smelter', 'steam_compressor', ...Array(4).fill('tin_wire'), ...Array(4).fill('tin_cable'),
  'lv_machine_casing', 'lv_machine_hull', 'magnetic_iron_rod', 'lv_electric_motor', 'steel_huge_pipe',
  'resin_circuit_board', 'drying_mat', 'resistor', 'fluid_tank', 'spout',
];

await play('rubber-bench', (game, pos) => {
  const { check, command, count, wait } = game;
  const bench = pos;
  const has = (item) => game.slots().find((seen) => seen.item === item);
  command('gamemode survival');
  command(`setblock ${bench.join(' ')} minecraft:crafting_table`);
  command('clear @s');
  wait(5);
  game.give(...[HAMMER, DRIVER, CUTTER, WRENCH, SAW, AXE].map((tool) => [full(tool), 1]));
  const lay = (grid) => { game.click(bench); wait(4); for (const [item, slots] of grid) game.fill(full(item), slots); };

  // O jogo base faria um pistao de ferro e redstone. A receita do pack pede engrenagem e liga.
  game.give(['minecraft:oak_planks', 3], ['minecraft:cobblestone', 4], ['minecraft:iron_ingot', 1], ['minecraft:redstone', 1]);
  lay([['minecraft:oak_planks', [0, 1, 2]], ['minecraft:cobblestone', [3, 5, 6, 8]], ['minecraft:iron_ingot', [4]], ['minecraft:redstone', [7]]]);
  game.craft();
  wait(20);
  const real = (item) => { command(`clear @s ${item} 0`); wait(2); return Number(game.message(/Found (\d+) matching|No items were found/)?.[1] ?? 0); };
  check('a receita facil do pistao nao da nada', real('minecraft:piston') === 0, real('minecraft:piston'));
  for (const item of ['oak_planks', 'cobblestone', 'iron_ingot', 'redstone', 'piston']) command(`clear @s minecraft:${item}`);
  wait(5);

  // Cada receita usa o que as anteriores deixaram; so o que falta entra por comando.
  const broken = [];
  const brought = new Set();
  for (const result of ORDER) {
    const [amount, grid] = RECIPES[result];
    const missing = grid.map(([item, slots]) => [full(item), slots.length - count(full(item))]).filter(([, short]) => short > 0);
    if (missing.length) game.give(...missing);
    for (const [item] of missing) brought.add(item);
    const before = count(full(result));
    lay(grid);
    game.craft();
    wait(3);
    const made = count(full(result)) - before;
    // A ferramenta volta gasta. A que acabou de sair e outra conta.
    const tools = grid.map(([item]) => item).filter((item) => TOOLS.includes(item) && item !== result);
    const kept = tools.every((tool) => count(full(tool)) === 1 && /damage/.test(has(full(tool))?.components ?? ''));
    const left = grid.filter(([item]) => !TOOLS.includes(item) && item !== result && result !== full(item));
    if (made !== amount || !kept) broken.push({ result, made, amount, tools: tools.map((tool) => count(full(tool))), left: left.map(([item]) => [item, count(full(item))]) });
    // Sem isto a mochila enche: sobra so o que outra receita ainda usa.
    command('kill @e[type=item]');
  }
  check(`as ${ORDER.length} receitas da bancada dao o que o pack diz, e as ferramentas voltam gastas`, broken.length === 0, broken.slice(0, 6));
  check('a prensa, o braco, as duas maquinas e a carcaca ficam prontos', ['vacuum_chamber', 'deployer', 'steam_alloy_smelter', 'steam_compressor', 'lv_machine_hull'].every((item) => count(full(item)) === 1));
  const cheated = ORDER.map(full).filter((item) => brought.has(item));
  check('nada do que a bancada faz entrou por comando', !cheated.length, cheated);
}, { draws: true });
