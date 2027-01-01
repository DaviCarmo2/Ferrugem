// Desenha os icones das pecas de argila e das cabecas de ferramenta a partir dos padroes de
// lascamento, mais os poucos itens sem icone no jogo base, os simbolos dos golpes da bigorna e as
// faces das maquinas e do fio.
// Uso: node tools/make-textures.mjs
// O desenho sai de mods/frg/src/sim/knapping.rs, entao o molde sempre mostra o que se lasca nele.
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { crc32, deflateSync } from 'node:zlib';

const mod = resolve(dirname(fileURLToPath(import.meta.url)), '..', 'mods', 'frg');
const out = join(mod, 'assets', 'frg', 'textures', 'item');
const SIZE = 16;
const SIDE = 5;
const CELL = 3;

// [luz, meio, sombra, fundo do vao]
const RAW = ['c3c9d6', '9fa5b4', '6f7587', '474c5c'];
const FIRED = ['d48f6c', 'b5674a', '85452f', '4c241a'];
const COPPER = ['f5b08e', 'd3754f', '8f4329'];
const BISMUTH_BRONZE = ['dcc795', 'a98f5c', '64512f'];
const WROUGHT_IRON = ['c9cdd2', '8f959c', '555a61'];
const STEEL_METAL = ['b4c4d4', '71808f', '3b4653'];
/** Os metais de ferramenta, do mais fraco ao mais forte. */
const GEARS = {
  copper: COPPER,
  bismuth_bronze: BISMUTH_BRONZE,
  bronze: ['f2bd84', 'c4823f', '79491c'],
  black_bronze: ['9c7590', '6d4c64', '3f2939'],
  wrought_iron: WROUGHT_IRON,
  steel: STEEL_METAL,
  black_steel: ['676b76', '3a3d45', '1a1b1f'],
  red_steel: ['db8178', 'a13b34', '581a19'],
};
/** Os metais que viram chapa, mas nao ferramenta. */
const SHEETS = {
  tin: ['e3ebee', 'b9c6cc', '7b8990'],
  tin_alloy: ['d2dcd6', '9fada6', '62706a'],
  gold: ['fff0a0', 'f0c23c', '9c6a12'],
  red_alloy: ['f07a5a', 'b8351f', '6a1509'],
  cobalt_brass: ['d9efc0', '9dbb7c', '55703f'],
  cupronickel: ['f6d3ae', 'd09a6e', '80502f'],
  invar: ['e2e6d8', 'b9bfb0', '71786a'],
};
/** Os metais que so tem lingote. */
const INGOTS = {
  bismuth: ['b7d4c9', '85a99c', '4d6e66'],
  zinc: ['d6dce3', 'a8b2be', '6c7785'],
  brass: ['ffe487', 'd9b041', '8c691d'],
  unknown_metal: ['85798f', '5e5567', '3a3342'],
  pig_iron: ['a89a95', '6e6462', '403836'],
  high_carbon_steel: ['8b929c', '555b66', '2c3038'],
  nickel: ['f1ecce', 'cfc79a', '8d8560'],
  silver: ['f6f8fb', 'd3d9e3', '96a0b1'],
  weak_steel: ['a8ad95', '787d67', '484c3c'],
  high_carbon_black_steel: ['6d635b', '453d37', '211c19'],
  rose_gold: ['ffd2b8', 'e39a72', '9a5a3c'],
  weak_red_steel: ['bd9186', '8f5f58', '533530'],
  high_carbon_red_steel: ['8a5751', '5c3230', '301716'],
  sterling_silver: ['fdf0ee', 'dcc9c7', '9c8482'],
  weak_blue_steel: ['a2adc4', '6d7a96', '3c455a'],
  high_carbon_blue_steel: ['5a6d8c', '34455f', '182233'],
  blue_steel: ['8db8e8', '4175b0', '1c3a63'],
  cobalt: ['cfe3fa', '7f9fd6', '2f3f86'],
  aluminium_silicate: ['dfe9ff', 'a9b8de', '6c5ca4'],
};
const ORES = {
};
/** Minerios que tambem tem bloco: o pequeno, os brutos e a rocha com graos saem destas cores. */
const VEIN_ORES = {
  native_copper: COPPER,
  bismuthinite: ['c3cad0', '838d96', '4b535b'],
  sphalerite: ['e3bd72', 'aa7932', '63421b'],
  hematite: ['c98a80', '96493f', '5a2621'],
  limonite: ['e8c77a', 'c1903a', '7a561c'],
  magnetite: ['8d939c', '545a64', '2c3037'],
  garnierite: ['a5d692', '5f9a4f', '315828'],
  native_gold: ['ffe98a', 'e6b42f', '916a10'],
  native_silver: ['f3f5f9', 'c2c9d6', '7c8596'],
  cassiterite: ['c79a6e', '7d5434', '432a19'],
  cobaltite: ['6fa8f0', '2b5fb8', '182c5c'],
  mica: ['fbf6df', 'dcc98c', '9a7f3a'],
  fullers_earth: ['f4f0cf', 'cfd09a', '8a9455'],
};
/** Minerios que dao pedra em vez de po. */
const GEM_ORES = { sapphire: ['8f9bff', '3f4fd8', '1c1f73'], realgar: ['ff8a5c', 'd9331f', '7a1210'] };
const MINED = { ...VEIN_ORES, ...GEM_ORES };
for (const [ore, colors] of Object.entries(MINED)) ORES[`small_${ore}`] = colors;
const STONE = ['a9a9a9', '7f7f7f', '565656'];
const KAOLIN = ['f3e7dc', 'd9c3b2', 'a98f7e'];
const GRAPHITE = ['7b7f88', '4a4d55', '25272c'];
const FIRE_CLAY = ['d9ccba', 'b5a592', '7e6f60', '4f463c'];
const CRUCIBLE = ['c9a183', 'a67c60', '6f4f3c'];

function png(pixels, side = SIZE, height = side) {
  const chunk = (type, data) => {
    const body = Buffer.concat([Buffer.from(type, 'latin1'), data]);
    const [size, sum] = [Buffer.alloc(4), Buffer.alloc(4)];
    size.writeUInt32BE(data.length);
    sum.writeUInt32BE(crc32(body));
    return Buffer.concat([size, body, sum]);
  };
  const header = Buffer.alloc(13);
  header.writeUInt32BE(side, 0);
  header.writeUInt32BE(height, 4);
  header.set([8, 6, 0, 0, 0], 8);
  const rows = [];
  for (let y = 0; y < height; y += 1) {
    rows.push(Buffer.from([0]));
    for (let x = 0; x < side; x += 1) {
      const color = pixels(x, y);
      rows.push(color ? Buffer.from(`${color}ff`, 'hex') : Buffer.alloc(4));
    }
  }
  return Buffer.concat([
    Buffer.from('89504e470d0a1a0a', 'hex'), chunk('IHDR', header),
    chunk('IDAT', deflateSync(Buffer.concat(rows))), chunk('IEND', Buffer.alloc(0)),
  ]);
}

/** Pinta as celulas de `solid` com luz em cima e a esquerda e sombra do outro lado. */
function draw(name, solid, [light, base, dark], { rest, left = 0, top = 0 } = {}) {
  const inside = (x, y) => {
    const [column, row] = [Math.floor((x - left) / CELL), Math.floor((y - top) / CELL)];
    return column >= 0 && column < SIDE && row >= 0 && row < SIDE ? solid(column, row) : undefined;
  };
  writeFileSync(join(out, `${name}.png`), png((x, y) => {
    const here = inside(x, y);
    if (here === undefined) return undefined;
    if (!here) return rest;
    if (!inside(x - 1, y) || !inside(x, y - 1)) return light;
    return !inside(x + 1, y) || !inside(x, y + 1) ? dark : base;
  }));
}

/** Deslocamento que poe no meio da imagem as celulas `mark` do desenho. */
function centered(rows, mark) {
  const cells = rows.flatMap((row, y) => [...row].flatMap((cell, x) => (cell === mark ? [[x, y]] : [])));
  const [left, top] = [0, 1].map((axis) => {
    const along = cells.map((cell) => cell[axis]);
    const [first, last] = [Math.min(...along), Math.max(...along)];
    return Math.floor((SIZE - (last - first + 1) * CELL) / 2) - first * CELL;
  });
  return { left, top };
}

const source = readFileSync(join(mod, 'src', 'sim', 'knapping.rs'), 'utf8');
const recipes = [...source.matchAll(/result: "frg:unfired_ceramic_(\w+)",\s*count: \d+,\s*rows: &\[([^\]]+)\]/g)];
if (!recipes.length) throw new Error('nenhum padrao encontrado em knapping.rs');
mkdirSync(out, { recursive: true });

for (const [, piece, text] of recipes) {
  const rows = [...text.matchAll(/"([X ]+)"/g)].map((found) => found[1]);
  // Fora do desenho a argila fica.
  const kept = (column, row) => (rows[row]?.[column] ?? 'X') === 'X';
  const isMold = piece.endsWith('_mold');
  draw(`unfired_ceramic_${piece}`, kept, RAW, { rest: isMold ? RAW[3] : undefined });
  if (isMold || piece === 'pot') draw(`ceramic_${piece}`, kept, FIRED, { rest: isMold ? FIRED[3] : undefined });
  if (!piece.endsWith('_head_mold')) continue;
  // A cabeca de metal tem a forma do vao.
  for (const [metal, colors] of Object.entries(GEARS)) {
    draw(`${metal}_${piece.replace('_mold', '')}`, (column, row) => !kept(column, row), colors, centered(rows, ' '));
  }
}

// Cabecas de pedra: o proprio desenho. A mesma cabeca aparece em mais de um; vale o que faz uma so.
const heads = [...source.matchAll(/result: "frg:(stone_\w+_head)",\s*count: 1,\s*rows: &\[([^\]]+)\]/g)];
if (heads.length !== 5) throw new Error(`esperava 5 cabecas de pedra, achei ${heads.length}`);
for (const [, head, text] of heads) {
  const rows = [...text.matchAll(/"([X ]+)"/g)].map((found) => found[1]);
  draw(head, (column, row) => rows[row]?.[column] === 'X', STONE, centered(rows, 'X'));
}

// `#` e cabo escuro, `+` cabo claro. Em luz, meio e sombra: `a`, `b` e `c` sao pedra, `d`, `e` e
// `f` cobre, `u`, `v` e `w` fundente.
const INK = {
  '#': '49361a', '+': '896727', a: STONE[0], b: STONE[1], c: STONE[2],
  d: COPPER[0], e: COPPER[1], f: COPPER[2], u: 'f4f1e6', v: 'd6d0bd', w: 'a59e89',
};
const SPRITES = {
  loose_rock: [
    '', '', '', '', '', '', '      aaaa', '    aaabbbb', '   aabbbbbbc', '   abbbbbbbcc', '   bbbbbbbccc',
    '    bbbbcccc', '      cccc',
  ],
  stone_hammer: [
    '', '      aaa', '     abbbc', '      bbbbc', '       bbbbc', '       +bbbbc', '      +#cbbbc', '     +#  cbc',
    '    +#    c', '   +#', '  +#', ' +#', ' #',
  ],
  stone_knife: [
    '', '', '', '          aa', '         abb', '        abbc', '       abbc', '      abbc', '      bbc',
    '     +#c', '    +#', '   +#', '   #',
  ],
  copper_double_ingot: [
    '', '', '', '    dddddddddd', '   deeeeeeeeef', '   deeeeeeeeef', '   deeeeeeeeef', '  ddddddddddff',
    ' deeeeeeeeef', ' deeeeeeeeef', ' deeeeeeeeef', ' fffffffffff',
  ],
  copper_plate: [
    '', '', ' dddddddddddddd', ...Array(9).fill(' deeeeeeeeeeeef'), ' ffffffffffffff',
  ],
  copper_rod: [
    '', '', '', '           dd', '          def', '         def', '        def', '       def', '      def', '     def', '    def', '   def',
    '   ff',
  ],
  copper_small_spring: [
    '', '', '', '   dddddddddd', '   e        e', '   ffffffffff', '    dddddddd', '    e      e', '    ffffffff', '   dddddddddd', '   e        e',
    '   ffffffffff',
  ],
  copper_screwdriver_tip: [
    '', '', '', '           dd', '          dee', '         def', '        def', '       def', '      def', '     def', '     f',
  ],
  copper_wire_cutter_head: [
    '', '', '     d    d', '    de    ed', '    dee  eed', '    deeddeef', '     deeeef', '      deef', '      deef', '     de  ef', '    de    ef',
    '    f      f',
  ],
  copper_screwdriver: [
    '', '', '             d', '            de', '           def', '          def', '         def', '        def', '       def', '     +#f', '    ++#', '   ++#',
    '  ++#', '  +#',
  ],
  copper_wire_cutter: [
    '', '     d    d', '    de    ed', '    dee  eed', '    deeddeef', '     deeeef', '      deef', '      deef', '     de  ef', '    de    ef', '    de    ef',
    '   de      ef', '   de      ef', '   ff      ff',
  ],
  flux: [
    '', '', '', '', '', '', '       uu', '      uuvu', '     uuvvvv', '    uuvvuvvw', '   uvvuvvvvvw', '  uvvvvvwvvvww',
    '  vvwvvvvvwwww', '   wwwwwwwww',
  ],
};
const sprite = (name, rows, ink = INK) => writeFileSync(join(out, `${name}.png`), png((x, y) => ink[rows[y]?.[x]]));
for (const [name, rows] of Object.entries(SPRITES)) sprite(name, rows);
// As mesmas letras do cobre, com a cor de outro metal.
const cast = ([d, e, f]) => ({ ...INK, d, e, f });
const HANDLE = ['      +#', '     +#', '    +#', '   +#', '  +#', ' +#', ' #'];
const TOOLS = {
  pickaxe: [
    '', '    dddddd', '   deeeeeee', '    ffffeeee', '         +#eed', '        +# feed', '       +#   fed', '      +#    fed',
    '     +#     fed', '    +#      fed', '   +#        f', ...HANDLE.slice(4),
  ],
  axe: ['', '       dd', '      deeee+#', '     deeeee#', '     deeeeee', '     fee+#ee', '      f+# ff', ...HANDLE],
  shovel: ['', '          dddd', '         deeeef', '         deeeef', '         deeef', '        +#eff', '       +#', ...HANDLE],
  hoe: ['', '       dddd', '      deeeee', '       fffee#', '         +#f', '        +#', '       +#', ...HANDLE],
};
const INGOT = [
  '', '', '', '', '', '    dddddddddd', '   deeeeeeeeef', '   deeeeeeeeef', '   deeeeeeeeef', '   deeeeeeeeef', '   fffffffffff',
];
for (const [metal, colors] of Object.entries({ ...GEARS, ...SHEETS })) {
  if (metal === 'copper') continue;
  const ink = cast(colors);
  // O lingote de ouro e o do jogo base.
  if (metal !== 'gold') sprite(`${metal}_ingot`, INGOT, ink);
  sprite(`${metal}_double_ingot`, SPRITES.copper_double_ingot, ink);
  sprite(`${metal}_plate`, SPRITES.copper_plate, ink);
  if (GEARS[metal]) for (const [tool, rows] of Object.entries(TOOLS)) sprite(`${metal}_${tool}`, rows, ink);
}
sprite('steel_rod', SPRITES.copper_rod, cast(STEEL_METAL));
// Cano curto, com o vao escuro em uma ponta.
sprite('tin_alloy_small_pipe', [
  '', '', '', '         ddd', '        dgggf', '       deggge', '      deeegef', '     deeeeef', '    deeeeef', '   deeeeef', '   eeeeef', '   feeef', '    fff',
], { ...cast(SHEETS.tin_alloy), g: '2c3231' });
const RUBBER = ['4a4744', '312f2d', '1c1b1a'];
sprite('rubber_plate', SPRITES.copper_plate, cast(RUBBER));
const DOUBLE_PLATE = [
  '', '   dddddddddddd', '   deeeeeeeeeef', ' dddddddddddddf', ...Array(8).fill(' deeeeeeeeeeeff'), ' ffffffffffffff',
];
// Ventaneira: um bocal que afunila, visto de lado.
const TUYERE = [
  '', '', '', ' ddd', ' deeddd', ' deeeeeddd', ' deeeeeeeeddd', ' dgeeeeeeeeeed', ' dgeeeeeeeeeef', ' dgeeeeeeeefff', ' deeeeefff', ' deefff', ' fff',
];
for (const [metal, colors] of Object.entries(GEARS)) {
  sprite(`${metal}_double_plate`, DOUBLE_PLATE, cast(colors));
  sprite(`${metal}_tuyere`, TUYERE, { ...cast(colors), g: '26262b' });
}
// Lupas: a crua e um torrao poroso, com brasa nos furos; a refinada, um bloco batido.
const BLOOM_INK = { d: 'a2938a', e: '6f635c', f: '3f3733', g: '241e1b', h: 'd9682b' };
sprite('raw_iron_bloom', [
  '', '', '    dddd', '   deeedddd', '  deegeeeeedd', '  deeeehgeeeef', ' deehgeeeeeeef', ' deeeeeeegeeef', ' deegeeeeehgef', ' feeeehgeeeeef', '  feeeeeeegef',
  '  ffeegeeeeff', '   ffffeeeff', '      ffff',
], BLOOM_INK);
sprite('refined_iron_bloom', [
  '', '', '', '    ddddddd', '   deeeeeeedd', '  deeeeeeeeeef', '  deeeegeeeeef', '  deeeeeeeeeef', '  deeeeeeegeef', '  feeeeeeeeeef', '   feegeeeeef', '   fffffffff',
], { ...BLOOM_INK, d: 'b9b3ae', e: '88817c', f: '4d4743' });
for (const [metal, colors] of Object.entries(INGOTS)) sprite(`${metal}_ingot`, INGOT, cast(colors));
const FIRE_PATTERN = source.match(/result: "frg:unfired_crucible",\s*count: 1,\s*rows: &\[([^\]]+)\]/);
if (!FIRE_PATTERN) throw new Error('nenhum desenho de cadinho em knapping.rs');
const crucible = [...FIRE_PATTERN[1].matchAll(/"([X ]+)"/g)].map((found) => found[1]);
draw('unfired_crucible', (column, row) => crucible[row]?.[column] === 'X', FIRE_CLAY, centered(crucible, 'X'));
const LUMP_LARGE = [
  '', '', '      dddd', '    ddeeeed', '   deeeeeeedd', '  deeeeeeeeeed', '  deeeeeeeeeef', ' deeeeeeeeeeef', ' deeeeeeeeeeef', ' eeeeeeeeeeef',
  '  feeeeeeeeef', '   ffeeeeeff', '     fffff',
];
const LUMP = [
  '', '', '', '', '      ddd', '    ddeeedd', '   deeefeeef', '   deefeeeef', '   feeeeefff', '    ffeeff  dd', '      ff   deef', '           feef',
  '            ff',
];
for (const [ore, colors] of Object.entries(ORES)) sprite(ore, LUMP, cast(colors));
sprite('kaolin_clay', LUMP, cast(KAOLIN));
sprite('raw_graphite', LUMP, cast(GRAPHITE));
sprite('fire_clay', [
  '', '', '', '', '     ddddd', '    deeeeed', '   deeeeeeed', '   deeeeeeeef', '   eeeeeeeeef', '   eeeeeeeeef', '    eeeeeeff', '     ffffff',
], cast(FIRE_CLAY));
sprite('crushed_graphite', [
  '', '', '', '     dd', '    def   dd', '     f   deef', '  dd      ff', ' deef  dd', '  ff  deef  dd', '       ff  deef', '   dd       ff', '  deef  dd', '   ff  deef', '        ff',
], cast(GRAPHITE));
const heap = ([u, v, w]) => ({ u, v, w });
sprite('kaolinite_powder', SPRITES.flux, heap(KAOLIN));
sprite('graphite_dust', SPRITES.flux, heap(['8b8f98', '60636b', '383a40']));
sprite('graphite_powder', SPRITES.flux, heap(GRAPHITE));
sprite('coke', [
  '', '', '', '      dd', '    ddeed  d', '   deefeeddeed', '   eegeeeeeeef', '  deeeefeegeef', '  eefeeeeeeef', '  egeeeegeefff', '   eeeefeeff', '    ffeefff', '      ff',
], { d: '9a9ca1', e: '5f6166', f: '34353a', g: '1d1e21' });
sprite('furnace_insulation', [
  '', '', '', '  dddddddddddd', '  deeeeeeeeeef', '  uvuvuvuvuvuv', '  vuvuvuvuvuvu', '  dddddddddddd', '  deeeeeeeeeef', '  uvuvuvuvuvuv', '  vuvuvuvuvuvu', '  ffffffffffff',
], cast(WROUGHT_IRON));
sprite('handstone', [
  '', '', '    +#', '    +#', '    +#', '  aa+#aaaa', ' abb##bbbba', ' abbbbbbbbbc', ' abbbbbbbbbc', ' bbbbbbbbbbc', '  cccccccccc',
]);
// Simbolos da tela da bigorna, em 10 x 10. `#` e o traco e `+` a peca.
const STEPS = {
  hit: ['  ####', ' ######', '  ####', '    ##', '     ##', '      ##', '       ##', '', '++++++++++'],
  draw: ['', '', '  #    #', ' #      #', '##########', ' #      #', '  #    #', '', '++++++++++'],
  punch: ['    ##', '    ##', '    ##', '  ######', '   ####', '    ##', '', '++++  ++++', '++++  ++++'],
  bend: ['', '++++++', '+++++++', '     ++++', '      +++', '    # +++', '   ## +++', ' #####+++', '   ##', '    #'],
  upset: ['    ##', '  ######', '   ####', '    ##', '++++++++++', '++++++++++', '    ##', '   ####', '  ######', '    ##'],
  shrink: ['', '', '  #    #', '   #  #', '#### ####', '   #  #', '  #    #', '', ' ++++++++', ' ++++++++'],
  weld: ['', '    ##', '  #    #', '    ##', '', '++++++++++', '+++++ ++++', '++++ +++++', '++++++++++'],
};
const symbols = join(mod, 'assets', 'frg', 'textures', 'gui', 'sprites', 'anvil');
mkdirSync(symbols, { recursive: true });
for (const [name, rows] of Object.entries(STEPS)) {
  const ink = { '#': '26262b', '+': COPPER[1] };
  writeFileSync(join(symbols, `${name}.png`), png((x, y) => ink[rows[y]?.[x]], 10));
}
// Faces dos blocos. O casco e uma chapa com borda e rebites; a frente de cada maquina vai por cima,
// em 10 x 10, a partir do ponto (3, 3).
const STEEL = { light: '9aa3ab', base: '7d868e', dark: '5b636a', rivet: '4a5157' };
const ALUMINIUM_CASING = { light: 'dbe8f0', base: 'b9ccd8', dark: '82979f', rivet: '5f7480' };
const FIREBRICK = { light: '9a5a45', base: '84473a', dark: '6b382e', rivet: '55606a' };

function casing(x, y, { light, base, dark, rivet }) {
  if (x === 0 || y === 0) return light;
  if (x === 15 || y === 15) return dark;
  const corner = (at) => at === 2 || at === 13;
  if (corner(x) && corner(y)) return rivet;
  return base;
}

/** Tijolos na metade de baixo, chapa em cima. */
function boilerSide(x, y, metal = STEEL) {
  if (y < 8) return casing(x, y, metal);
  const row = Math.floor((y - 8) / 4);
  if (y % 4 === 3 || (x + row * 4) % 8 === 7) return FIREBRICK.dark;
  return y % 4 === 0 ? FIREBRICK.light : FIREBRICK.base;
}

/** O casco da caldeira, de ferro forjado. */
const IRON = { light: WROUGHT_IRON[0], base: WROUGHT_IRON[1], dark: WROUGHT_IRON[2], rivet: '3f4348' };
const boilerIron = (x, y) => boilerSide(x, y, IRON);

// `#` vao, `+` peca clara, `-` peca escura, `o` brilho quando ligada, `e` cobre.
const FACES = {
  steam_boiler: {
    off: '2a2320', on: 'ff9a2e', behind: boilerSide,
    rows: ['', '', '', '', '++++++++++', '+########+', '+#o#oo#o#+', '+#oooooo#+', '+-+-+-+-++', '++++++++++'],
  },
  steam_turbine: {
    off: '3a4046', on: 'e3b72b', behind: (x, y) => casing(x, y, STEEL),
    rows: ['  ######', ' ##+##-##', '##-+##--##', '#+-+#--+-#', '####oo####', '####oo####', '#-+--#+-+#', '##--##+-##',
      ' ##-##+##', '  ######'],
  },
  steam_alloy_smelter: {
    off: '2a2320', on: 'ff9a2e', behind: boilerIron,
    rows: ['++++  ++++', '+##+  +##+', '+##+  +##+', '++++  ++++', '', '++++++++++', '+#oo##oo#+', '+oooooooo+', '++++++++++', ''],
  },
  steam_compressor: {
    off: '3a4046', on: 'ff9a2e', behind: boilerIron,
    rows: ['----------', '-++++++++-', '-+######+-', '-++####++-', '  ++++++', '', '  ++++++', '-++####++-', '-+#oooo#+-', '----------'],
  },
  wiremill: {
    off: '3a4046', on: '6fd06f', behind: (x, y) => casing(x, y, STEEL),
    rows: ['oo      oo', '', '##########', '##-++++-##', '##-----###', 'eeeeeeeeee', '##-++++-##', '##-----###', '##########', ''],
  },
  // Dois cilindros e a chapa que se curva entre eles.
  bender: {
    off: '3a4046', on: '6fd06f', behind: (x, y) => casing(x, y, STEEL),
    rows: ['oo      oo', '', '##########', '###-++-###', '###-++-###', '+++----###', '##+++#####', '###-+++###', '###-++-+++', '##########'],
  },
  // A prensa desce sobre a peca, e o liquido escorre por baixo.
  extractor: {
    off: '3a4046', on: '6fd06f', behind: (x, y) => casing(x, y, STEEL),
    rows: ['oo      oo', '', '##++++++##', '###++++###', '####++####', '##------##', '####ee####', '###eeee###', '###eeee###', '----------'],
  },
  // Dois baloes ligados por um tubo.
  chemical_reactor: {
    off: '3a4046', on: '6fd06f', behind: (x, y) => casing(x, y, STEEL),
    rows: ['oo      oo', '', '##+####+##', '##++++++##', '##+####+##', '#+-+##+-+#', '+eee++eee+', '+eee++eee+', '#+++##+++#', '----------'],
  },
  // O bico em cima da forma.
  fluid_solidifier: {
    off: '3a4046', on: '6fd06f', behind: (x, y) => casing(x, y, STEEL),
    rows: ['oo      oo', '', '###++++###', '####++####', '####ee####', '####ee####', '#+##ee##+#', '#+eeeeee+#', '#++++++++#', '----------'],
  },
  // A garra sobre a bancada.
  assembler: {
    off: '3a4046', on: '6fd06f', behind: (x, y) => casing(x, y, STEEL),
    rows: ['oo      oo', '', '####++####', '####--####', '##++++++##', '##+####+##', '##-####-##', '####ee####', '###eeee###', '----------'],
  },
  // Dois rolos de dentes, e o po que cai entre eles.
  macerator: {
    off: '3a4046', on: '6fd06f', behind: (x, y) => casing(x, y, STEEL),
    rows: ['oo      oo', '', '##########', '#-++##++-#', '#+--++--+#', '#+--++--+#', '#-++##++-#', '####ee####', '##e#e##e##', '----------'],
  },
  // A barra presa nas duas pontas, e a ferramenta embaixo.
  lathe: {
    off: '3a4046', on: '6fd06f', behind: (x, y) => casing(x, y, STEEL),
    rows: ['oo      oo', '', '##########', '+-######-+', '+-++++++-+', '+-eeeeee-+', '+-######-+', '#####+####', '####+++###', '----------'],
  },
  // Duas chapas que se fecham sobre a peca.
  compressor: {
    off: '3a4046', on: '6fd06f', behind: (x, y) => casing(x, y, STEEL),
    rows: ['oo      oo', '', '+--++++--+', '##--++--##', '####++####', '##++++++##', '##########', '##eeeeee##', '##++++++##', '----------'],
  },
  // Duas resistencias atras do vidro.
  electric_furnace: {
    off: '2a2320', on: 'ff9a2e', behind: (x, y) => casing(x, y, STEEL),
    rows: ['ee      ee', '', '++++++++++', '+########+', '+#oooooo#+', '+########+', '+#oooooo#+', '+########+', '++++++++++', '----------'],
  },
  // Um cadinho cheio, que escorre no molde.
  alloy_smelter: {
    off: '2a2320', on: 'ff9a2e', behind: (x, y) => casing(x, y, STEEL),
    rows: ['ee      ee', '', '##########', '#+oooooo+#', '#+oooooo+#', '#-+oooo+-#', '##-++++-##', '####oo####', '##++oo++##', '----------'],
  },
  // A pa na haste, dentro da cuba.
  mixer: {
    off: '3a4046', on: '6fd06f', behind: (x, y) => casing(x, y, STEEL),
    rows: ['oo      oo', '', '####--####', '####--####', '+###--###+', '+###--###+', '+#eeeeee#+', '+#e#ee#e#+', '++++++++++', '----------'],
  },
  // A cuba com agua, e o minerio em cima da peneira.
  ore_washer: {
    off: '3a4046', on: '6fd06f', behind: (x, y) => casing(x, y, STEEL),
    rows: ['oo      oo', '', '##########', '+##e##e##+', '+#e#ee#e#+', '+--------+', '+#aa##aa#+', '+aaaaaaaa+', '++++++++++', '----------'],
  },
  // O tambor visto de cima, com quatro tubos.
  centrifuge: {
    off: '3a4046', on: '6fd06f', behind: (x, y) => casing(x, y, STEEL),
    rows: ['oo      oo', '', '###++++###', '##+#ee#+##', '#+##--##+#', '#+e-++-e+#', '#+e-++-e+#', '#+##--##+#', '##+#ee#+##', '###++++###'],
  },
  // O mesmo tambor, com a resistencia em volta.
  thermal_centrifuge: {
    off: '2a2320', on: 'ff9a2e', behind: (x, y) => casing(x, y, STEEL),
    rows: ['ee      ee', '', '#oooooooo#', 'o##++++##o', 'o#+#--#+#o', 'o#+-ee-+#o', 'o#+-ee-+#o', 'o#+#--#+#o', 'o##++++##o', '#oooooooo#'],
  },
  // O balao, o tubo de cobre e o copo que recebe.
  distillery: {
    off: '3a4046', on: '6fd06f', behind: (x, y) => casing(x, y, STEEL),
    rows: ['oo      oo', '', '##eeeeee##', '#e######e#', '#e#####ee#', '+++####ee#', '+a+#####e#', '+aa+##+a+#', '++++##+++#', '----------'],
  },
  // Dois eletrodos em uma cuba com agua.
  electrolyzer: {
    off: '3a4046', on: '6fd06f', behind: (x, y) => casing(x, y, STEEL),
    rows: ['oo      oo', '', '#++####++#', '##e####e##', '+#e####e#+', '+ae-aa-ea+', '+ae-aa-ea+', '+aaaaaaaa+', '++++++++++', '----------'],
  },
  // Um ima em ferradura, com um polo de cada cor, e a haste embaixo.
  polarizer: {
    off: '3a4046', on: '6fd06f', behind: (x, y) => casing(x, y, STEEL),
    rows: ['oo      oo', '', '##++++++##', '#++----++#', '#+-####-+#', '#rr####bb#', '#rr####bb#', '##########', '#eeeeeeee#', '----------'],
  },
  // O pistao sobre a forma.
  forming_press: {
    off: '3a4046', on: '6fd06f', behind: (x, y) => casing(x, y, STEEL),
    rows: ['oo      oo', '', '####++####', '####++####', '##++++++##', '##------##', '###eeee###', '#+eeeeee+#', '#++++++++#', '----------'],
  },
  // O martelo, a peca e a bigorna.
  forge_hammer: {
    off: '3a4046', on: '6fd06f', behind: (x, y) => casing(x, y, STEEL),
    rows: ['oo      oo', '', '###----###', '###-++-###', '###-++-###', '###----###', '####ee####', '#++++++++#', '###----###', '##------##'],
  },
};
// As de media tensao tem a mesma frente, em uma caixa de aluminio.
for (const name of ['electrolyzer', 'steam_turbine']) {
  FACES[`mv_${name}`] = { ...FACES[name], behind: (x, y) => casing(x, y, ALUMINIUM_CASING) };
}
const blocks = join(mod, 'assets', 'frg', 'textures', 'block');
mkdirSync(blocks, { recursive: true });
const paint = (name, pixels) => writeFileSync(join(blocks, `${name}.png`), png(pixels));
for (const [tier, metal] of [['', STEEL], ['mv_', ALUMINIUM_CASING]]) {
  paint(`${tier}machine_side`, (x, y) => casing(x, y, metal));
  paint(`${tier}machine_top`, (x, y) => {
    const grate = x > 3 && x < 12 && y > 3 && y < 12;
    return grate ? (y % 2 ? metal.rivet : metal.light) : casing(x, y, metal);
  });
}
paint('boiler_side', boilerSide);
// O bocal por onde o item pronto sai: um aro de cobre em volta do vao.
paint('machine_exit', (x, y) => {
  const edge = Math.min(x - 4, y - 4, 11 - x, 11 - y);
  if (edge < 0) return STEEL.base;
  if (edge === 0) return x + y < 15 ? COPPER[0] : COPPER[2];
  if (edge === 1) return COPPER[1];
  return '1c2024';
});
for (const [name, { rows, off, on, behind }] of Object.entries(FACES)) {
  for (const [suffix, glow] of [['', off], ['_on', on]]) {
    const ink = { '#': '24282c', '+': 'b9c0c6', '-': '6a727a', o: glow, e: COPPER[1], a: '3f76c4', r: 'b03426', b: '4a69b8' };
    paint(`${name}_front${suffix}`, (x, y) => ink[rows[y - 3]?.[x - 3]] ?? behind(x, y));
  }
}
// O casco de ferro forjado; a caixa de aco, com uma moldura dentro; e a carcaca, que e
// a caixa com cantoneiras de aco vermelho e uma tomada no meio.
paint('steel_brick_casing', boilerIron);
paint('steel_brick_casing_top', (x, y) => casing(x, y, IRON));
const machineCasing = (x, y, metal = STEEL) => {
  const edge = Math.min(x, y, 15 - x, 15 - y);
  return edge === 4 ? (x === 4 || y === 4 ? metal.dark : metal.light) : casing(x, y, metal);
};
const hull = (metal, corners, wire) => (x, y) => {
  const [across, down] = [Math.min(x, 15 - x), Math.min(y, 15 - y)];
  if (across + down < 4) return corners[across + down === 3 ? 2 : x + y < 15 ? 0 : 1];
  const socket = Math.max(Math.abs(x - 7.5), Math.abs(y - 7.5));
  if (socket < 1) return wire;
  if (socket < 2) return RUBBER[1];
  if (socket < 3) return metal.rivet;
  return machineCasing(x, y, metal);
};
paint('lv_machine_casing', (x, y) => machineCasing(x, y));
paint('lv_machine_hull', hull(STEEL, GEARS.red_steel, SHEETS.tin[1]));
// A de media: caixa de aluminio, cantos de baquelite e um cabo de cobre na tomada.
const BAKELITE = ['f0a13c', 'c9780f', '7a4306'];
paint('mv_machine_casing', (x, y) => machineCasing(x, y, ALUMINIUM_CASING));
paint('mv_machine_hull', hull(ALUMINIUM_CASING, BAKELITE, COPPER[1]));
// A frente do transformador: uma seta da tomada de cobre para a de estanho, ou ao contrario.
const ARROW = ['    ##', '    ##', '    ##', '    ##', '  ######', '   ####', '    ##'];
for (const [suffix, rows] of [['', ARROW], ['_up', [...ARROW].reverse()]]) {
  paint(`lv_transformer_front${suffix}`, (x, y) => {
    const socket = (middle, metal) => {
      const far = Math.max(Math.abs(x - 7.5), Math.abs(y - middle));
      return far < 1 ? metal : far < 2 ? RUBBER[1] : undefined;
    };
    const arrow = rows[y - 5]?.[x - 3] === '#' ? 'e3b72b' : undefined;
    return socket(2.5, COPPER[1]) ?? socket(13.5, SHEETS.tin[1]) ?? arrow ?? machineCasing(x, y);
  });
}
// O alto-forno eletrico. A carcaca e de placas de invar rebitadas, e a serpentina da voltas em um
// miolo de tijolo claro.
const INVAR = { light: SHEETS.invar[0], base: SHEETS.invar[1], dark: SHEETS.invar[2], rivet: '565c50' };
const heatproof = (x, y) => (x === 8 || y === 8 ? INVAR.dark : casing(x % 8 === 0 ? 0 : x, y % 8 === 0 ? 0 : y, INVAR));
paint('heatproof_machine_casing', heatproof);
paint('invar_frame', (x, y) => {
  const edge = Math.min(x, y, 15 - x, 15 - y);
  const beam = edge < 2 || Math.abs(x - y) < 2 || Math.abs(x + y - 15) < 2;
  if (!beam) return undefined;
  return edge === 0 || x === y ? INVAR.light : edge === 1 ? INVAR.base : INVAR.dark;
});
paint('cupronickel_coil', (x, y) => {
  const turn = y % 4;
  if (x === 0 || x === 15) return '4a4038';
  return turn === 3 ? '3a312b' : SHEETS.cupronickel[(turn + (x % 5 === 0 ? 1 : 0)) % 3];
});
const FURNACE_FACE = [
  '+--------+', '-########-', '-#oo##oo#-', '-#oooooo#-', '-#o#oo#o#-', '-########-', '-#eeeeee#-', '-#e####e#-', '-#eeeeee#-', '+--------+',
];
for (const [suffix, glow] of [['', '2a2320'], ['_on', 'ff9a2e']]) {
  const ink = { '#': '24282c', '+': INVAR.light, '-': INVAR.dark, o: glow, e: SHEETS.cupronickel[1] };
  paint(`electric_blast_furnace_front${suffix}`, (x, y) => ink[FURNACE_FACE[y - 3]?.[x - 3]] ?? heatproof(x, y));
}
// As portas: a tomada, a seta que entra, a que sai, a chave e o abafador.
const HATCHES = {
  lv_energy_hatch: ['', '   ++++', '  +RRRR+', ' +RRttRR+', ' +RttttR+', ' +RttttR+', ' +RRttRR+', '  +RRRR+', '   ++++'],
  lv_input_bus: ['++++++++++', '+####g###+', '+####g###+', '+##g#g#g#+', '+###ggg##+', '+####g###+', '+#cccccc#+', '+#c####c#+', '+#cccccc#+', '++++++++++'],
  lv_output_bus: ['++++++++++', '+####h###+', '+###hhh##+', '+##h#h#h#+', '+####h###+', '+####h###+', '+#cccccc#+', '+#c####c#+', '+#cccccc#+', '++++++++++'],
  maintenance_hatch: ['oooooooooo', 'o###++##+o', 'o##++##++o', 'o##++++++o', 'o##+++++#o', 'o#+++####o', 'o+++#####o', 'o++######o', 'o########o', 'oooooooooo'],
};
const HATCH_INK = {
  '#': '24282c', '+': 'b9c0c6', R: RUBBER[1], t: SHEETS.tin[0], g: '6fd06f', h: 'ff9a2e', c: 'a9784a', o: 'e0a020',
};
for (const [name, rows] of Object.entries(HATCHES)) {
  paint(`${name}_front`, (x, y) => HATCH_INK[rows[y - 3]?.[x - 3]] ?? machineCasing(x, y));
}
paint('maintenance_hatch_front_on', (x, y) => {
  const letter = HATCHES.maintenance_hatch[y - 3]?.[x - 3];
  return letter === 'o' ? '4aa84a' : HATCH_INK[letter] ?? machineCasing(x, y);
});
paint('lv_muffler_hatch_top', (x, y) => {
  const far = Math.max(Math.abs(x - 7.5), Math.abs(y - 7.5));
  if (far > 6) return machineCasing(x, y);
  return far > 5 ? STEEL.dark : (x + y) % 4 < 2 ? '17191b' : '3a4046';
});
// O caixote: chapas de aco entre varas, com uma tranca.
paint('steel_crate', (x, y) => {
  const edge = Math.min(x, y, 15 - x, 15 - y);
  if (edge < 2) return x + y < 15 ? STEEL_METAL[0] : STEEL_METAL[2];
  if (Math.abs(x - 7.5) < 2 && Math.abs(y - 7.5) < 2) return Math.abs(x - 7.5) < 1 ? '24282c' : 'd8b04a';
  return y % 4 === 1 ? STEEL_METAL[2] : STEEL_METAL[1];
});
// Fios torcidos, na diagonal. O cabo e borracha lisa, com um friso; a ponta mostra o estanho.
const twist = (colors) => (x, y) => colors[[0, 1, 1, 2][(x + y) % 4]];
paint('copper_wire', twist(COPPER));
paint('tin_wire', twist(SHEETS.tin));
paint('cupronickel_wire', twist(SHEETS.cupronickel));
// A borracha do cabo de cobre e mais escura, para nao trocar um pelo outro.
const COPPER_COAT = ['5d4438', '463229', '2c1e18'];
for (const [name, coat, metal] of [['tin', RUBBER, SHEETS.tin], ['copper', COPPER_COAT, COPPER]]) {
  paint(`${name}_cable`, (x, y) => (x === 6 || y === 6 ? coat[0] : x === 9 || y === 9 ? coat[2] : coat[1]));
  paint(`${name}_cable_end`, (x, y) => {
    const inside = x >= 7 && x <= 8 && y >= 7 && y <= 8;
    return inside ? metal[x + y === 14 ? 0 : 1] : coat[2];
  });
}

// Blocos de metal e de minerio pequeno.
const plated = ([light, base, dark]) => (x, y) => {
  if (x === 0 || y === 0) return light;
  if (x === 15 || y === 15) return dark;
  return (x + 3 * y) % 11 === 0 ? light : base;
};
for (const [metal, colors] of Object.entries(GEARS)) if (metal !== 'copper') paint(metal, plated(colors));
// Portao da forja de lupas: duas folhas de bronze com rebites e um respiro, que mostra o fogo.
for (const [suffix, glow] of [['', '2b2118'], ['_lit', 'ff8a24']]) {
  paint(`bloomery_gate${suffix}`, (x, y) => {
    const [light, base, dark] = BISMUTH_BRONZE;
    if (x === 0 || y === 0) return light;
    if (x === 15 || y === 15 || x === 7) return dark;
    if (x === 8) return light;
    const fold = Math.min(x, 15 - x);
    if (y >= 10 && y <= 12 && fold >= 2 && fold <= 5) return y === 11 || fold % 2 ? glow : dark;
    if ((y === 2 || y === 7 || y === 14) && (fold === 2 || fold === 5)) return dark;
    return y === 8 ? light : base;
  });
}
/** Um numero fixo por ponto, sem sorteio. */
const grain = (x, y) => ((x * 73 + y * 151 + x * y * 37) % 97) / 97;
// Tijolo refratario claro; o isolado leva cantoneiras de ferro forjado.
const FIRE_BRICK = { light: 'e6d3b4', base: 'd1b993', dark: 'a98d68', mortar: '8d7a62' };
const fireBricks = (x, y) => {
  const row = Math.floor(y / 4);
  const along = (x + (row % 2) * 4) % 8;
  if (y % 4 === 3 || along === 7) return FIRE_BRICK.mortar;
  if (y % 4 === 0 || along === 0) return FIRE_BRICK.light;
  return grain(x, y) > 0.8 ? FIRE_BRICK.dark : FIRE_BRICK.base;
};
paint('fire_bricks', fireBricks);
paint('insulated_fire_bricks', (x, y) => {
  const [light, base, dark] = WROUGHT_IRON;
  const edge = Math.min(x, y, 15 - x, 15 - y);
  if (edge === 0) return x === 15 || y === 15 ? dark : light;
  if (edge === 1) return (x + y) % 4 === 0 ? dark : base;
  return fireBricks(x, y);
});
// Alto-forno: chapas de ferro forjado com uma boca em cada lado, que mostra o fogo.
for (const [suffix, glow] of [['', ['2b2118', '1f1813']], ['_lit', ['ffb347', 'e8641b']]]) {
  paint(`blast_furnace_side${suffix}`, (x, y) => {
    const [light, base, dark] = WROUGHT_IRON;
    if (x === 0 || y === 0) return light;
    if (x === 15 || y === 15) return dark;
    const inside = x >= 4 && x <= 11 && y >= 6 && y <= 12;
    if (inside) return x === 4 || x === 11 || y === 6 || y === 12 ? dark : glow[(x + y) % 2];
    if ((x === 2 || x === 13) && (y === 2 || y === 13)) return dark;
    return y === 4 ? light : base;
  });
}
paint('blast_furnace_top', (x, y) => {
  const [light, base, dark] = WROUGHT_IRON;
  const edge = Math.min(x, y, 15 - x, 15 - y);
  if (edge === 0) return light;
  if (edge < 4) return (x + 3 * y) % 11 === 0 ? light : base;
  return edge === 4 ? dark : '1f1813';
});
paint('molten', (x, y) => ['1f1c1b', '2f2a28', '463a35', '6b4a3f'][Math.floor(grain(x, y) * 4)]);
paint('molten_lit', (x, y) => ['8a2a0c', 'd9520f', 'ff8a1f', 'ffd257'][Math.floor(grain(x, y) * 4)]);
paint('bloom', (x, y) => ['3f3733', '6f635c', '6f635c', 'a2938a', 'b0522a'][Math.floor(grain(x, y) * 5)]);
// Caulim: a mesma argila em tres cores.
for (const [name, [light, base, dark]] of Object.entries({
  red: ['b8685a', 'a05245', '87423a'], pink: ['e3b5a6', 'd3a092', 'be897c'], white: ['f4ebe2', 'e6d9cd', 'd3c3b4'],
})) paint(`${name}_kaolin_clay`, (x, y) => [dark, base, base, base, light][Math.floor(grain(x, y) * 5)]);
// Grafite em veios de lado a lado, sobre pedra escura.
paint('graphite_ore', (x, y) => {
  const vein = (x + 2 * y + Math.floor(grain(x, y) * 3)) % 11;
  if (vein < 2 && grain(y, x) > 0.25) return GRAPHITE[vein === 0 ? 0 : 2];
  return ['4c4c52', '5a5a60', '5a5a60', '66666c'][Math.floor(grain(x, y) * 4)];
});
// Minerio na rocha, em graos. O bruto e um pedaco dela, com mais graos quanto mais rico.
const speck = (x, y) => grain(Math.floor(x / 2) + 3, Math.floor(y / 2) + 5);
const oreStone = (x, y) => ['747474', '7f7f7f', '7f7f7f', '8a8a8a'][Math.floor(grain(x, y) * 4)];
for (const [ore, colors] of Object.entries(MINED)) {
  paint(`${ore}_ore`, (x, y) => (speck(x, y) > 0.68 ? colors[(x + y * 2) % 3] : oreStone(x, y)));
  for (const [grade, kept] of [['poor', 0.75], ['normal', 0.5], ['rich', 0.2]]) {
    const at = (x, y) => LUMP_LARGE[y]?.[x];
    writeFileSync(join(out, `${grade}_${ore}.png`), png((x, y) => {
      const letter = at(x, y);
      if (!letter || letter === ' ') return undefined;
      return cast(grain(x + 1, y + 2) > kept ? colors : STONE)[letter];
    }));
  }
}
paint('blood_lily', (x, y) => ({ r: 'c22a2a', d: '7d1417', y: 'f0c243', g: '3f7a34', h: '2c5a26' })[[
  '', '', '   rr    rr', '   rdr  rdr', '    rdrrdr', '  rrrryyrrrr', '  rddryyrddr', '   rr rr rr', '      rr', '      gh', '   gg gh', '    gggh  gg', '     ggh gg',
  '      ghgg', '      ggh', '      gh',
][y]?.[x]]);
// Mo: a base e pedra lavrada com um friso, e a pedra de cima tem raias.
paint('quern_side', (x, y) => {
  if (y === 6 || y === 15) return STONE[2];
  if (y === 7) return STONE[0];
  return ['8b8b8b', '7f7f7f', '7f7f7f', '747474'][Math.floor(grain(x, y) * 4)];
});
paint('handstone', (x, y) => ((x + y) % 5 === 0 ? STONE[2] : ['a0a0a0', '949494', '8a8a8a'][Math.floor(grain(x, y) * 3)]));
paint('crucible', (x, y) => {
  const [light, base, dark] = CRUCIBLE;
  if (y === 0) return light;
  if (y === 15) return dark;
  return [dark, base, base, base, light][Math.floor(grain(x, y) * 5)];
});
for (const [ore, colors] of Object.entries(ORES)) {
  // Graos em posicao fixa, sem sorteio: o desenho sai igual toda vez.
  paint(ore, (x, y) => colors[[1, 0, 1, 2, 1, 1, 2, 0, 1][(x * 5 + y * 7 + ((x * y) % 3)) % 9]]);
}

// Serra, chave de boca e parafuso de cobre.
sprite('copper_saw_blade', [
  '', '', '', '          dd', '         deef', '        deeef', '       deeef', '      deeef', '     deeef', '    deeef', '   deeef', '   feef', '   f f',
]);
sprite('copper_saw', [
  '', '           dd', '          deef', '         deeef', '        deeef', '       deeef', '      deeef', '     deeef', '    deeef', '   +#ef', '  ++#f', ' ++#', ' +#',
]);
sprite('copper_wrench_head', [
  '', '', '        d  d', '       de  ed', '       de  ef', '       deeeef', '        deeff', '       deef', '      def', '     def', '     ff',
]);
sprite('copper_wrench', [
  '', '         d  d', '        de  ed', '        de  ef', '        deeeef', '         deeff', '        deef', '       def', '      def', '     def', '    def', '   def', '   deef', '    fff',
]);
sprite('copper_bolt', ['', '', '', '', '', '        ddd', '       deeef', '       deeef', '      deeff', '     defff', '    def', '    ff']);
// Madeira: ripa e formas.
const WOOD = { w: 'c49a63', m: '9f7743', n: '6e4f2a', o: '4b3519' };
const LUMBER = [
  '', '', '', '            ww', '          wwmmn', '        wwmmmn', '      wwmmmn', '    wwmmmn', '  wwmmmn', ' wmmmn', ' nmn', '  n',
];
sprite('lumber', LUMBER, WOOD);
const frame = (hole) => ['', ' wwwwwwwwwwwww', ' wmmmmmmmmmmmn', ...Array.from({ length: 9 }, (_, row) => ` wm${hole(row)}mmn`.padEnd(14)), ' wmmmmmmmmmmmn', ' nnnnnnnnnnnnn'];
sprite('empty_wooden_form', frame(() => 'mmmmmmmmm'), WOOD);
sprite('brick_wooden_form', frame((row) => (row >= 2 && row <= 6 ? 'ooooooooo' : 'mmmmmmmmm')), WOOD);
// Tijolos: o cru, mais claro e sem brilho, e o queimado.
const BRICK = ['', '', '', '', '', '  dddddddddd', ' deeeeeeeeeef', ' deeeeeeeeeef', ' deeeeeeeeeef', ' deeeeeeeeeef', ' ffffffffffff'];
const COKE_BRICK = ['8e6f5c', '6d5143', '4a362d'];
sprite('unfired_fire_brick', BRICK, cast(FIRE_CLAY));
sprite('unfired_brick', BRICK, cast(RAW));
sprite('fire_brick', BRICK, cast([FIRE_BRICK.light, FIRE_BRICK.base, FIRE_BRICK.dark]));
sprite('compressed_coke_clay', BRICK, cast(['c2b08f', 'a59272', '7f6f56']));
sprite('coke_oven_brick', BRICK, cast(COKE_BRICK));
sprite('mortar', SPRITES.flux, heap(['d9d6cc', 'bfbbae', '96928a']));
// Seivas: o latex, o latex com enxofre e a resina de conifera, mais o que sai delas.
const SAPS = { latex: ['fbf8ef', 'ddd6c2'], vulcanized_latex: ['e0d2a6', 'b3a274'], conifer_pitch: ['e0a848', '9a671c'] };
sprite('sulfur_powder', SPRITES.flux, heap(['fbf28a', 'e0ce3a', 'a08c1a']));
sprite('wood_ash', SPRITES.flux, heap(['dedad2', 'b3aea4', '7f7a71']));
sprite('charcoal_powder', SPRITES.flux, heap(['5a5550', '38342f', '1d1a17']));
sprite('conifer_rosin', [
  '', '', '', '', '      dddd', '    ddeeeedd', '   deedeeeeef', '   deeeeeeeef', '  deeeeeedeeff', '  eeeeeeeeeeff', '   feeeeeeff', '    ffffff',
], cast(['f3c565', 'd08a24', '7f4b0e']));
sprite('tree_tap', [
  '', '', '', '   ddddd', '     e', '     e', ' ddddddddddd', ' deeeeeeeeeef', ' ffeeefffffff', '   deef', '   deef', '   deef', '   ffff',
]);
paint('tree_tap', plated(COPPER));
paint('ceramic_pot', (x, y) => [FIRED[2], FIRED[1], FIRED[1], FIRED[1], FIRED[0]][Math.floor(grain(x, y) * 5)]);
paint('sulfur', (x, y) => ['a08c1a', 'e0ce3a', 'e0ce3a', 'efe05c', 'fbf28a'][Math.floor(grain(x, y) * 5)]);
// Baldes: o do jogo base nao pode ser copiado, entao o nosso e desenhado aqui.
const PAIL = [
  '', '', '    pppppppp', '   pllllllllp', '   plLLLLLLlp', '   pqllllllqp', '   pqqqqqqqqp', '    pqqqqqqp', '    pqqqqqqp', '    pqqqqqqp', '     pqqqqp', '     pqqqqp', '      pppp',
];
for (const [fluid, [light, base]] of Object.entries({ limewater: ['dfe8dd', 'b9c7b8'], creosote: ['7d5a2a', '4a2f0f'], lye: ['dfe8d6', 'b7c4ac'], glue: ['f6ecc6', 'd9c78e'], tin_alloy: ['c4ceca', 'a5b0ae'], rubber: ['4a4a3c', '2b2b22'], molten_glass: ['ffd6a3', 'e8a062'], phenol: ['a9683c', '8a4f2b'], methane: ['f2a0bd', 'e8739b'], oxygen: ['a8dcf7', '7cc8f0'], hydrogen: ['7a83e0', '4a55c8'], formaldehyde: ['eef6f7', 'd9e6e8'], phenolic_resin: ['f7dcb0', 'ebc389'], bakelite: ['f0a13c', 'd9820f'], steam: ['e4eaee', 'c9d3db'], ...SAPS })) {
  sprite(`${fluid}_bucket`, PAIL, { p: '55575c', q: 'a5a8ae', l: light, L: base });
}
const plank = (x, y) => {
  if (x % 4 === 3) return WOOD.o;
  return grain(x, y) > 0.75 ? WOOD.n : grain(y, x) > 0.7 ? WOOD.w : WOOD.m;
};
const hoop = (y) => y === 3 || y === 12;
paint('barrel_side', (x, y) => (hoop(y) ? (x % 4 === 1 ? 'a5a8ae' : '77797e') : hoop(y - 1) ? '4c4e52' : plank(x, y)));
paint('barrel_top', (x, y) => (Math.min(x, y, 15 - x, 15 - y) <= 2 ? WOOD.n : plank(y, x)));
const cokeBricks = (x, y) => {
  const row = Math.floor(y / 4);
  const along = (x + (row % 2) * 4) % 8;
  if (y % 4 === 3 || along === 7) return 'a39e92';
  if (y % 4 === 0 || along === 0) return COKE_BRICK[0];
  return grain(x, y) > 0.8 ? COKE_BRICK[2] : COKE_BRICK[1];
};
paint('coke_oven_bricks', cokeBricks);
for (const [suffix, glow] of [['', ['2b2118', '1f1813']], ['_lit', ['ffb347', 'e8641b']]]) {
  paint(`coke_oven_front${suffix}`, (x, y) => {
    const inside = x >= 3 && x <= 12 && y >= 5 && y <= 13;
    if (!inside) return cokeBricks(x, y);
    if (x === 3 || x === 12 || y === 5 || y === 13) return '3a3c40';
    return x % 3 === 0 ? '55575c' : glow[(x + y) % 2];
  });
}

// Pecas pequenas dos outros metais.
const METALS = { ...GEARS, ...SHEETS, ...INGOTS };
for (const metal of ['bismuth_bronze', 'bronze', 'black_bronze', 'black_steel', 'blue_steel', 'gold']) {
  sprite(`${metal}_rod`, SPRITES.copper_rod, cast(METALS[metal]));
}
sprite('gold_small_spring', SPRITES.copper_small_spring, cast(SHEETS.gold));
const LONG_ROD = [
  '', '             d', '            def', '           def', '          def', '         def', '        def', '       def', '      def', '     def', '    def', '   def', '  def', ' def', ' ff',
];
sprite('blue_steel_long_rod', LONG_ROD, cast(INGOTS.blue_steel));
sprite('steel_long_rod', LONG_ROD, cast(STEEL_METAL));
const SPRING = [
  '', '  dddddddddddd', '  e          e', '  ffffffffffff', '   dddddddddd', '   e        e', '   ffffffffff', '  dddddddddddd', '  e          e', '  ffffffffffff', '   dddddddddd', '   e        e',
  '   ffffffffff', '  dddddddddddd', '  ffffffffffff',
];
sprite('blue_steel_spring', SPRING, cast(INGOTS.blue_steel));
const BOLT = ['', '', '', '', '', '        ddd', '       deeef', '       deeef', '      deeff', '     defff', '    def', '    ff'];
for (const metal of ['brass', 'wrought_iron', 'steel']) sprite(`${metal}_bolt`, BOLT, cast(METALS[metal]));
const SCREW = ['', '', '', '         dd', '        deed', '       deffe', '       effef', '      deeff', '     dfef', '    dfef', '   dfef', '   fef', '   ff'];
sprite('steel_screw', SCREW, cast(STEEL_METAL));
sprite('cobalt_brass_screw', SCREW, cast(SHEETS.cobalt_brass));
const RING = ['', '', '', '      dddd', '    ddeeeedd', '   dee    eef', '   de      ef', '  de        ef', '  de        ef', '   de      ef', '   dee    eef', '    ffeeeeff', '      ffff'];
sprite('cobalt_brass_ring', RING, cast(SHEETS.cobalt_brass));
sprite('tin_screw', SCREW, cast(SHEETS.tin));
sprite('tin_ring', RING, cast(SHEETS.tin));
sprite('rubber_ring', RING, cast(RUBBER));
const ROTOR = [
  '', '      ddd', '      deef', '      deef   d', '   d  deef  def', '  dedd eef deef', '  deeedffffdeef', '   feefdddfeef', '    ff dkkf ff', '   dd dfkkf dd', '  deeedffffdeeef', '  deef deef feef', '   ff  deef  ff', '       deef', '       fff',
];
for (const metal of ['cobalt_brass', 'tin']) sprite(`${metal}_rotor`, ROTOR, { ...cast(SHEETS[metal]), k: '2c3231' });
const SMALL_GEAR = [
  '', '', '', '      dd', '   dd ee dd', '   deeeeeef', '    eeffee', '  deee  deef', '  deee  deef', '    eeddee', '   deeeeeef', '   ff ee ff', '      ff',
];
for (const metal of ['brass', 'wrought_iron', 'steel']) sprite(`${metal}_small_gear`, SMALL_GEAR, cast(METALS[metal]));
sprite('copper_file_head', ['', '', '', '          dd', '         dfe', '        dfef', '       dfef', '      dfef', '     dfef', '    dfef', '    eef', '    f']);
sprite('copper_file', ['', '            dd', '           dfe', '          dfef', '         dfef', '        dfef', '       dfef', '      dfef', '      eef', '     +f', '    ++#', '   ++#', '  ++#', '  +#']);
sprite('copper_chisel_head', ['', '', '', '         dd', '        deef', '       deeef', '      deeef', '     deeef', '     eeef', '     fff']);
sprite('copper_chisel', ['', '           dd', '          deef', '         deeef', '        deeef', '       deeef', '       eeef', '      +fff', '     +#', '    +#', '   +#', '  +#', '  #']);
sprite('bronze_mortar', [
  '', '          dd', '          def', '         def', '        def', '  aaaaaadefaa', '  abbbbdefbbc', '  accccccccbc', '  abbbbbbbbbc', '   abbbbbbbc', '   abbbbbbbc', '    abbbbbc', '     ccccc',
], cast(GEARS.bronze));
// Madeira dura: tiras, po, aglomerado e placa. O po segue a forma do fundente.
const STRIP = ['', '', '            ww', '  ww       wmn', '  wmn     wmn', '   wmn   wmnww', '    wmn wmnwmn', '     wmwmnwmn', '      wmnwmn', '     wmnwmn', '    wmnwmwmn', '   wmnwmn wmn', '   nn nn   nn'];
sprite('hardwood_strip', STRIP, WOOD);
sprite('soaked_hardwood_strip', STRIP, { w: '8a7350', m: '66543a', n: '41351f' });
sprite('hardwood_dust', SPRITES.flux, heap(['d8b27c', 'b48a55', '7d5a30']));
const PILE = ['', '', '', '', '', '', '', '', '       uu', '     uuvvu', '    uvvuvvw', '   uvvvvvwww', '    wwwwww'];
sprite('small_hardwood_dust', PILE, heap(['d8b27c', 'b48a55', '7d5a30']));
// O minerio na mo: graos com pedra no meio, os mesmos lavados, o po e um punhado dele.
const GRAINS = [
  '', '', '', '     dd', '    def   aa', '     f   abbc', '  aa      cc', ' abbc  dd', '  cc  deef  dd', '       ff  deef', '   dd       ff', '  deef  aa', '   ff  abbc', '        cc',
];
const WASHED = GRAINS.map((row) => row.replace(/[abc]/g, (ink) => ({ a: 'd', b: 'e', c: 'f' })[ink]));
const REFINED = [
  '', '', '', '      dd', '    ddeed', '   deeedee', '   eedeeeef  dd', '  deeeeefff deef', '  eedeeefff  ff', '  eeeefeff', '   efffff  dd', '    ffff  deef', '           ff',
];
/** Um montinho de po com parte dos graos de outra cor. */
function mixed(name, colors, others, kept) {
  const at = (x, y) => 'uvw'.indexOf(SPRITES.flux[y]?.[x] || ' ');
  writeFileSync(join(out, `${name}.png`), png((x, y) => (at(x, y) < 0 ? undefined : (grain(x + 4, y + 9) > kept ? others : colors)[at(x, y)])));
}
for (const [ore, colors] of Object.entries(VEIN_ORES)) {
  sprite(`crushed_${ore}`, GRAINS, cast(colors));
  sprite(`washed_${ore}`, WASHED, cast(colors));
  sprite(`${ore}_dust`, SPRITES.flux, heap(colors));
  sprite(`small_${ore}_dust`, PILE, heap(colors));
  // Da centrifuga termica sai um grao so, inteiro. O po impuro tem pedra no meio, e o puro brilha.
  sprite(`refined_${ore}`, REFINED, cast(colors));
  mixed(`impure_${ore}_dust`, colors, STONE, 0.62);
  mixed(`pure_${ore}_dust`, colors, ['ffffff', 'ffffff', colors[0]], 0.7);
}
const crumbs = (colors) => (x, y) => (x < 2 || x > 13 || y < 3 || y > 12 ? undefined : y === 12 || x === 13 ? colors[3] : colors[Math.floor(grain(x, y) * 3)]);
writeFileSync(join(out, 'chipboard_composite.png'), png(crumbs(['d8b27c', 'b48a55', '94693a', '5f4220'])));
sprite('wood_plate', SPRITES.copper_plate, cast(['d9b680', 'b98f58', '7a5628']));
sprite('quartz_sand_dust', SPRITES.flux, heap(['f3ead6', 'dccfb0', 'a89a78']));
sprite('flint_dust', SPRITES.flux, heap(['6a6d75', '43464d', '24262b']));
sprite('tiny_flint_dust', PILE, heap(['6a6d75', '43464d', '24262b']));
sprite('soda_ash', SPRITES.flux, heap(['eef3f6', 'ccd6dd', '93a1ab']));
sprite('lime', SPRITES.flux, heap(['ffffff', 'eeeae0', 'bcb6a6']));
sprite('silica_glass_batch', LUMP_LARGE, cast(['f7f4ea', 'd6d6c6', '9ca39a']));
sprite('glass_dust', SPRITES.flux, heap(['ffffff', 'd9eef0', '9dc0c6']));
const GLASS = { p: 'eefafb', q: 'b9dde2', r: '7fa6ad', i: 'd9eef0' };
sprite('glass_tube', ['', '', '      pppp', '     p    r', '     p i  r', '     p i  r', '     p i  r', '     p    r', '     p    r', '     p    r', '     p    r', '     qqqqqq', '     rrrrrr'], GLASS);
const moldOf = (hole) => (x, y) => {
  if (x < 1 || x > 14 || y < 1 || y > 14) return undefined;
  if (hole(x, y)) return '1f252b';
  return x === 1 || y === 1 ? STEEL_METAL[0] : x === 14 || y === 14 ? STEEL_METAL[2] : STEEL_METAL[1];
};
for (const [kind, hole] of Object.entries({
  empty: () => false, plate: (x, y) => x > 3 && x < 12 && y > 3 && y < 12, ball: (x, y) => Math.hypot(x - 7.5, y - 7.5) < 4,
  block: (x, y) => x > 2 && x < 13 && y > 2 && y < 13, ingot: (x, y) => x > 2 && x < 13 && y > 5 && y < 11,
})) writeFileSync(join(out, `${kind}_mold.png`), png(moldOf(hole)));
// Do circuito.
sprite('sticky_resin', LUMP_LARGE, cast(['f0c060', 'c98a24', '8a5712']));
const BLANK_BOARD = [
  '', '', '', ' dddddddddddddd', ' deoeeeeeeoeeef', ' deeeeoeeeeeeef', ' dooeeeeeeeooef', ' deeeeeeoeeeeef', ' deeoeeeeeeeeof', ' deeeeeeeooeeef', ' doeeeoeeeeeeef', ' dffffffffffffg', ' gggggggggggggg',
];
sprite('resin_circuit_board', BLANK_BOARD, { ...cast(['e0a848', 'b87a2a', '7d4e16']), o: 'cf9438', g: '4e3010' });
const VACUUM_TUBE = [
  '', '     pppp', '    p    r', '    p oo r', '   p o  o r', '   p oooo r', '   p  oo  r', '   p  oo  r', '    p oo r', '   deeeeeef', '   dffffffg', '    g g g g', '    g g g g', '    g   g',
];
sprite('vacuum_tube', VACUUM_TUBE, { ...cast(STEEL_METAL), ...GLASS, o: 'cf9438', g: COPPER[1] });
sprite('unfinished_vacuum_tube', [...Array(5).fill(''), ...VACUUM_TUBE.slice(5)], { ...cast(['e0a848', 'b87a2a', '7d4e16']), ...GLASS, o: 'cf9438', g: COPPER[1] });
// Do motor. A haste magnetica tem um polo de cada cor.
const CAST_IRON = ['dcdcdc', 'a8a8a8', '6b6b6b'];
sprite('iron_rod', SPRITES.copper_rod, cast(CAST_IRON));
const MAGNET = SPRITES.copper_rod.map((row, y) => (y < 6 ? row.replace(/[def]/g, (ink) => ({ d: 'r', e: 's', f: 't' })[ink]) : y > 10 ? row.replace(/[def]/g, (ink) => ({ d: 'u', e: 'v', f: 'w' })[ink]) : row));
const POLES = { r: 'd8503f', s: 'b03426', t: '7c2118', u: '6f93e0', v: '4a69b8', w: '2f447c' };
sprite('magnetic_iron_rod', MAGNET, { ...cast(CAST_IRON), ...POLES });
sprite('magnetic_steel_rod', MAGNET, { ...cast(STEEL_METAL), ...POLES });
const MOTOR = [
  '', '', '    dddddddd', '   deeeeeeeef', '  gdecccccceef', '  gdcoooooocef  s', ' sgdecccccceefss', ' sgdcoooooocefss', ' sgdecccccceefss', '  gdcoooooocef  s', '  gdecccccceef', '   feeeeeeeef', '    ffffffff', '   gg      gg', '   gg      gg',
];
sprite('lv_electric_motor', MOTOR, { ...cast(STEEL_METAL), c: COPPER[1], o: COPPER[2], g: '3f4348', s: CAST_IRON[1] });
// Do pistao, da esteira e do braco: chapa, borracha e uma garra, com o cobre do motor a mostra.
sprite('lv_electric_piston', [
  '', '   dddddddd', '   deeeeeef', '   ffffffff', '      de', '      de', '      de', '    dddddd', '   deeeeeef', '   deccccef', '   decoooef', '   deccccef', '   deeeeeef', '   ffffffff',
], { ...cast(STEEL_METAL), c: COPPER[1], o: COPPER[2] });
sprite('lv_conveyor_module', [
  '', '', '', '', '  rrrrrrrrrrrr', ' rssssssssssssr', ' rsdesssdesssdr', ' rsfesssfesssfr', ' rttttttttttttr', '  dddddddddddd', '  deccedeccedef', '  deccedeccedef', '  ffffffffffff',
], { ...cast(STEEL_METAL), c: COPPER[1], r: RUBBER[0], s: RUBBER[1], t: RUBBER[2] });
sprite('lv_robot_arm', [
  '', '         d  d', '        de  ef', '        dee ef', '         deef', '         def', '        dcf', '       def', '      def', '     dcf', '    def', '   dddddd', '   deccef', '  ffffffff',
], { ...cast(STEEL_METAL), c: COPPER[1] });
// Mais grosso que o cano pequeno.
sprite('bronze_normal_pipe', [
  '', '', '         dddd', '       ddgggge', '      deggggge', '     deeggggef', '    deeeeggeef', '   deeeeeeeef', '  deeeeeeeef', '  eeeeeeeef', '  eeeeeeef', '  feeeeef', '   fffff',
], { ...cast(METALS.bronze ?? SHEETS.bronze), g: '2c2320' });
// O rotor dentro do cano, com os aneis de borracha nas pontas.
sprite('lv_electric_pump', [
  '', '   rr      rr', '   rsddddddsr', '   rseeeeeest', '   rseggggest', '   rseg--gest', '   rseg--gest', '   rseggggest', '   rseeeeeest', '   rsffffffst', '   tt  cc  tt', '     dccccd', '     deeeef', '     ffffff',
], { ...cast(SHEETS.bronze ?? METALS.bronze), g: '24282c', '-': SHEETS.tin[0], c: COPPER[1], r: RUBBER[0], s: RUBBER[1], t: RUBBER[2] });
const HUGE_PIPE = [
  '', '        dddddd', '      ddggggggd', '     dggggggggge', '    dgggggggggge', '    dgggggggggge', '    dgggggggggef', '   deggggggggeef', '  deeeggggggeeef', ' deeeeeeeeeeeef', ' deeeeeeeeeeef', ' deeeeeeeeeef', '  eeeeeeeeef', '   feeeeeff', '    fffff',
];
sprite('steel_huge_pipe', HUGE_PIPE, { ...cast(STEEL_METAL), g: '1f252b' });
sprite('raw_rubber', LUMP_LARGE, cast(['e6d7ae', 'c2ae7c', '857449']));
sprite('rubber_ingot', INGOT, cast(RUBBER));
const LOOSE_WIRE = ['', '', '', '     dddddd', '   dd      ee', '  d  dddd    f', '  d d    e   f', '  e d    f   f', '  e  effff  f', '   ff      ff  d', '     ffffffffee'];
sprite('red_alloy_wire', LOOSE_WIRE, cast(SHEETS.red_alloy));
sprite('fluid_pipe', ['', '', '', '         ddd', '        dgggf', '       deggge', '      deeegef', '     deeeeef', '    deeeeef', '   deeeeef', '   eeeeef', '   feeef', '    fff'], { ...cast(COPPER), g: '2c2320' });
sprite('brass_hand', ['', '', '    d d d', '    e e e d', '    e e e e', '    e e e e', ' d  eeeeeee', ' ee eeeeeef', '  eeeeeeeef', '   eeeeeeef', '    eeeeef', '     deef', '     deef', '     ffff'], cast(INGOTS.brass));
sprite('electron_tube', [
  '', '      pppp', '     p    r', '    p  oo  r', '    p o  o r', '    p oooo r', '    p  oo  r', '    p  oo  r', '    qqqqqqqq', '    deeeeeef', '    ffffffff', '     g    g', '     g    g',
], { ...cast(WROUGHT_IRON), ...GLASS, o: 'e8641b', g: SHEETS.red_alloy[1] });
const MECHANISM = [
  '', '  dddddddddddd', ' deeeeeeeeeeeef', ' de  oo    ggef', ' deoooooo  ggef', ' deooppoo  ggef', ' deoppppooooeef', ' deoooooooppoef', ' de  oo  ooooef', ' deg   ggg  eef', ' deggg g ggg ef', ' deeeeeeeeeeeef', ' ffffffffffffff',
];
const [BRASS_SHADE] = [INGOTS.brass[2]];
sprite('precision_mechanism', MECHANISM, { ...cast(SHEETS.gold), o: INGOTS.brass[1], p: BRASS_SHADE, g: WROUGHT_IRON[1] });
sprite('incomplete_precision_mechanism', MECHANISM.map((row) => row.replace(/[gp]/g, ' ')), { ...cast(SHEETS.gold), o: INGOTS.brass[1] });

/** Uma imagem em movimento: os quadros um embaixo do outro, e um arquivo que diz o ritmo. */
const film = (name, frames, frametime, pixels) => {
  const strip = (x, y) => pixels(x, y % SIZE, Math.floor(y / SIZE));
  writeFileSync(join(blocks, `${name}.png`), png(strip, SIZE, SIZE * frames));
  writeFileSync(join(blocks, `${name}.png.mcmeta`), `${JSON.stringify({ animation: { frametime } })}\n`);
};
// Eixo e roda dentada. Quatro quadros valem um dente, e um dente e um oitavo de volta.
const lathe = (x, y, frame = 0) => [STEEL_METAL[0], STEEL_METAL[1], STEEL_METAL[1], STEEL_METAL[2]][(x + 4 - (frame % 4) + 2) % 4];
const FRAMES = 4;
const turned = (x, y, frame, count) => {
  const angle = Math.atan2(y - 7.5, x - 7.5) - (2 * Math.PI * frame) / (count * FRAMES);
  return Math.cos(angle * count);
};
const gearFace = (x, y, frame = 0) => {
  const far = Math.hypot(x - 7.5, y - 7.5);
  const wave = turned(x, y, frame, 8);
  if (far > 8.4 || (far > 6.4 && wave < 0)) return undefined;
  if (far > 6.4) return wave > 0.6 ? STEEL_METAL[1] : STEEL_METAL[2];
  return x + y < 15 ? STEEL_METAL[0] : STEEL_METAL[1];
};
const hubFace = (x, y, frame = 0) => {
  const far = Math.hypot(x - 7.5, y - 7.5);
  if (far > 5.4) return STEEL_METAL[1];
  if (far > 4.4) return STEEL_METAL[0];
  return turned(x, y, frame, 8) > 0.2 ? STEEL_METAL[1] : STEEL_METAL[2];
};
paint('steel_shaft', lathe);
paint('steel_shaft_end', (x, y) => (x === y || x + y === 15 ? STEEL_METAL[2] : STEEL_METAL[1]));
paint('steel_gear', gearFace);
paint('steel_hub', hubFace);
paint('steel_rim', plated(STEEL_METAL));
film('steel_shaft_on', FRAMES, 1, lathe);
film('steel_gear_on', FRAMES, 1, gearFace);
film('steel_hub_on', FRAMES, 1, hubFace);
paint('crank_wood', (x, y) => (grain(x, y) > 0.75 ? WOOD.n : grain(y, x) > 0.7 ? WOOD.w : WOOD.m));
film('crank_spin', 16, 2, (x, y, frame) => {
  const angle = (2 * Math.PI * frame) / 16;
  const [across, down] = [x - 7.5, y - 7.5];
  const along = across * Math.cos(angle) + down * Math.sin(angle);
  const aside = Math.abs(down * Math.cos(angle) - across * Math.sin(angle));
  if (along < 0 || along > 7.6 || aside > 1.3) return undefined;
  return along > 5.6 ? WOOD.o : aside > 0.7 ? WOOD.n : WOOD.m;
});
// Carcacas: a tora descascada com cantos de chapa.
const banded = (metal, wood) => (x, y) => {
  const edge = Math.min(x, y, 15 - x, 15 - y);
  if (edge === 0) return x === 15 || y === 15 ? metal[2] : metal[0];
  if (edge === 1) return metal[1];
  if (edge === 2) return metal[2];
  return x % 4 === 3 ? wood[2] : grain(x, y) > 0.7 ? wood[2] : grain(y, x) > 0.7 ? wood[0] : wood[1];
};
paint('andesite_casing', banded(WROUGHT_IRON, ['c8a873', 'ad8b58', '84653c']));
const SHADOW = banded(GEARS.black_steel, ['8d7a68', '6f5e4f', '4c4037']);
paint('shadow_steel_casing', SHADOW);
paint('deployer_shaft', (x, y) => {
  const far = Math.max(Math.abs(x - 7.5), Math.abs(y - 7.5));
  return far < 2 ? (x === y || x + y === 15 ? STEEL_METAL[2] : STEEL_METAL[0]) : far < 3 ? '1a1b1f' : SHADOW(x, y);
});
paint('deployer_under', (x, y) => (Math.max(Math.abs(x - 7.5), Math.abs(y - 7.5)) < 3 ? '1a1b1f' : SHADOW(x, y)));
paint('brass_block', plated(INGOTS.brass));
paint('ulv_machine_casing', (x, y) => {
  const edge = Math.min(x, y, 15 - x, 15 - y);
  return edge === 4 ? (x === 4 || y === 4 ? IRON.dark : IRON.light) : casing(x, y, IRON);
});
paint('basin', (x, y) => {
  const [light, base, dark] = ['8d9096', '6b6e75', '44474d'];
  if (y === 0 || y === 14) return light;
  if (y === 1 || y === 15) return dark;
  return x % 8 === 0 ? dark : x % 8 === 1 ? light : grain(x, y) > 0.8 ? dark : base;
});
paint('vulcanized_latex_top', (x, y) => ['c9b98c', 'd3c49a', 'c9b98c', 'bcab7c'][Math.floor(grain(x, y) * 4)]);
paint('depot', banded(WROUGHT_IRON, ['8d8d8d', '757575', '5c5c5c']));
paint('depot_top', (x, y) => {
  const far = Math.max(Math.abs(x - 7.5), Math.abs(y - 7.5));
  return far > 6 ? WROUGHT_IRON[2] : far > 5 ? WROUGHT_IRON[0] : far > 4 ? WROUGHT_IRON[2] : '757575';
});
paint('depot_piece', plated(SHEETS.gold));
paint('press_head', (x, y) => (y > 12 ? RUBBER[1] : casing(x, y, STEEL)));

// Mesa de artesao: parafusos, madeira tratada, maco, placa impressa e a propria mesa.
for (const metal of ['bismuth_bronze', 'bronze', 'black_bronze']) sprite(`${metal}_screw`, SCREW, cast(METALS[metal]));
const TREATED = { w: '8a5a34', m: '6b4224', n: '472a14', o: '2e1a0b' };
sprite('treated_lumber', LUMBER, TREATED);
sprite('wooden_mallet', [
  '', '        ww', '       wmmn', '      wmmmmn', '     wmmmmmmn', '    wmmmmmmmmn', '     nmmmmmmmn', '      nmmmmmn', '     oonmmmn', '    oo  nmn', '   oo    n', '  oo', ' oo', ' o',
], WOOD);
// As trilhas seguem o desenho que o jogador tira da grade, com um contorno de resina.
const printed = (traces, [edge, base, dark], metal) => png((x, y) => {
  if (x < 1 || x > 14 || y < 1 || y > 14) return undefined;
  if (x === 14 || y === 14) return dark;
  const cell = x < 2 || y < 2 || x > 13 || y > 13 ? 'X' : traces[Math.floor((y - 2) / 2)][Math.floor((x - 2) / 2)];
  return cell === 'X' ? (x === 1 || y === 1 ? edge : base) : (x + y) % 5 === 0 ? metal[0] : metal[1];
});
writeFileSync(join(out, 'resin_printed_circuit_board.png'), printed(['X XXXX', '  XX X', 'X  X X', 'X XX X', ' XXX X', 'XXX  X'], ['b87a2a', '7d4e16', '4e3010'], COPPER));
const treatedBoard = (x, y) => (y % 8 === 7 ? TREATED.o : y % 8 === 0 ? TREATED.w : grain(x, y) > 0.78 ? TREATED.n : TREATED.m);
paint('treated_wood', treatedBoard);
paint('artisan_table_side', (x, y) => (y === 0 ? WROUGHT_IRON[0] : y === 3 ? WROUGHT_IRON[2] : y < 4 ? (x % 5 === 2 ? WROUGHT_IRON[2] : WROUGHT_IRON[1]) : treatedBoard(x, y)));
// O tampo mostra a grade 6x6, dentro de uma moldura de chapa com um parafuso em cada canto.
paint('artisan_table_top', (x, y) => {
  const edge = Math.min(x, y, 15 - x, 15 - y);
  if (edge < 2) {
    const corner = Math.min(x, 15 - x) === 1 && Math.min(y, 15 - y) === 1;
    return corner ? GEARS.bismuth_bronze[0] : x === 0 || y === 0 ? WROUGHT_IRON[0] : x === 15 || y === 15 ? WROUGHT_IRON[2] : WROUGHT_IRON[1];
  }
  return (x - 2) % 2 === 1 || (y - 2) % 2 === 1 ? TREATED.n : TREATED.m;
});

// Papel: a polpa, a folha molhada e a folha bruta, e a mesma folha sendo raspada ate ficar branca.
sprite('treated_hardwood_dust', SPRITES.flux, heap(['cbbd98', 'a3946d', '716547']));
const SHEET = ['', '', '   dddddddddd', '  deeeeeeeeeef', '  deeegeeeeeef', '  deeeeeeegeef', '  degeeeeeeeef', '  deeeeegeeeef', '  deeegeeeeeef', '  deeeeeeeegef', '  deeegeeeeeef', '  deeeeeegeeef', '   ffffffffff'];
sprite('soaked_unrefined_paper', SHEET, { ...cast(['b3a47c', '94855f', '665a3e']), g: '7d7050' });
sprite('unrefined_paper', SHEET, { ...cast(['e6d9b2', 'c9b98c', '94865e']), g: 'b0a072' });
const fiber = ([light, base, dark]) => (x, y) => (grain(x, y) > 0.86 ? dark : grain(y, x) > 0.8 ? light : base);
paint('paper_wet', fiber(['b3a47c', '94855f', '7d7050']));
paint('paper_raw', fiber(['e6d9b2', 'c9b98c', 'b0a072']));
[['e6d9b2', 'c9b98c', 'b0a072'], ['eae0c0', 'd3c69f', 'bdb088'], ['efe7cf', 'dfd5b6', 'cbc09d'], ['f4efde', 'e9e2cb', 'd8d0b5'], ['ffffff', 'f7f5ee', 'ebe7da']]
  .forEach((colors, count) => paint(`paper_${count}`, fiber(colors)));
paint('drying_mat', (x, y) => {
  const strand = (Math.floor(x / 2) + Math.floor(y / 2)) % 2;
  if (x === 0 || y === 0 || x === 15 || y === 15) return '2f4420';
  return strand ? (x % 2 ? '5f8240' : '7a9c54') : (y % 2 ? '4b6a31' : '5f8240');
});
// Circuito: o resistor com as faixas de cor, o tanque de cobre e vidro, e a placa por montar e pronta.
sprite('resistor', [
  '', '', '            g', '           g', '        uu g', '       uvvu', '      uxvyvw', '     uvxxyyw', '    uvzvxyw', '    uvzzvw', '     wvzw', '    g wwv', '   g', '  g',
], { u: 'e9d3a0', v: 'cfae6e', w: '8f7136', x: 'b8351f', y: '2b2b30', z: '6a3aa0', g: COPPER[1] });
sprite('fluid_tank', [
  '', '  dddddddddd', '  deeeeeeeef', '  ffffffffff', '   dpiiiiqf', '   dpiiiiqf', '   dpiiiiqf', '   dpiiiiqf', '   dpiiiiqf', '   dpiiiiqf', '   dpiiiiqf', '  dddddddddd', '  deeeeeeeef', '  ffffffffff',
], { ...cast(COPPER), p: 'eaf4f8', i: 'c3dbe4', q: '9dbcc8' });
const BOARD = { r: 'a8702a', R: '7d4e16', o: '4e3010', c: COPPER[1], C: COPPER[0], t: 'c9b7e0', T: '6d5a8a', k: '26262b', s: STEEL_METAL[0], S: STEEL_METAL[1], x: 'cfae6e' };
sprite('unfinished_basic_electronic_circuit', [
  '', ' rrrrrrrrrrrrrr', ' rRcRRRRRRRcRRo', ' rRcRRRRRRRcRRo', ' rRcRRxxxRRcRRo', ' rRCccRRRRcCRRo', ' rRRRcRRRRcRRRo', ' rRRRcRRRRcRRRo', ' rRRRCccccCRRRo', ' rRRRRRcRRRRRRo', ' rRxxxRcRRRRRRo', ' rRRRRRCccccRRo', ' rRRRRRRRRRcRRo', ' ooooooooooooooo'.slice(0, 15),
], BOARD);
sprite('basic_electronic_circuit', [
  '', ' rrrrrrrrrrrrrr', ' rRcRttTRRRcRRo', ' rRcRttTRttTRRo', ' rRcRTTTRttTRRo', ' rRCccRRRTTTRRo', ' rxxxcRssssSRRo', ' rRRRcRsSSSSccC', ' rxxxCcsSSSkRRo', ' rRRRRRSSSkkRRo', ' cccccCRRcRRRRo', ' rRRRRRRRcRkkRo', ' rRRRRRRRCckkRo', ' oooooooooooooo',
], BOARD);
// Bomba e bocal: a boca de cobre solta e a de aco puxa; a seta diz para onde vai o liquido.
const mouth = (metal) => (x, y) => {
  const far = Math.hypot(x - 7.5, y - 7.5);
  return far < 3.2 ? '17181b' : far < 4.4 ? metal[2] : far < 5.4 ? metal[0] : metal[1];
};
paint('pump_out', mouth(COPPER));
paint('pump_in', mouth(STEEL_METAL));
paint('pump_side', (x, y) => {
  const wide = y >= 3 && y <= 7 ? y - 3 : y > 7 && y <= 12 ? 1 : -1;
  return Math.abs(x - 7.5) < wide + 0.6 ? COPPER[0] : casing(x, y, STEEL);
});
paint('spout_top', plated(COPPER));
paint('spout_side', (x, y) => {
  const inside = x >= 4 && x <= 11 && y >= 3 && y <= 8;
  if (!inside) return plated(COPPER)(x, y);
  return x === 4 || y === 3 ? '9dbcc8' : (x + y) % 6 === 0 ? 'eaf4f8' : 'c3dbe4';
});
paint('spout_tip', plated(WROUGHT_IRON));
// O que o alto-forno eletrico pede, e o que ele da.
sprite('invar_rod', SPRITES.copper_rod, cast(SHEETS.invar));
const FINE_WIRE = [
  '', '', '     dd  dd', '    d  dd  e', '   d  d  e  f', '   e  e  f  f', '    e  ff  f', '     ff  ff', '    d  dd  e', '   d  d  e  f', '   e  e  f  f', '    e  ff  f', '     ff  ff',
];
sprite('steel_fine_wire', FINE_WIRE, cast(STEEL_METAL));
const FOIL = [
  '', '', '', '        dddd', '     ddddeef', '   dddeeeef', '  ddeeeeeff', '  deeeeeff', '   eeeefff', '   eefff', '    ff',
];
sprite('blue_steel_foil', FOIL, cast(INGOTS.blue_steel));
sprite('lv_voltage_coil', [
  '', '      rr', '      ss', '   dddddddd', '   eeeeeeee', '   ffffffff', '   dddddddd', '   eeeeeeee', '   ffffffff', '   dddddddd', '   eeeeeeee', '   ffffffff', '      ss', '      tt',
], { ...cast(STEEL_METAL), r: 'dcdcdc', s: 'a8a8a8', t: '6b6b6b' });
sprite('copper_crowbar', [
  '', '         ddd', '        de ef', '        e   e', '            f', '           bq', '          be', '         bq', '        be', '       bq', '      be', '     bq', '    ee', '   ef', '   f',
], { ...cast(COPPER), b: '5f7fe0', q: '2f47a8' });
sprite('magnesia', SPRITES.flux, heap(['ffffff', 'f1ece6', 'c7bdb3']));
sprite('refractory_clay_dust', SPRITES.flux, heap(['cbb59d', 'a58b70', '6f5a45']));
const MAGNESIA_BRICK = ['c9b9ab', '9c8878', '5f5046'];
sprite('magnesia_refractory_brick_dust', SPRITES.flux, heap(MAGNESIA_BRICK));
sprite('magnesia_refractory_brick', BRICK, cast(MAGNESIA_BRICK));
sprite('sapphire', [
  '', '', '', '     dddddd', '    ddeeeeef', '   ddeeeeeeff', '   deeeeeeeff', '    eeeeeeff', '     eeeeff', '      eeff', '       ef',
], cast(GEM_ORES.sapphire));
const ALUMINIUM = ['e9f4fb', 'b4cbdb', '6d8798'];
sprite('aluminium_ingot', INGOT, cast(ALUMINIUM));
sprite('aluminium_plate', SPRITES.copper_plate, cast(ALUMINIUM));
sprite('aluminium_nugget', ['', '', '', '', '', '       dd', '     ddeef', '    deeeef', '    deeeff', '     efff'], cast(ALUMINIUM));
paint('tin_alloy', (x, y) => ['8b9794', 'a5b0ae', 'a5b0ae', 'c4ceca'][Math.floor(grain(x, y) * 4)]);
paint('glue', (x, y) => ['e8d9a8', 'f1e6bf', 'e8d9a8', 'd9c78e'][Math.floor(grain(x, y) * 4)]);

console.log(`${recipes.length + heads.length} padroes desenhados em ${out}`);
// O que a lavadora e as centrifugas separam, e o caminho do diodo.
const SEPARATED = {
  cobalt: ['a9c4f0', '6a86c8', '33407f'],
  nickel: ['eef0d8', 'c3c8a4', '80855f'],
  gallium: ['c9d2f7', '8f9ad8', '4d5796'],
  yellow_garnet: ['fbf28a', 'd6c22c', '8a7412'],
  calcium: ['fffaf0', 'f1e4cd', 'b5a68c'],
  goethite: ['c4b061', '8d7a34', '4a3f1c'],
  iron: ['dcd8d4', 'a8a29d', '66605c'],
  lead: ['a59ab4', '6f6482', '3b3149'],
  tin: ['f0f3f5', 'c4ccd2', '7f8a92'],
  potassium: ['e6eef8', 'b6c6da', '71839b'],
  aluminium: ALUMINIUM,
  silicon: ['8a8c98', '555863', '262934'],
  stone: STONE,
  arsenic: ['c9ccb8', '95987f', '55583f'],
  realgar: GEM_ORES.realgar,
  gallium_arsenide: ['c9b3f2', '8a6bc9', '4a3180'],
};
for (const [name, colors] of Object.entries(SEPARATED)) sprite(`${name}_dust`, SPRITES.flux, heap(colors));
sprite('small_gallium_arsenide_dust', PILE, heap(SEPARATED.gallium_arsenide));
sprite('copper_fine_wire', FINE_WIRE, cast(COPPER));
// Um prisma alto, um baixo e uma lasca.
sprite('realgar', [
  '', '         d', '        dee', '       deeef', '       deeef', '       deeef', '   d   deeef', '  dee  deeef', '  deef deeef', '  deef deefff', '  deeefdeef df', '   deeedeefdeef', '   eeeeeefffeff', '    ffffff  ff',
], cast(GEM_ORES.realgar));
// Um tubinho de vidro com a pastilha no meio, uma faixa preta e um fio em cada ponta.
sprite('diode', [
  '', '', '            c', '           c', '         pq', '        pqqr', '       kkqr', '      pkksr', '     psskk', '     pssq', '     rqqr', '      rr', '    c', '   c', '  c',
], { ...GLASS, c: COPPER[1], k: '1d2024', s: SEPARATED.gallium_arsenide[1] });
paint('molten_glass', (x, y) => ['e8a062', 'f2b27a', 'f2b27a', 'ffd6a3'][Math.floor(grain(x, y) * 4)]);
// Da baquelite a placa fenolica, e o circuito de media tensao.
const SILVER = ['eef3f8', 'b9c4cf', '6f7c8a'];
sprite('silver_wire', LOOSE_WIRE, cast(SILVER));
sprite('gold_wire', LOOSE_WIRE, cast(SHEETS.gold));
sprite('copper_long_rod', LONG_ROD, cast(COPPER));
sprite('copper_spring', SPRING, cast(COPPER));
sprite('sodium_hydroxide_dust', SPRITES.flux, heap(['ffffff', 'e3edf4', 'adbfcd']));
sprite('treated_wood_dust', SPRITES.flux, heap(['8a5a34', '6b4224', '3f2512']));
writeFileSync(join(out, 'treated_chipboard_composite.png'), png(crumbs(['8a5a34', '6b4224', '4f2f18', '2e1a0b'])));
sprite('bakelite_plate', SPRITES.copper_plate, cast(BAKELITE));
sprite('bakelite_foil', FOIL, cast(BAKELITE));
sprite('phenolic_circuit_board', BLANK_BOARD, { ...cast(['c9813a', 'a35e1c', '6b3a0a']), o: 'b8702a', g: '3f2206' });
writeFileSync(join(out, 'phenolic_printed_circuit_board.png'), printed(['X  XX ', ' XXXX ', 'XX X  ', 'XX XXX', 'XX XX ', '  XX  '], ['a35e1c', '6b3a0a', '3f2206'], SILVER));
/** Uma placa com o que vai em cima, doze por dez. */
const loaded = (rows) => ['', ` ${'r'.repeat(14)}`, ...rows.map((row) => ` r${row}o`), ` ${'o'.repeat(14)}`];
const GOOD_BOARD = { ...BOARD, r: 'a35e1c', R: '6b3a0a', o: '3f2206', c: SILVER[1], d: GLASS.q, e: '1d2024', x: '8a5325' };
sprite('unfinished_good_electronic_circuit', loaded([
  'RcRRRRRRRRcR', 'RcRxxRRxxRcR', 'RccccRRccccR', 'RRRRcRRcRRRR', 'RxxRcRRcRxxR', 'RxxRccccRxxR', 'RRRRcRRcRRRR', 'RccccRRccccR', 'RcRxxRRxxRcR', 'RcRRRRRRRRcR',
]), GOOD_BOARD);
sprite('good_electronic_circuit', loaded([
  'RcRkkRRkkRcR', 'RcktTkktTkcR', 'RcktTkktTkcR', 'RcRkkcckkRcR', 'RRRRcRRcRRRR', 'RdedcRRcdedR', 'RRRRcssScRRR', 'RkkRcsSScRRR', 'RkkccSSSccRR', 'RcRRRRRRRRcR',
]), GOOD_BOARD);
// A media tensao: aluminio, aco magnetico e a liga de magnesio.
const MAGNALIUM = ['f3ecff', 'c3b6e6', '7d6cab'];
sprite('aluminium_rod', SPRITES.copper_rod, cast(ALUMINIUM));
sprite('aluminium_double_plate', DOUBLE_PLATE, cast(ALUMINIUM));
sprite('aluminium_huge_pipe', HUGE_PIPE, { ...cast(ALUMINIUM), g: '2b363d' });
sprite('mv_electric_motor', MOTOR, { ...cast(ALUMINIUM), c: SHEETS.cupronickel[1], o: SHEETS.cupronickel[2], g: '4d5d68', s: STEEL_METAL[1] });
sprite('sapphire_dust', SPRITES.flux, heap(GEM_ORES.sapphire));
sprite('magnesium_dust', SPRITES.flux, heap(['ffe9e6', 'e3bcb8', 'a67874']));
sprite('magnalium_ingot', INGOT, cast(MAGNALIUM));
sprite('magnalium_plate', SPRITES.copper_plate, cast(MAGNALIUM));
sprite('magnalium_rod', SPRITES.copper_rod, cast(MAGNALIUM));
sprite('magnalium_bolt', BOLT, cast(MAGNALIUM));
sprite('magnalium_screw', SCREW, cast(MAGNALIUM));
sprite('magnalium_ring', RING, cast(MAGNALIUM));
sprite('magnalium_rotor', ROTOR, { ...cast(MAGNALIUM), k: '33293f' });
