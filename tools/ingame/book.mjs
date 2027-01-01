// O livro de receitas, no jogo de verdade: abre com a tecla no mundo e sobre um item, busca, mostra
// como se faz e para que serve, segue de um ingrediente ao outro, volta e fecha. Grava imagens.
// Uso: node tools/ingame/book.mjs PASTA_DA_BUILD [--world NOME] [--language pt_br]
// PASTA_DA_BUILD e a que o native-build criou, com horizon-client, horizon-ctl e o mod.
import { join } from 'node:path';
import { play } from './harness.mjs';

/** A interface na janela dos testes, 1280 x 720 com escala 3. */
const [WIDTH, HEIGHT] = [427, 240];
/** O painel, e dentro dele a lista, as abas e as receitas, como em src/book.rs. */
const [LEFT, TOP] = [Math.floor((WIDTH - 392) / 2), 6];
const LIST = [LEFT + 7, TOP + 25];
const RIGHT = LEFT + 7 + 126 + 7;
const cell = (column, row = 0) => [LIST[0] + column * 18 + 9, LIST[1] + row * 18 + 9];
const USES = [RIGHT + 180, TOP + 32];

await play('book', (game, [x, y, z]) => {
  const { call, check, command, wait } = game;
  const picture = (what) => { wait(4); call(['screenshot', join(game.home, `book-${what}-${game.stamp}.png`)]); };
  const at = ([x, y], button) => { call(['click-at', x, y, ...(button ? [button] : [])]); wait(3); };
  const tap = (key) => { call(['key', key, 'tap']); wait(5); };
  const screen = () => call(['screen'], { allowError: true });
  const type = (text) => { call(['type', text], { allowError: true }); wait(3); };
  const clear = () => { for (let i = 0; i < 24; i += 1) call(['key', 'backspace', 'tap']); wait(3); };

  command('gamemode survival');
  command('clear @s');
  // A caixa de ajuda do jogo base cobre o canto da tela.
  call(['options-set', 'tutorialStep', 'none'], { allowError: true });
  const closed = screen();
  tap('r');
  const open = screen();
  check('a tecla R abre o livro no mundo', JSON.stringify(open) !== JSON.stringify(closed) && open.screen === 'mod', { antes: closed.screen, depois: open.screen });
  picture('help');
  for (const [name, text] of [['red-steel', 'molten weak red'], ['turbine', 'steam turbine'], ['circuit', 'basic electronic'], ['bender-circuit', 'steel plate'], ['piston', 'piston'], ['copper-ingot', 'copper ingot'], ['blast', 'electric blast'], ['coil', 'cupronickel coil'], ['maintenance', 'maintenance'], ['sapphire', 'sapphire ore'], ['nugget', 'aluminium nugget'], ['gallium', 'gallium dust'], ['cobalt', 'cobalt dust'], ['diode', 'diode'], ['realgar', 'realgar ore'], ['tin-ore', 'cassiterite ore'], ['phenol', 'phenol'], ['bakelite', 'bakelite plate'], ['good-circuit', 'good electronic circuit'], ['magnesium', 'magnesium dust'], ['silicon', 'silicon dust'], ['magnalium', 'magnalium ingot'], ['copper-cable', 'copper cable'], ['mv-turbine', 'medium voltage steam']]) {
    clear();
    type(text);
    at(cell(0));
    picture(name);
  }
  at(USES);
  picture('uses');
  call(['key', 'esc', 'tap']);
  wait(5);
  check('Escape fecha o livro e volta ao mundo', screen().screen !== 'mod', screen().screen);

  // Sobre um item do inventario.
  game.give(['frg:steel_plate', 3]);
  call(['open-inventory']);
  wait(5);
  picture('inventory');
  // O botao do meio nao mexe em nada na sobrevivencia: serve para levar o ponteiro ate o espaco.
  const plate = [Math.floor((WIDTH - 176) / 2) + 17, Math.floor((HEIGHT - 166) / 2) + 151];
  at(plate, 'middle');
  tap('u');
  check('U sobre um item do inventario abre o livro', screen().screen === 'mod', screen().screen);
  picture('plate-uses');
  tap('esc');
  call(['open-inventory'], { allowError: true });
  wait(5);
  at(plate, 'middle');
  tap('r');
  check('R tambem', screen().screen === 'mod', screen().screen);
  picture('plate-how');
  tap('esc');
  call(['open-inventory'], { allowError: true });
  wait(5);
  at([Math.floor((WIDTH + 176) / 2) - 32, Math.floor((HEIGHT - 166) / 2) - 9]);
  wait(5);
  check('o botao em cima do inventario tambem o abre', screen().screen === 'mod', screen().screen);
  tap('esc');
  const chest = [x, y, z - 2];
  command(`setblock ${chest.join(' ')} minecraft:chest`);
  command(`item replace block ${chest.join(' ')} container.0 with frg:brass_ingot`);
  wait(5);
  call(['interact', ...chest, 'up']);
  wait(5);
  const covered = screen();
  game.press([176, 166], [17, 27], 'middle');
  wait(3);
  tap('r');
  check('R sobre um item de um bau aberto abre o livro', screen().screen === 'mod', screen().screen);
  picture('chest');
  tap('esc');
  check('e Escape volta ao bau, ainda aberto', screen().screen === covered.screen && (screen().slots ?? []).some((slot) => slot.slot >= 300 && slot.item === 'frg:brass_ingot'), screen().screen);
  call(['close']);
  wait(3);
  check('e a chapa continua no bolso', game.owned('frg:steel_plate') === 3, game.owned('frg:steel_plate'));

  // As receitas do mod no livro da bancada, desde o comeco.
  const known = (command('recipe take @s frg:lv_machine_hull').chat ?? []).join(' ');
  check('o livro da bancada ja conhece as receitas do mod', !/could not|can.t|didn/i.test(known) && /1/.test(known), known);
}, { draws: true });
