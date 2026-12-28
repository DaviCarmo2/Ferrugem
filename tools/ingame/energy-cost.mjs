// Mede no jogo de verdade quanto custam, por tick, linhas de turbina, fio e trefila: primeiro o
// mundo vazio, depois 100 linhas paradas e as mesmas 100 trabalhando. Nao desenha.
// Uso: node tools/ingame/energy-cost.mjs PASTA_DA_BUILD
// Para comparar numeros, rode com a maquina livre: outro programa pesado muda o resultado.
import { play } from './harness.mjs';

const ROWS = 5;
const FLOORS = 20;
const LINES = ROWS * FLOORS;
const TICKS = 600;

await play('energy-cost', (game, [x, y, z]) => {
  const { call, check, command, wait } = game;
  /** Milissegundos por tick, pelo proprio relatorio do jogo ao adiantar o relogio. */
  const cost = () => {
    game.sprint(TICKS);
    return Number(game.message(/([\d.]+) ms per tick/)?.[1]);
  };
  const read = (pos, path) => {
    command(`data get block ${pos.join(' ')} ${path}`);
    wait(2);
    return Number(game.message(/block data: (-?\d+)/)?.[1] ?? NaN);
  };
  command('gamerule spawn_mobs false');
  command('kill @e[type=!player]');
  cost();
  const empty = cost();

  // Um andar com ROWS linhas, repetido para cima com um bloco vazio entre andares.
  const [left, front] = [x + 1, z - 4];
  for (let row = 0; row < ROWS; row += 1) {
    const at = front + 2 * row;
    command(`setblock ${left} ${y} ${at} frg:steam_turbine[facing=east]`);
    command(`setblock ${left + 1} ${y} ${at} frg:copper_wire`);
    command(`setblock ${left + 2} ${y} ${at} frg:wiremill[facing=north]{Circuit:1}`);
  }
  for (let floor = 1; floor < FLOORS; floor += 1) {
    command(`clone ${left} ${y} ${front} ${left + 2} ${y} ${front + 2 * ROWS - 2} ${left} ${y + 2 * floor} ${front}`);
  }
  wait(20);
  const top = [left + 1, y + 2 * (FLOORS - 1), front + 2 * ROWS - 2];
  check('todas as linhas estao no lugar, com o fio ligado', /copper_wire/.test(game.block(top)) && /east\\?"?\s*[:=]\s*\\?"?true/.test(game.block(top)), game.block(top).slice(0, 120));
  cost();
  const idle = cost();

  for (let floor = 0; floor < FLOORS; floor += 1) {
    for (let row = 0; row < ROWS; row += 1) {
      const [up, at] = [y + 2 * floor, front + 2 * row];
      command(`data merge block ${left} ${up} ${at} {fluids:[{Fluid:"frg:steam",Amount:16000}]}`);
      command(`data merge block ${left + 2} ${up} ${at} {Energy:2048}`);
      command(`item replace block ${left + 2} ${up} ${at} container.0 with minecraft:copper_ingot 64`);
    }
  }
  const working = cost();
  const mill = [left + 2, y, front];
  check('as trefilas trabalharam durante a medida', read(mill, 'Items[{Slot:1b}].count') >= 2 * Math.floor(TICKS / 63) - 2, read(mill, 'Items[{Slot:1b}].count'));
  const each = (total) => Number(((total - empty) * 1000 / LINES).toFixed(1));
  console.log(JSON.stringify({ linhas: LINES, ticks: TICKS, vazio_ms: empty, paradas_ms: idle, trabalhando_ms: working, us_por_linha_parada: each(idle), us_por_linha_trabalhando: each(working) }));
  check('100 linhas trabalhando cabem em um decimo do tick', working - empty < 5, { vazio: empty, paradas: idle, trabalhando: working });
});
