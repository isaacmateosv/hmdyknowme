// Juega una partida en la app real, con WebKitWebDriver (Linux). Sin dependencias.
// Uso: xvfb-run -a node e2e/smoke.mjs target/release/cuanto-me-conoces
import { spawn } from 'node:child_process';
import { mkdtempSync, readFileSync, writeFileSync, existsSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import assert from 'node:assert/strict';

const binary = resolve(process.argv[2] ?? 'target/release/cuanto-me-conoces');
const shots = process.env.SHOTS;
const data = mkdtempSync(join(tmpdir(), 'cmc-e2e-'));
const PORT = 4577;
const driver = spawn('WebKitWebDriver', [`--port=${PORT}`], {
  env: { ...process.env, XDG_DATA_HOME: data, TAURI_AUTOMATION: 'true', TAURI_WEBVIEW_AUTOMATION: 'true' },
  stdio: 'inherit',
});
const sleep = ms => new Promise(r => setTimeout(r, ms));
async function wd(method, path, body) {
  const r = await fetch(`http://127.0.0.1:${PORT}${path}`, { method, body: body && JSON.stringify(body) });
  const { value } = await r.json();
  if (!r.ok) throw new Error(`${path}: ${value.error} ${value.message}`);
  return value;
}
let s;
const openApp = async () => {
  const { sessionId } = await wd('POST', '/session', {
    capabilities: { alwaysMatch: { 'webkitgtk:browserOptions': { binary, args: [] } } },
  });
  s = `/session/${sessionId}`;
  await until(() => js(`return document.querySelectorAll('#decks button').length`));
};
const js = (script, ...args) => wd('POST', `${s}/execute/sync`, { script, args });
const until = async (check, what = 'la condición') => {
  for (let i = 0; i < 100; i++) {
    if (await check().catch(() => false)) return;
    await sleep(100);
  }
  throw new Error(`no se cumplió ${what}`);
};
const seen = sel => js(`const e=document.querySelector(arguments[0]);return !!e&&e.getClientRects().length>0`, sel);
const text = sel => js(`return document.querySelector(arguments[0]).innerText`, sel);
async function click(sel) {
  await until(() => seen(sel), `ver ${sel}`);
  await js(`document.querySelector(arguments[0]).scrollIntoView({block:'center'})`, sel);
  const el = await wd('POST', `${s}/element`, { using: 'css selector', value: sel });
  await wd('POST', `${s}/element/${Object.values(el)[0]}/click`, {});
  await sleep(120);
}
async function type(sel, value) {
  const el = await wd('POST', `${s}/element`, { using: 'css selector', value: sel });
  await wd('POST', `${s}/element/${Object.values(el)[0]}/value`, { text: value });
  await sleep(120);
}
async function shot(name) {
  if (!shots) return;
  await sleep(700);
  writeFileSync(join(shots, `${name}.png`), Buffer.from(await wd('GET', `${s}/screenshot`), 'base64'));
}

try {
  await sleep(800);
  await openApp();
  await js(`window.bad=[];addEventListener('error',e=>bad.push(e.message));addEventListener('unhandledrejection',e=>bad.push(String(e.reason)));addEventListener('securitypolicyviolation',e=>bad.push('csp '+e.violatedDirective))`);
  for (const name of ['Ana', 'Luis', '<b>Sofi']) {
    await type('#pname', name);
    await click('#addf button');
  }
  await type('#pname', 'ana');
  await click('#addf button');
  assert.match(await text('#msg'), /Ya hay alguien/);
  await js(`document.getElementById('pname').value=''`);
  assert.equal(await js(`return document.querySelectorAll('#names button').length`), 3);
  assert.equal(await js(`return document.querySelectorAll('#names b').length`), 0, 'los nombres son texto');
  await shot('1-inicio');
  assert.ok(await js(`return document.querySelector('#decks svg').getBoundingClientRect().width<40`), 'caritas de los mazos a su tamaño');
  await js(`document.getElementById('decks').scrollIntoView({block:'center'})`);
  await shot('1b-mazos');
  for (const d of ['would', 'who', 'memories', 'heart', 'silly']) await click(`[data-d=${d}]`);
  await click('[data-g="3"]');
  await click('#start');

  await click('#play #menu');
  await click('#dbody [data-a=home]');
  await click('#own');
  await js(`document.getElementById('oq').value=arguments[0]`, '¿Uno?\n¿Dos?');
  await click('#ownf button');
  assert.equal(await js(`return document.querySelectorAll('#dbody li').length`), 2, 'pegar una lista');
  await click('#dclose');
  await click('#update');
  await until(async () => !(await js(`return document.getElementById('update').disabled`)), 'respuesta al buscar cartas');
  console.log('buscar cartas:', await text('#umsg'));
  await click('#resume');

  let rounds = 0, tales = 0;
  while (!(await seen('#end')) && rounds < 40) {
    await click('[data-a=open]');
    if (await seen('[data-truth]')) {
      tales++;
      await shot('2-anecdota');
      await click('[data-truth="0"]');
      await click('[data-a=reveal]');
      await type('#ttl', `Historia ${tales}`);
    } else await shot('3-carta');
    await click('.who button');
    if (await seen('#ttl')) assert.equal(await js(`return document.getElementById('ttl').value`), `Historia ${tales}`);
    if (!rounds) {
      await click('#play [data-lang=en]');
      assert.equal(await text('#menu'), 'Scores');
      await click('#play [data-lang=es]');
    }
    await click('#give');
    if (!rounds) {
      await shot('4-turno');
      await click('[data-a=undo]');
      await click('#give');
    }
    rounds++;
  }
  assert.ok(await seen('#end'), 'la partida termina');
  assert.match(await text('#wint'), /gana|Empate/);
  await shot('5-final');
  assert.deepEqual(await js('return bad'), []);

  // Cerrar y abrir: la partida sigue en disco
  await wd('DELETE', s);
  const file = join(data, 'io.github.isaacmateosv.cuantomeconoces', 'save.json');
  assert.ok(existsSync(file));
  assert.equal(JSON.parse(readFileSync(file)).game.log.length, rounds);
  await openApp();
  await click('#resume');
  assert.ok(await seen('#end'));
  console.log(`ok: ${rounds} cartas, ${tales} anécdotas`);
} finally {
  if (s) await wd('DELETE', s).catch(() => {});
  driver.kill();
}
