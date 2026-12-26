// Monta em .runtime/minecraft os arquivos do Minecraft que o horizon-prepare exige.
// Le (sem alterar) o manifesto da versao na instalacao local do launcher oficial e baixa cada
// arquivo do endereco da Mojang que ele lista, conferindo o SHA-1. Nada disso entra no Git.
// Uso: node tools/fetch-minecraft.mjs [versao]
import { createHash } from 'node:crypto';
import { existsSync, mkdirSync, readFileSync, renameSync, writeFileSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';

const root = resolve(import.meta.dirname, '..');
const version = process.argv[2] ?? '26.4.1';
const mc = process.env.HORIZON_MINECRAFT_DIR ?? join(process.env.APPDATA, '.minecraft');
const out = join(root, '.runtime', 'minecraft');
const allowed = new Set(['piston-data.mojang.com', 'libraries.minecraft.net', 'piston-meta.mojang.com']);
const sha1 = (data) => createHash('sha1').update(data).digest('hex');

const source = join(mc, 'versions', version, `${version}.json`);
const text = readFileSync(source);
const manifest = JSON.parse(text);
const jobs = [];
const add = (url, hash, size, path) => jobs.push({ url, hash, size, path: join(out, path) });

add(manifest.downloads.client.url, manifest.downloads.client.sha1, manifest.downloads.client.size, 'client.jar');
add(manifest.downloads.server.url, manifest.downloads.server.sha1, manifest.downloads.server.size, 'server.jar');
const forWindows = (lib) => {
  if (!lib.rules) return true;
  let allow = false;
  for (const rule of lib.rules) if (!rule.os || rule.os.name === 'windows') allow = rule.action === 'allow';
  return allow;
};
for (const lib of manifest.libraries) {
  const a = lib.downloads?.artifact;
  if (a && forWindows(lib)) add(a.url, a.sha1, a.size, join('libraries', a.path));
}
add(manifest.assetIndex.url, manifest.assetIndex.sha1, manifest.assetIndex.size,
  join('assets', 'indexes', `${manifest.assetIndex.id}.json`));

mkdirSync(out, { recursive: true });
writeFileSync(join(out, `${version}.json`), text);
console.log(`manifesto ${version} sha1=${sha1(text)}; ${jobs.length} arquivos, ` +
  `${(jobs.reduce((n, j) => n + j.size, 0) / 1e6).toFixed(1)} MB`);

let done = 0, cached = 0;
async function run(job) {
  if (existsSync(job.path) && sha1(readFileSync(job.path)) === job.hash) { cached++; return; }
  const url = new URL(job.url);
  if (url.protocol !== 'https:' || !allowed.has(url.hostname)) throw new Error(`endereco recusado: ${job.url}`);
  const reply = await fetch(url, { redirect: 'error' });
  if (!reply.ok) throw new Error(`${reply.status} ${job.url}`);
  const data = Buffer.from(await reply.arrayBuffer());
  if (sha1(data) !== job.hash) throw new Error(`SHA-1 diferente: ${job.url}`);
  mkdirSync(dirname(job.path), { recursive: true });
  writeFileSync(`${job.path}.part`, data);
  renameSync(`${job.path}.part`, job.path);
  done++;
}
const queue = [...jobs];
await Promise.all(Array.from({ length: 6 }, async () => { while (queue.length) await run(queue.shift()); }));
console.log(`baixados=${done} ja_presentes=${cached} total=${jobs.length} em ${out}`);
