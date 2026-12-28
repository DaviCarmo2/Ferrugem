// Desenha os icones das pecas de argila e das cabecas de ferramenta a partir dos padroes de
// lascamento, mais os poucos itens sem icone no jogo base, os simbolos dos golpes da bigorna e as
// faces das maquinas e do fio.
// Uso: node tools/make-textures.mjs
// O desenho sai de mods/tfg/src/sim/knapping.rs, entao o molde sempre mostra o que se lasca nele.
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { crc32, deflateSync } from 'node:zlib';

const mod = resolve(dirname(fileURLToPath(import.meta.url)), '..', 'mods', 'tfg');
const out = join(mod, 'assets', 'tfg', 'textures', 'item');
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
};
const ORES = {
  small_bismuthinite: ['c3cad0', '838d96', '4b535b'],
  small_sphalerite: ['e3bd72', 'aa7932', '63421b'],
  small_hematite: ['c98a80', '96493f', '5a2621'],
  small_limonite: ['e8c77a', 'c1903a', '7a561c'],
  small_magnetite: ['8d939c', '545a64', '2c3037'],
};
/** Minerios que tambem tem bloco: o pequeno, os brutos e a rocha com graos saem destas cores. */
const VEIN_ORES = {
  garnierite: ['a5d692', '5f9a4f', '315828'],
  native_gold: ['ffe98a', 'e6b42f', '916a10'],
  native_silver: ['f3f5f9', 'c2c9d6', '7c8596'],
  cassiterite: ['c79a6e', '7d5434', '432a19'],
};
for (const [ore, colors] of Object.entries(VEIN_ORES)) ORES[`small_${ore}`] = colors;
const STONE = ['a9a9a9', '7f7f7f', '565656'];
const KAOLIN = ['f3e7dc', 'd9c3b2', 'a98f7e'];
const GRAPHITE = ['7b7f88', '4a4d55', '25272c'];
const FIRE_CLAY = ['d9ccba', 'b5a592', '7e6f60', '4f463c'];
const CRUCIBLE = ['c9a183', 'a67c60', '6f4f3c'];

function png(pixels, side = SIZE) {
  const chunk = (type, data) => {
    const body = Buffer.concat([Buffer.from(type, 'latin1'), data]);
    const [size, sum] = [Buffer.alloc(4), Buffer.alloc(4)];
    size.writeUInt32BE(data.length);
    sum.writeUInt32BE(crc32(body));
    return Buffer.concat([size, body, sum]);
  };
  const header = Buffer.alloc(13);
  header.writeUInt32BE(side, 0);
  header.writeUInt32BE(side, 4);
  header.set([8, 6, 0, 0, 0], 8);
  const rows = [];
  for (let y = 0; y < side; y += 1) {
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
const recipes = [...source.matchAll(/result: "tfg:unfired_ceramic_(\w+)",\s*count: \d+,\s*rows: &\[([^\]]+)\]/g)];
if (!recipes.length) throw new Error('nenhum padrao encontrado em knapping.rs');
mkdirSync(out, { recursive: true });

for (const [, piece, text] of recipes) {
  const rows = [...text.matchAll(/"([X ]+)"/g)].map((found) => found[1]);
  // Fora do desenho a argila fica.
  const kept = (column, row) => (rows[row]?.[column] ?? 'X') === 'X';
  const isMold = piece.endsWith('_mold');
  draw(`unfired_ceramic_${piece}`, kept, RAW, { rest: isMold ? RAW[3] : undefined });
  if (isMold) draw(`ceramic_${piece}`, kept, FIRED, { rest: FIRED[3] });
  if (!piece.endsWith('_head_mold')) continue;
  // A cabeca de metal tem a forma do vao.
  for (const [metal, colors] of Object.entries(GEARS)) {
    draw(`${metal}_${piece.replace('_mold', '')}`, (column, row) => !kept(column, row), colors, centered(rows, ' '));
  }
}

// Cabecas de pedra: o proprio desenho. A mesma cabeca aparece em mais de um; vale o que faz uma so.
const heads = [...source.matchAll(/result: "tfg:(stone_\w+_head)",\s*count: 1,\s*rows: &\[([^\]]+)\]/g)];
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
  sprite(`${metal}_ingot`, INGOT, ink);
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
const FIRE_PATTERN = source.match(/result: "tfg:unfired_crucible",\s*count: 1,\s*rows: &\[([^\]]+)\]/);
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
const symbols = join(mod, 'assets', 'tfg', 'textures', 'gui', 'sprites', 'anvil');
mkdirSync(symbols, { recursive: true });
for (const [name, rows] of Object.entries(STEPS)) {
  const ink = { '#': '26262b', '+': COPPER[1] };
  writeFileSync(join(symbols, `${name}.png`), png((x, y) => ink[rows[y]?.[x]], 10));
}
// Faces dos blocos. O casco e uma chapa com borda e rebites; a frente de cada maquina vai por cima,
// em 10 x 10, a partir do ponto (3, 3).
const STEEL = { light: '9aa3ab', base: '7d868e', dark: '5b636a', rivet: '4a5157' };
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
  wiremill: {
    off: '3a4046', on: '6fd06f', behind: (x, y) => casing(x, y, STEEL),
    rows: ['oo      oo', '', '##########', '##-++++-##', '##-----###', 'eeeeeeeeee', '##-++++-##', '##-----###', '##########', ''],
  },
};
const blocks = join(mod, 'assets', 'tfg', 'textures', 'block');
mkdirSync(blocks, { recursive: true });
const paint = (name, pixels) => writeFileSync(join(blocks, `${name}.png`), png(pixels));
paint('machine_side', (x, y) => casing(x, y, STEEL));
paint('machine_top', (x, y) => {
  const grate = x > 3 && x < 12 && y > 3 && y < 12;
  return grate ? (y % 2 ? STEEL.rivet : STEEL.light) : casing(x, y, STEEL);
});
paint('boiler_side', boilerSide);
for (const [name, { rows, off, on, behind }] of Object.entries(FACES)) {
  for (const [suffix, glow] of [['', off], ['_on', on]]) {
    const ink = { '#': '24282c', '+': 'b9c0c6', '-': '6a727a', o: glow, e: COPPER[1] };
    paint(`${name}_front${suffix}`, (x, y) => ink[rows[y - 3]?.[x - 3]] ?? behind(x, y));
  }
}
// O casco da caldeira, de ferro forjado; a caixa de aco, com uma moldura dentro; e a carcaca, que e
// a caixa com cantoneiras de aco vermelho e uma tomada no meio.
const IRON = { light: WROUGHT_IRON[0], base: WROUGHT_IRON[1], dark: WROUGHT_IRON[2], rivet: '3f4348' };
paint('steel_brick_casing', (x, y) => boilerSide(x, y, IRON));
paint('steel_brick_casing_top', (x, y) => casing(x, y, IRON));
const machineCasing = (x, y) => {
  const edge = Math.min(x, y, 15 - x, 15 - y);
  return edge === 4 ? (x === 4 || y === 4 ? STEEL.dark : STEEL.light) : casing(x, y, STEEL);
};
paint('lv_machine_casing', machineCasing);
paint('lv_machine_hull', (x, y) => {
  const [across, down] = [Math.min(x, 15 - x), Math.min(y, 15 - y)];
  if (across + down < 4) return GEARS.red_steel[across + down === 3 ? 2 : x + y < 15 ? 0 : 1];
  const socket = Math.max(Math.abs(x - 7.5), Math.abs(y - 7.5));
  if (socket < 1) return SHEETS.tin[1];
  if (socket < 2) return RUBBER[1];
  if (socket < 3) return STEEL.rivet;
  return machineCasing(x, y);
});
// Fios torcidos, na diagonal. O cabo e borracha lisa, com um friso; a ponta mostra o estanho.
const twist = (colors) => (x, y) => colors[[0, 1, 1, 2][(x + y) % 4]];
paint('copper_wire', twist(COPPER));
paint('tin_wire', twist(SHEETS.tin));
paint('tin_cable', (x, y) => (x === 6 || y === 6 ? RUBBER[0] : x === 9 || y === 9 ? RUBBER[2] : RUBBER[1]));
paint('tin_cable_end', (x, y) => {
  const inside = x >= 7 && x <= 8 && y >= 7 && y <= 8;
  return inside ? SHEETS.tin[x + y === 14 ? 0 : 1] : RUBBER[2];
});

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
for (const [ore, colors] of Object.entries(VEIN_ORES)) {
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
sprite('lumber', [
  '', '', '', '            ww', '          wwmmn', '        wwmmmn', '      wwmmmn', '    wwmmmn', '  wwmmmn', ' wmmmn', ' nmn', '  n',
], WOOD);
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
// Baldes: o do jogo base nao pode ser copiado, entao o nosso e desenhado aqui.
const PAIL = [
  '', '', '    pppppppp', '   pllllllllp', '   plLLLLLLlp', '   pqllllllqp', '   pqqqqqqqqp', '    pqqqqqqp', '    pqqqqqqp', '    pqqqqqqp', '     pqqqqp', '     pqqqqp', '      pppp',
];
for (const [fluid, [light, base]] of Object.entries({ limewater: ['dfe8dd', 'b9c7b8'], creosote: ['7d5a2a', '4a2f0f'] })) {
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

console.log(`${recipes.length + heads.length} padroes desenhados em ${out}`);
