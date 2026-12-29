// O guia do mod na tela de conquistas, no jogo de verdade: abre com o mundo, cada passo se cumpre
// ao ter o item dele, e a arvore inteira aparece na tela. Grava imagens.
// Uso: node tools/ingame/guide.mjs PASTA_DA_BUILD [--world NOME]
// PASTA_DA_BUILD e a que o native-build criou, com horizon-client, horizon-ctl e o mod.
import { readFileSync, readdirSync } from 'node:fs';
import { join } from 'node:path';
import { play } from './harness.mjs';

const FOLDER = 'mods/frg/data/frg/advancement';
const STEPS = readdirSync(FOLDER).filter((file) => file.endsWith('.json')).map((file) => file.replace('.json', ''));
/** O primeiro item que cumpre um passo. */
const asked = (name) => [JSON.parse(readFileSync(join(FOLDER, `${name}.json`))).criteria.has.conditions.items[0].items].flat()[0];

await play('guide', async (game) => {
  const { call, check, command, wait } = game;
  const picture = (what) => call(['screenshot', join(game.home, `guide-${what}-${game.stamp}.png`)]);
  const has = (name) => {
    const said = (command(`execute if entity @s[advancements={frg:${name}=true}]`).chat ?? []).join(' ');
    return /passed/i.test(said) ? true : /failed/i.test(said) ? false : said;
  };

  command('gamemode survival');
  wait(5);
  const fresh = Object.fromEntries(['root', 'loose_rock', 'copper'].map((name) => [name, has(name)]));
  check('o guia abre com o mundo, e nenhum passo vem feito', fresh.root === true && fresh.loose_rock === false && fresh.copper === false, fresh);
  call(['give', asked('loose_rock'), 1]);
  wait(5);
  check('pegar uma pedra cumpre o primeiro passo', has('loose_rock') === true && has('knapping') === false, [has('loose_rock'), has('knapping')]);
  const rest = STEPS.filter((name) => name !== 'root');
  const wrong = [];
  for (const name of rest) {
    command('clear @s');
    call(['give', asked(name), 1]);
    wait(3);
    const done = has(name);
    if (done !== true) wrong.push([name, done]);
  }
  check('cada passo se cumpre com o item dele', wrong.length === 0, { passos: rest.length, errados: wrong });
  command('clear @s');
  wait(200);
  call(['key', 'l', 'tap']);
  // A tela para o tempo do jogo, entao a espera e no relogio.
  await new Promise((resolve) => { setTimeout(resolve, 1_500); });
  const screen = call(['screen']);
  picture('tree');
  check('a tela de conquistas abre', /advancement/i.test(JSON.stringify(screen)), Object.fromEntries(Object.entries(screen).filter(([, value]) => typeof value !== 'object')));
  call(['close']);
}, { draws: true });
