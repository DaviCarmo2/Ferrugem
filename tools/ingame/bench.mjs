// As receitas de bancada da fatia da borracha, de `mods/frg/data/frg/recipe`: resultado, quantos e a
// grade em pares [item, espacos]. Sem espaco de nomes, o item e do mod.
export const full = (name) => (name.includes(':') ? name : `frg:${name}`);
export const [HAMMER, DRIVER, CUTTER, WRENCH, SAW] = ['stone_hammer', 'copper_screwdriver', 'copper_wire_cutter', 'copper_wrench', 'copper_saw'];
export const [FILE, CHISEL, MORTAR, AXE] = ['copper_file', 'copper_chisel', 'bronze_mortar', 'copper_axe'];
export const TOOLS = [HAMMER, DRIVER, CUTTER, WRENCH, SAW, FILE, CHISEL, MORTAR, AXE];
export const RECIPES = {
  [FILE]: [1, [['copper_file_head', [0]], ['steel_rod', [1]]]],
  [CHISEL]: [1, [['copper_chisel_head', [1]], ['minecraft:stick', [4]]]],
  [MORTAR]: [1, [[CHISEL, [0]], ['bronze_ingot', [1]], ['minecraft:granite', [4]]]],
  // Vidro.
  quartz_sand_dust: [1, [['minecraft:sand', [1]], [MORTAR, [4]]]],
  flint_dust: [1, [['minecraft:flint', [1]], [MORTAR, [4]]]],
  tiny_flint_dust: [9, [['flint_dust', [4]]]],
  glass_dust: [1, [['quartz_sand_dust', [0]], ['tiny_flint_dust', [1]]]],
  empty_mold: [1, [[HAMMER, [0]], [FILE, [1]], ['steel_plate', [3, 4, 6, 7]]]],
  ball_mold: [1, [['empty_mold', [4]], [HAMMER, [6]]]],
  plate_mold: [1, [[HAMMER, [1]], ['empty_mold', [4]]]],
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
};
