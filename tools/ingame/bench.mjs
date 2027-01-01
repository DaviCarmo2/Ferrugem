// As receitas de bancada da borracha em diante, de `mods/frg/data/frg/recipe`: resultado, quantos e a
// grade em pares [item, espacos]. Sem espaco de nomes, o item e do mod.
export const full = (name) => (name.includes(':') ? name : `frg:${name}`);
export const [HAMMER, DRIVER, CUTTER, WRENCH, SAW] = ['stone_hammer', 'copper_screwdriver', 'copper_wire_cutter', 'copper_wrench', 'copper_saw'];
export const [FILE, CHISEL, MORTAR, AXE] = ['copper_file', 'copper_chisel', 'bronze_mortar', 'copper_axe'];
export const MALLET = 'wooden_mallet';
export const TOOLS = [HAMMER, DRIVER, CUTTER, WRENCH, SAW, FILE, CHISEL, MORTAR, AXE];
export const RECIPES = {
  [FILE]: [1, [['copper_file_head', [0]], ['steel_rod', [1]]]],
  [CHISEL]: [1, [['copper_chisel_head', [1]], ['minecraft:stick', [4]]]],
  [MORTAR]: [1, [[CHISEL, [0]], ['bronze_ingot', [1]], ['minecraft:granite', [4]]]],
  // As maquinas de minerio, e o semicondutor em montinhos.
  ore_washer: [1, [['tin_rotor', [0, 2]], ['minecraft:glass', [1]], ['basic_electronic_circuit', [3, 5]], ['lv_electric_motor', [4]], ['tin_cable', [6, 8]], ['lv_machine_hull', [7]]]],
  centrifuge: [1, [['basic_electronic_circuit', [0, 2, 6, 8]], ['lv_electric_motor', [1, 7]], ['tin_cable', [3, 5]], ['lv_machine_hull', [4]]]],
  thermal_centrifuge: [1, [['basic_electronic_circuit', [0, 2]], ['lv_electric_motor', [1, 7]], ['copper_quadruple_wire', [3, 5]], ['lv_machine_hull', [4]], ['tin_cable', [6, 8]]]],
  // As da baquelite.
  distillery: [1, [['minecraft:glass', [0, 2]], ['copper_spring', [1]], ['basic_electronic_circuit', [3, 5]], ['lv_machine_hull', [4]], ['tin_cable', [6, 8]], ['lv_electric_pump', [7]]]],
  electrolyzer: [1, [['gold_wire', [0, 2, 3, 5]], ['minecraft:glass', [1]], ['lv_machine_hull', [4]], ['basic_electronic_circuit', [6, 8]], ['tin_cable', [7]]]],
  forming_press: [1, [['tin_cable', [0, 2, 6, 8]], ['lv_electric_piston', [1, 7]], ['basic_electronic_circuit', [3, 5]], ['lv_machine_hull', [4]]]],
  // Da media tensao.
  mv_machine_casing: [1, [['aluminium_plate', [0, 1, 2, 3, 5, 6, 7, 8]], [WRENCH, [4]]]],
  mv_machine_hull: [1, [['bakelite_plate', [0, 2, 6, 8]], ['aluminium_plate', [1, 7]], ['copper_cable', [3, 5]], ['mv_machine_casing', [4]]]],
  aluminium_huge_pipe: [1, [['aluminium_double_plate', [0, 1, 2, 6, 7, 8]], [WRENCH, [3]], [HAMMER, [5]]]],
  mv_electric_motor: [1, [['copper_cable', [0, 8]], ['cupronickel_double_wire', [1, 3, 5, 7]], ['aluminium_rod', [2, 6]], ['magnetic_steel_rod', [4]]]],
  magnalium_bolt: [2, [[SAW, [0]], ['magnalium_rod', [4]]]],
  magnalium_screw: [1, [[FILE, [0]], ['magnalium_bolt', [1, 3]]]],
  magnalium_ring: [1, [[HAMMER, [0]], [FILE, [3]], ['magnalium_rod', [4]]]],
  magnalium_rotor: [1, [['magnalium_plate', [0, 2, 6, 8]], [HAMMER, [1]], ['magnalium_screw', [3]], ['magnalium_ring', [4]], [FILE, [5]], [DRIVER, [7]]]],
  polarizer: [1, [['tin_wire', [0, 2, 6, 8]], ['iron_rod', [1, 7]], ['tin_cable', [3, 5]], ['lv_machine_hull', [4]]]],
  lv_transformer: [1, [['tin_cable', [1, 2, 7, 8]], ['copper_cable', [3]], ['lv_machine_hull', [4]]]],
  mv_electrolyzer: [1, [['silver_wire', [0, 2, 3, 5]], ['minecraft:glass', [1]], ['mv_machine_hull', [4]], ['good_electronic_circuit', [6, 8]], ['copper_cable', [7]]]],
  mv_steam_turbine: [1, [['aluminium_huge_pipe', [0, 2]], ['good_electronic_circuit', [1]], ['magnalium_rotor', [3, 5]], ['mv_machine_hull', [4]], ['mv_electric_motor', [6, 8]], ['copper_cable', [7]]]],
  small_gallium_arsenide_dust: [4, [['gallium_arsenide_dust', [0]]]],
  // Vidro.
  quartz_sand_dust: [1, [['minecraft:sand', [1]], [MORTAR, [4]]]],
  flint_dust: [1, [['minecraft:flint', [1]], [MORTAR, [4]]]],
  tiny_flint_dust: [9, [['flint_dust', [4]]]],
  glass_dust: [1, [['quartz_sand_dust', [0]], ['tiny_flint_dust', [1]]]],
  empty_mold: [1, [[HAMMER, [0]], [FILE, [1]], ['steel_plate', [3, 4, 6, 7]]]],
  // A mesa de artesao, e o maco que ela usa.
  [MALLET]: [1, [['minecraft:oak_planks', [0, 1, 3, 4, 6, 7]], ['minecraft:stick', [5]]]],
  treated_lumber: [8, [['lumber', [0, 1, 2, 3, 5, 6, 7, 8]], ['conifer_rosin', [4]]]],
  treated_wood: [1, [['treated_lumber', [0, 1, 3, 4]]]],
  artisan_table: [1, [['bismuth_bronze_screw', [0, 2]], ['treated_wood', [1, 6, 8]], ['wrought_iron_double_plate', [3, 4, 5]]]],
  // Madeira.
  hardwood_strip: [4, [['minecraft:stripped_jungle_log', [0]], [AXE, [1]]]],
  hardwood_dust: [1, [['small_hardwood_dust', [0, 1, 3, 4]]]],
  chipboard_composite: [2, [['hardwood_dust', [0, 1]], ['conifer_rosin', [2]]]],
  // Valvulas, duas para a prensa e uma para o braco.
  red_alloy_wire: [1, [['red_alloy_plate', [0]], [CUTTER, [1]]]],
  electron_tube: [1, [[DRIVER, [0]], ['glass_tube', [1]], [CUTTER, [2]], ['steel_bolt', [3, 5]], ['wood_plate', [4]], ['red_alloy_wire', [6, 8]], ['wrought_iron_plate', [7]]]],
  // Eixo, roda e manivela.
  steel_shaft: [9, [['steel_plate', [0]], [SAW, [1]]]],
  steel_cogwheel: [1, [['steel_shaft', [0]], ['wrought_iron_small_gear', [1]]]],
  hand_crank: [1, [['lumber', [0, 1, 2]], ['black_bronze_rod', [5]]]],
  // Bacia, suporte e braco.
  basin: [1, [['wrought_iron_ingot', [0, 2]], [HAMMER, [1]], ['minecraft:iron_ingot', [4]]]],
  depot: [1, [['wrought_iron_double_plate', [1]], ['andesite_casing', [4]]]],
  brass_hand: [1, [[HAMMER, [1]], ['brass_ingot', [2]], ['brass_bolt', [3, 4, 7]], [FILE, [5]]]],
  deployer: [1, [['steel_cogwheel', [1]], [WRENCH, [3]], ['shadow_steel_casing', [4]], ['electron_tube', [5]], ['brass_hand', [7]], [DRIVER, [8]]]],
  // A prensa.
  fluid_pipe: [1, [['copper_plate', [0, 2]], [HAMMER, [1]]]],
  steel_mechanical_pump: [1, [['conifer_rosin', [1, 7]], ['steel_screw', [2, 8]], [WRENCH, [3]], ['fluid_pipe', [4]], ['steel_cogwheel', [5]]]],
  ulv_machine_casing: [1, [['wrought_iron_plate', [0, 1, 2, 3, 5, 6, 7, 8]], [WRENCH, [4]]]],
  'minecraft:piston': [1, [['minecraft:oak_planks', [0, 1, 2]], ['wrought_iron_small_gear', [3, 5]], ['minecraft:oak_fence', [4]], ['minecraft:cobblestone', [6, 8]], ['red_alloy_plate', [7]]]],
  vacuum_chamber: [1, [['electron_tube', [0, 2]], ['steel_mechanical_pump', [1]], ['blue_steel_spring', [3]], ['ulv_machine_casing', [4]], ['precision_mechanism', [5]], ['black_steel_plate', [6, 8]], ['minecraft:piston', [7]]]],
  // As maquinas a vapor.
  steam_alloy_smelter: [1, [['black_steel_rod', [0, 2]], ['steel_plate', [1, 6, 8]], ['wrought_iron_plate', [3, 5]], ['steel_brick_casing', [4]], ['tin_alloy_small_pipe', [7]]]],
  steam_compressor: [1, [['tin_alloy_small_pipe', [0, 2]], ['steel_plate', [1]], ['minecraft:piston', [3, 5]], ['steel_brick_casing', [4]], ['wrought_iron_plate', [6, 8]], ['black_steel_ingot', [7]]]],
  // Com a placa de borracha, o cabo e a carcaca.
  tin_wire: [1, [['tin_plate', [0]], [CUTTER, [1]]]],
  tin_cable: [1, [['tin_wire', [0]], ['rubber_plate', [1]]]],
  lv_machine_casing: [1, [['steel_plate', [0, 1, 2, 3, 5, 6, 7, 8]], [WRENCH, [4]]]],
  lv_machine_hull: [1, [['red_steel_plate', [0, 2]], ['steel_plate', [1]], ['tin_cable', [3, 5]], ['lv_machine_casing', [4]]]],
  // Motor e cano enorme.
  magnetic_iron_rod: [1, [['iron_rod', [0]], ['minecraft:redstone', [1, 2, 3, 4]]]],
  lv_electric_motor: [1, [['tin_cable', [0, 8]], ['copper_wire', [1, 3, 5, 7]], ['iron_rod', [2, 6]], ['magnetic_iron_rod', [4]]]],
  steel_huge_pipe: [1, [['steel_double_plate', [0, 1, 2, 6, 7, 8]], [WRENCH, [3]], [HAMMER, [5]]]],
  resin_circuit_board: [3, [['sticky_resin', [0, 1, 2, 6, 7, 8]], ['wood_plate', [3, 4, 5]]]],
  // Vidro de bloco e vidraca.
  silica_glass_batch: [4, [['minecraft:sand', [0, 1, 3, 4]], ['soda_ash', [2]], ['lime', [5]]]],
  'minecraft:glass_pane': [2, [[SAW, [0]], ['minecraft:glass', [1]]]],
  // Papel, resistor, bocal e a trefila.
  drying_mat: [1, [['minecraft:kelp', [0, 1, 2]]]],
  resistor: [2, [['sticky_resin', [0, 2]], ['minecraft:paper', [1, 7]], ['copper_wire', [3, 5]], ['charcoal_powder', [4]]]],
  fluid_tank: [1, [['copper_bolt', [0, 2, 6, 8]], [DRIVER, [1]], ['copper_plate', [3, 5]], ['minecraft:glass_pane', [4]], [WRENCH, [7]]]],
  spout: [1, [[WRENCH, [0]], ['fluid_tank', [1]], [DRIVER, [2]], ['rubber_plate', [4]]]],
  cobalt_brass_rotor: [1, [['cobalt_brass_plate', [0, 2, 6, 8]], [HAMMER, [1]], ['cobalt_brass_screw', [3]], ['cobalt_brass_ring', [4]], [FILE, [5]], [DRIVER, [7]]]],
  steam_turbine: [1, [['steel_huge_pipe', [0, 2]], ['basic_electronic_circuit', [1]], ['cobalt_brass_rotor', [3, 5]], ['lv_machine_hull', [4]], ['lv_electric_motor', [6, 8]], ['tin_cable', [7]]]],
  wiremill: [1, [['lv_electric_motor', [0, 2, 6, 8]], ['tin_cable', [1, 7]], ['basic_electronic_circuit', [3, 5]], ['lv_machine_hull', [4]]]],
  // Pistao, esteira e braco, e as duas maquinas que eles fazem.
  lv_electric_piston: [1, [['steel_plate', [0, 1, 2]], ['tin_cable', [3, 6]], ['steel_rod', [4, 5]], ['lv_electric_motor', [7]], ['steel_small_gear', [8]]]],
  lv_conveyor_module: [1, [['rubber_plate', [0, 1, 2, 6, 7, 8]], ['lv_electric_motor', [3, 5]], ['tin_cable', [4]]]],
  lv_robot_arm: [1, [['tin_cable', [0, 1, 2]], ['lv_electric_motor', [3, 5]], ['steel_rod', [4, 8]], ['lv_electric_piston', [6]], ['basic_electronic_circuit', [7]]]],
  bender: [1, [['lv_electric_piston', [0, 2]], ['steel_plate', [1]], ['basic_electronic_circuit', [3, 5]], ['lv_machine_hull', [4]], ['lv_electric_motor', [6, 8]], ['tin_cable', [7]]]],
  assembler: [1, [['lv_robot_arm', [0, 2]], ['basic_electronic_circuit', [1, 7]], ['lv_conveyor_module', [3, 5]], ['lv_machine_hull', [4]], ['tin_cable', [6, 8]]]],
  // A linha da borracha.
  tin_rotor: [1, [['tin_plate', [0, 2, 6, 8]], [HAMMER, [1]], ['tin_screw', [3]], ['tin_ring', [4]], [FILE, [5]], [DRIVER, [7]]]],
  rubber_ring: [1, [['stone_knife', [0]], ['rubber_plate', [3]]]],
  bronze_normal_pipe: [1, [['bronze_plate', [0, 1, 2]], [WRENCH, [3]], [HAMMER, [5]]]],
  lv_electric_pump: [1, [['tin_screw', [0]], ['tin_rotor', [1]], ['rubber_ring', [2, 6]], [DRIVER, [3]], ['bronze_normal_pipe', [4]], [WRENCH, [5]], ['lv_electric_motor', [7]], ['tin_cable', [8]]]],
  extractor: [1, [['minecraft:glass', [0, 2]], ['basic_electronic_circuit', [1, 7]], ['lv_electric_piston', [3]], ['lv_machine_hull', [4]], ['lv_electric_pump', [5]], ['tin_cable', [6, 8]]]],
  chemical_reactor: [1, [['minecraft:glass', [0, 2]], ['tin_rotor', [1]], ['tin_cable', [3, 5]], ['lv_electric_motor', [4]], ['basic_electronic_circuit', [6, 8]], ['lv_machine_hull', [7]]]],
  fluid_solidifier: [1, [['lv_electric_pump', [0, 2]], ['minecraft:glass', [1]], ['tin_cable', [3, 5]], ['lv_machine_hull', [4]], ['basic_electronic_circuit', [6, 8]], ['minecraft:chest', [7]]]],
  // A oficina.
  copper_double_wire: [1, [['copper_wire', [0, 1]]]],
  copper_quadruple_wire: [1, [['copper_wire', [0, 1, 3, 4]]]],
  macerator: [1, [['lv_electric_piston', [0]], ['lv_electric_motor', [1]], ['minecraft:diamond', [2]], ['tin_cable', [3, 4, 8]], ['lv_machine_hull', [5]], ['basic_electronic_circuit', [6, 7]]]],
  lathe: [1, [['tin_cable', [0, 2, 7]], ['basic_electronic_circuit', [1, 6]], ['lv_electric_motor', [3]], ['lv_machine_hull', [4]], ['minecraft:diamond', [5]], ['lv_electric_piston', [8]]]],
  compressor: [1, [['basic_electronic_circuit', [1, 7]], ['lv_electric_piston', [3, 5]], ['lv_machine_hull', [4]], ['tin_cable', [6, 8]]]],
  electric_furnace: [1, [['basic_electronic_circuit', [0, 2]], ['copper_double_wire', [1, 3, 5, 7]], ['lv_machine_hull', [4]], ['tin_cable', [6, 8]]]],
  alloy_smelter: [1, [['basic_electronic_circuit', [0, 2]], ['copper_quadruple_wire', [1, 3, 5, 7]], ['lv_machine_hull', [4]], ['tin_cable', [6, 8]]]],
  forge_hammer: [1, [['tin_cable', [0, 2, 6, 8]], ['lv_electric_piston', [1]], ['basic_electronic_circuit', [3, 5]], ['lv_machine_hull', [4]], ['steel_anvil', [7]]]],
  // O alto-forno eletrico.
  mixer: [1, [['minecraft:glass', [0, 2, 3, 5]], ['tin_rotor', [1]], ['lv_electric_motor', [4]], ['basic_electronic_circuit', [6, 8]], ['lv_machine_hull', [7]]]],
  invar_frame: [2, [['invar_rod', [0, 1, 2, 3, 5, 6, 7, 8]], [WRENCH, [4]]]],
  heatproof_machine_casing: [2, [['invar_plate', [0, 2, 3, 5, 6, 8]], [HAMMER, [1]], ['invar_frame', [4]], [WRENCH, [7]]]],
  lv_energy_hatch: [1, [['lv_voltage_coil', [1]], ['tin_cable', [3, 5]], ['lv_machine_hull', [4]]]],
  steel_crate: [1, [['steel_long_rod', [0, 2, 6, 8]], ['steel_plate', [1, 3, 5, 7]], [HAMMER, [4]]]],
  copper_crowbar: [1, [[HAMMER, [0]], ['minecraft:blue_dye', [1, 3, 5, 7]], ['copper_rod', [2, 4, 6]], [FILE, [8]]]],
  maintenance_hatch: [1, [[DRIVER, [0]], [WRENCH, [1]], [CUTTER, [2]], [HAMMER, [3]], ['lv_machine_hull', [4]], ['copper_crowbar', [5]], [FILE, [6]], ['copper_saw', [7]], [MALLET, [8]]]],
  lv_muffler_hatch: [1, [['lv_machine_hull', [0]], ['lv_electric_motor', [1]], ['bronze_normal_pipe', [3]], ['tin_rotor', [4]]]],
  electric_blast_furnace: [1, [['electric_furnace', [0, 1, 2]], ['basic_electronic_circuit', [3, 5, 7]], ['heatproof_machine_casing', [4]], ['tin_cable', [6, 8]]]],
  aluminium_ingot: [1, [['aluminium_nugget', [0, 1, 2, 3, 4, 5, 6, 7, 8]]]],
};

/** O que se faz na mesa de artesao: materiais, ferramentas e o desenho, em que `X` e celula mantida. */
export const CRAFTS = {
  plate_mold: { materials: [['empty_mold', 1]], tools: [HAMMER, MALLET], rows: ['XXXXXX', 'X    X', 'X    X', 'X    X', 'X    X', 'XXXXXX'] },
  ball_mold: { materials: [['empty_mold', 1]], tools: [HAMMER, MALLET], rows: ['XXXXXX', 'XX  XX', 'X    X', 'X    X', 'XX  XX', 'XXXXXX'] },
  block_mold: { materials: [['empty_mold', 1]], tools: [HAMMER, MALLET], rows: Array(6).fill('      ') },
  resin_printed_circuit_board: {
    materials: [['resin_circuit_board', 1], ['copper_wire', 8]], tools: [DRIVER, CUTTER], rows: ['X XXXX', '  XX X', 'X  X X', 'X XX X', ' XXX X', 'XXX  X'],
  },
  phenolic_printed_circuit_board: {
    materials: [['phenolic_circuit_board', 1], ['silver_wire', 8]], tools: [DRIVER, CUTTER], rows: ['X  XX ', ' XXXX ', 'XX X  ', 'XX XXX', 'XX XX ', '  XX  '],
  },
};
// Medidas da tela da mesa, em src/artisan_table.rs.
const TABLE = { screen: [176, 204], grid: [12, 12], cell: 16, result: [141, 84] };
/** Clica em uma celula [coluna, linha] da mesa aberta. */
export const cellAt = (game, cell) => { game.press(TABLE.screen, cell.map((at, axis) => TABLE.grid[axis] + (at + 0.5) * TABLE.cell)); game.wait(2); };
/** Pega o resultado da mesa aberta. */
export const takeAt = (game) => { game.press(TABLE.screen, TABLE.result); game.wait(4); };
/** Tira da grade cheia tudo o que o desenho nao tem, e pega a peca. Com `keep`, deixa-a na mesa. */
export function carve(game, result, { mirror = false, keep = false } = {}) {
  CRAFTS[result].rows.forEach((row, y) => [...row].forEach((cell, x) => { if (cell === ' ') cellAt(game, [mirror ? 5 - x : x, y]); }));
  if (!keep) takeAt(game);
}
