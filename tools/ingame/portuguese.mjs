// O jogo em portugues do Brasil: troca o idioma, abre a tela de cada aparelho e confere que o titulo
// e o texto do arquivo do mod, e que ele cabe. Grava imagens da montadora e do guia.
// Uso: node tools/ingame/portuguese.mjs PASTA_DA_BUILD [--world NOME]
// PASTA_DA_BUILD e a que o native-build criou, com horizon-client, horizon-ctl e o mod.
import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { play } from './harness.mjs';

const TEXTS = JSON.parse(readFileSync('mods/frg/assets/frg/lang/pt_br.json', 'utf8'));
const DEVICES = ['crucible', 'barrel', 'artisan_table', 'copper_anvil', 'red_steel_anvil', 'steam_boiler', 'steam_alloy_smelter', 'steam_compressor', 'steam_turbine', 'wiremill', 'bender', 'assembler', 'mixer', 'ore_washer', 'centrifuge', 'thermal_centrifuge', 'chemical_reactor', 'distillery', 'electrolyzer', 'forming_press', 'polarizer', 'mv_electrolyzer', 'mv_steam_turbine', 'electric_blast_furnace', 'lv_input_bus', 'steel_crate'];
const STICK = 'minecraft:stick';
const rest = (ms) => new Promise((resolve) => { setTimeout(resolve, ms); });

await play('portuguese', async (game, [x, y, z]) => {
  const { call, check, command, wait } = game;
  const picture = (what) => call(['screenshot', join(game.home, `portuguese-${what}-${game.stamp}.png`)]);
  const at = [x, y, z - 2];
  const { options } = call(['options-get', 'lang']);
  call(['options-set', 'lang', 'pt_br']);
  try {
    await rest(4_000);
    command('gamemode survival');
    call(['give', STICK, 1]);
    const wrong = [];
    for (const device of DEVICES) {
      command(`setblock ${at.join(' ')} frg:${device}`);
      wait(5);
      game.click(at, STICK);
      wait(5);
      const screen = JSON.stringify(call(['screen']));
      const title = TEXTS[`block.frg.${device}`] ?? '';
      if (!title || !screen.includes(title)) wrong.push([device, title, screen.slice(0, 120)]);
      if (device === 'assembler') {
        game.press([176, 166], [96, 61]);
        wait(5);
        picture('assembler');
      }
      if (device === 'electric_blast_furnace') picture('blast');
      if (device === 'ore_washer') {
        command(`item replace block ${at.join(' ')} container.0 with frg:crushed_hematite`);
        wait(5);
        picture('washer');
      }
      call(['close']);
      wait(3);
    }
    check(`as telas de ${DEVICES.length} aparelhos mostram o nome em portugues`, wrong.length === 0, wrong.slice(0, 4));
    call(['give', 'frg:copper_pickaxe', 1]);
    wait(60);
    picture('step');
    wait(120);
    call(['key', 'l', 'tap']);
    await rest(1_500);
    picture('guide');
    call(['close']);
    wait(5);
    // O livro de receitas: a busca aceita "aco" por "aço".
    call(['key', 'r', 'tap']);
    wait(5);
    picture('book-help');
    call(['type', 'aco vermelho fraco derr'], { allowError: true });
    wait(3);
    call(['click-at', 40, 40]);
    wait(4);
    picture('book');
    check('o livro abre em portugues', call(['screen']).screen === 'mod', call(['screen']).screen);
    call(['key', 'esc', 'tap']);
  } finally {
    call(['options-set', 'lang', options.lang.value]);
  }
}, { draws: true });
