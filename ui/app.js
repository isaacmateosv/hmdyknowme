import { t, has, list, setLang, getLang } from './i18n.js';
import { avatar, deckFace, verdictFace } from './faces.js';

const { invoke } = window.__TAURI__.core;
const $ = id => document.getElementById(id);
const esc = s => String(s).replace(/[&<>"']/g, c => `&#${c.charCodeAt()};`);

let V; // última vista que devolvió el núcleo en Rust
let screen = ''; // home, play o end
let queue = Promise.resolve();

/** Envía una acción al núcleo, en orden. Devuelve el código de error, o null. */
const act = (type, args = {}) => (queue = queue.then(async () => {
  try {
    V = await invoke('dispatch', { action: { type, ...args } });
    return null;
  } catch (error) {
    if (typeof error !== 'string') console.error(error);
    return error;
  }
}));
const problem = code => ({ duplicateName: t('dup'), tooManyPlayers: t('max') })[code] ?? '';

const deckName = id => t('decksInfo')[id].name;
const player = id => V.game.players[id];
const names = ids => list(ids.map(id => player(id).name));
const active = () => V.game.players.filter(p => !p.left);

function show(id, deck = 'me') {
  document.body.className = `d-${deck}`;
  document.querySelector('meta[name=theme-color]').content =
    getComputedStyle(document.body).getPropertyValue('--deck').trim();
  if (screen === id) return;
  screen = id;
  for (const m of ['home', 'play', 'end']) $(m).hidden = m !== id;
  scrollTo(0, 0);
}
const render = () => ({ home, play, end })[screen]();

function words() {
  setLang(V.lang);
  document.documentElement.lang = V.lang;
  document.title = t('title');
  for (const e of document.querySelectorAll('[data-t]')) if (has(e.dataset.t)) e.textContent = t(e.dataset.t);
  for (const e of document.querySelectorAll('[data-ph]')) {
    e.placeholder = t(e.dataset.ph);
    e.setAttribute('aria-label', t(e.dataset.ph));
  }
  for (const e of document.querySelectorAll('.lang')) {
    e.innerHTML = [['es', 'Español'], ['en', 'English']].map(([k, n]) =>
      `<button data-lang="${k}" lang="${k}" aria-label="${n}" aria-pressed="${V.lang === k}">${k.toUpperCase()}</button>`).join('');
  }
}
document.addEventListener('click', async e => {
  const lang = e.target.closest('[data-lang]')?.dataset.lang;
  if (!lang || lang === getLang()) return;
  await act('setLang', { lang });
  words();
  render();
  $(screen).querySelector(`[data-lang=${lang}]`).focus();
});

/* ---------- Inicio ---------- */

$('fan').innerHTML = ['me', 'would', 'tale', 'memories', 'heart']
  .map((d, i) => `<div class="d-${d} f${i}">${deckFace(d)}</div>`).join('');

function home() {
  show('home');
  $('resume').hidden = !V.game;
  $('album').hidden = !V.tales.length;
  $('names').innerHTML = V.names.map((n, i) =>
    `<button data-i="${i}" aria-label="${esc(t('remove', n))}">${avatar(i)}${esc(n)} <span aria-hidden="true">×</span></button>`).join('');
  const missing = 3 - V.names.length;
  $('msg').textContent = missing > 0 ? t('order') : t('nplayers', V.names.length);
  $('start').disabled = missing > 0;
  $('start').textContent = missing > 0 ? t('need', missing) : t('deal');
  $('decks').innerHTML = V.decks.map(d =>
    `<button class="d-${d.id}" data-d="${d.id}" aria-pressed="${d.enabled}">${deckFace(d.id)}<span>${deckName(d.id)}<small>${t('left', d.unseen || d.total, d.total)}</small></span></button>`).join('');
  $('goal').innerHTML = [3, 5, 10, 0].map(g =>
    `<button data-g="${g}" aria-pressed="${(V.goal ?? 0) === g}">${g || t('free')}</button>`).join('');
}

async function addName() {
  const error = await act('addName', { name: $('pname').value });
  if (error) return problem(error);
  $('pname').value = '';
  return '';
}
$('addf').onsubmit = async e => {
  e.preventDefault();
  const message = await addName();
  if (message) return ($('msg').textContent = message);
  home();
  $('pname').focus();
};
$('names').onclick = async e => {
  const b = e.target.closest('button');
  if (!b) return;
  await act('removeName', { index: +b.dataset.i });
  home();
};
$('decks').onclick = async e => {
  const deck = e.target.closest('button')?.dataset.d;
  if (!deck) return;
  await act('toggleDeck', { deck });
  home();
  $('decks').querySelector(`[data-d=${deck}]`).focus({ preventScroll: true });
};
$('update').onclick = async () => {
  $('update').disabled = true;
  $('umsg').textContent = t('updating');
  let message;
  try {
    // En la misma cola que las acciones, para no pisar una vista más reciente
    const done = await (queue = queue.then(() => invoke('update_cards')));
    V = done.view;
    message = done.added ? t('updated', done.added) : t('upToDate');
    home();
  } catch (error) {
    console.warn(error);
    queue = Promise.resolve();
    message = t('noUpdate');
  }
  $('umsg').textContent = message;
  $('update').disabled = false;
};
$('goal').onclick = async e => {
  const g = e.target.closest('button')?.dataset.g;
  if (!g) return;
  await act('setGoal', { goal: +g || null });
  home();
  $('goal').querySelector(`[data-g="${g}"]`).focus({ preventScroll: true });
};
$('start').onclick = async () => {
  if ($('pname').value.trim()) await addName(); // un nombre escrito y sin agregar también juega
  const go = async () => { await act('start'); play(); };
  if (V.game && V.game.phase.kind !== 'over' && V.game.rounds) confirmBox(t('restart'), t('restartNote'), t('restartGo'), go);
  else go();
};
$('resume').onclick = () => (V.game.phase.kind === 'over' ? end() : play());
$('own').onclick = () => ownBox();
$('album').onclick = () => albumBox();
$('how').onclick = () => open(`<h2>${t('how')}</h2><ol>${t('rules').map(r => `<li>${r}</li>`).join('')}</ol><p>${t('ruleTale')}</p>`);

/* ---------- Partida ---------- */

const notice = last => ({
  won: () => [t('gets', names(last.players), last.players.length > 1), last.players],
  nobody: () => [t('nobody'), []],
  fooled: () => [t('fooled', player(last.player).name), [last.player]],
})[last.kind]();

function play(fresh = false) {
  const G = V.game;
  if (G.phase.kind === 'over') return end();
  const asking = G.phase.kind === 'ask';
  const reader = player(G.reader);
  show('play', asking ? G.phase.deck : 'me');
  $('info').textContent = G.goal ? (G.lastLap ? t('lastLap') : t('goal', G.goal)) : t('played', G.rounds);
  $('pass').hidden = asking;
  $('ask').hidden = !asking;
  $('ask').classList.toggle('new', fresh);
  if (asking) return ask(G.phase, reader);

  let last = '';
  if (G.last) {
    const [text, who] = notice(G.last);
    last = `<div class="last" role="status">${who.slice(0, 2).map(avatar).join('')}<span>${esc(text)}</span>${G.canUndo ? `<button class="ln" data-a="undo">${t('undo')}</button>` : ''}</div>`;
  }
  const mini = active().map(p => `<span title="${esc(p.name)}">${avatar(p.id)}${p.points}</span>`).join('');
  $('pass').innerHTML = `${last}
    <div class="mid"><div class="big">${avatar(reader.id)}</div><h2>${esc(t('turn', reader.name))}</h2><p>${t('passNote')}</p></div>
    ${G.rounds ? `<div class="mini" aria-label="${t('score')}">${mini}</div>` : ''}
    <div class="foot"><button class="go" data-a="open">${t('see')}</button></div>`;
}

function ask({ deck, text, stage, selected, truth, title }, reader) {
  const head = `<header>${deckFace(deck)}${deckName(deck)}</header><h2>${esc(text)}</h2>`;
  const swap = `<button data-a="swap">${t('swap')}</button>`;
  const who = `<div class="who">${active().filter(p => p.id !== reader.id).map(p =>
    `<button data-p="${p.id}" aria-pressed="${selected.includes(p.id)}">${avatar(p.id)}<span>${esc(p.name)}</span><b>${p.points}</b></button>`).join('')}</div>
    <div class="foot"><button class="go" id="give" data-a="give"></button></div>`;
  $('ask').innerHTML = {
    question: () => `<article class="card">${head}<p>${t('decksInfo')[deck].tip}</p></article>
      <div class="top"><strong>${esc(t('who', reader.name))}</strong>${swap}</div>${who}`,
    choose: () => `<article class="card">${head}<p>${t('taleIntro')}</p></article>
      <div class="top"><strong>${t('secret')}</strong>${swap}</div>
      <div class="foot two"><button class="go" data-truth="1">${t('tTrue')}</button><button class="go" data-truth="0">${t('tFalse')}</button></div>`,
    telling: () => `<article class="card">${head}<ol>${t('steps').map(([a, b]) => `<li><strong>${a}</strong> ${b}</li>`).join('')}</ol></article>
      <button class="ln" data-a="back">${t('back')}</button><div class="foot"><button class="go" data-a="reveal">${t('reveal')}</button></div>`,
    reveal: () => `<article class="card rev">${verdictFace(truth)}<h2>${t(truth ? 'wasTrue' : 'wasFalse')}</h2><input id="ttl" maxlength="60" autocomplete="off" placeholder="${t('taleTitle')}" aria-label="${t('taleTitle')}" value="${esc(title)}"></article>
      <strong>${t(truth ? 'votedT' : 'votedF')}</strong>${who}`,
  }[stage]();
  if ($('give')) selection();
}

/** Refresca la selección sin redibujar, para no perder lo escrito en el título. */
function selection() {
  const { deck, selected } = V.game.phase;
  for (const b of $('ask').querySelectorAll('[data-p]')) b.setAttribute('aria-pressed', selected.includes(+b.dataset.p));
  $('give').classList.toggle('no', !selected.length);
  $('give').textContent = selected.length > 1 ? t('giveN', selected.length)
    : selected.length ? t('give1', player(selected[0]).name)
    : deck === 'tale' ? t('noneTale', player(V.game.reader).name) : t('none');
}

$('ask').oninput = e => { if (e.target.id === 'ttl') act('setTitle', { title: e.target.value }); };
$('play').onclick = async e => {
  const b = e.target.closest('button');
  if (!b) return;
  const { a, p, truth } = b.dataset;
  if (b.id === 'menu') return board();
  if (p) { await act('toggleWinner', { player: +p }); return selection(); }
  const step = truth ? ['choose', { truth: truth === '1' }] : {
    open: ['draw', {}, true], swap: ['draw', {}, true], back: ['choose', { truth: null }],
    reveal: ['reveal', {}, true], give: ['give'], undo: ['undo'],
  }[a];
  if (!step) return;
  const error = await act(step[0], step[1]);
  if (error) return; // p. ej. un doble toque
  V.game.phase.kind === 'over' ? end(true) : play(step[2]);
  scrollTo(0, 0);
};

/* ---------- Ventanas ---------- */

let onYes = null;
function open(html, close = 'close') {
  $('dbody').innerHTML = html;
  $('dclose').textContent = t(close);
  if (!$('dlg').open) $('dlg').showModal();
  $('dlg').scrollTop = 0;
}
$('dclose').onclick = () => $('dlg').close();
$('dlg').onclick = e => { if (e.target === $('dlg')) $('dlg').close(); };

function confirmBox(title, note, yes, then) {
  open(`<h2>${title}</h2><p>${note}</p><button class="go" data-a="yes">${yes}</button>`, 'cancel');
  onYes = then;
}
function ranking(box) {
  const { ranking: ids } = V.game;
  const top = Math.max(1, ...ids.map(id => player(id).points));
  box.innerHTML = ids.map(player).map(p =>
    `<button class="row" data-see="${p.id}">${avatar(p.id)}<span class="grow">${esc(p.name)}${p.left ? t('left2') : ''}${p.points ? `<span class="bar" data-w="${p.points / top * 100}"></span>` : ''}</span><b>${p.points}</b></button>`).join('');
  for (const bar of box.querySelectorAll('.bar')) bar.style.width = `${bar.dataset.w}%`;
}
function board() {
  open(`<h2>${t('score')}</h2><p>${t('scoreNote')}</p><div id="brank"></div>
    <form id="late"><input id="lname" maxlength="16" placeholder="${t('late')}" autocomplete="off" aria-label="${t('late')}"><button class="dk">${t('add')}</button></form><p id="lmsg" role="status"></p>
    <button class="ln" data-a="finish">${t('finish')}</button><button class="ln" data-a="home">${t('toHome')}</button>`);
  ranking($('brank'));
}
function see(id) {
  const p = player(id);
  const cards = p.cards.map(c =>
    `<li class="d-${c.deck}"><span>${esc(c.text)}<br><small>${esc(t('cardBy', player(c.reader).name))}</small></span></li>`).join('');
  open(`<h2>${esc(t('cardsOf', p.name))}</h2>${cards ? `<ul>${cards}</ul>` : `<p>${t('noCards')}</p>`}
    ${V.game.canLeave && !p.left ? `<button class="ln" data-leave="${id}">${esc(t('leaves', p.name))}</button>` : ''}`);
}
const kind = x => t(x.truth ? 'truth' : 'tale');
function albumBox(message = '') {
  open(`<h2>${t('albumT')}</h2><p>${t('albumNote')}</p><button class="dk" data-a="copy">${t('copy')}</button><p role="status">${message}</p>
    <ul>${V.tales.map(x => `<li><span><strong>${esc(x.title)}</strong><br><small>${esc(x.by)} · ${kind(x)}${x.favorite ? ` · ${t('night')}` : ''}</small></span><button class="ln" data-tale="${x.id}">${t('del')}</button></li>`).join('')}</ul>`);
}
async function copyAlbum() {
  const lines = V.tales.map(x => `• ${x.title} (${x.by}, ${kind(x).toLowerCase()})${x.favorite ? ` ★ ${t('night')}` : ''}`);
  try {
    await window.__TAURI__.clipboardManager.writeText(`${t('albumT')}\n\n${lines.join('\n')}`);
    albumBox(t('copied'));
  } catch {
    albumBox(t('noCopy'));
  }
}
function ownBox() {
  open(`<h2>${t('ownT')}</h2><p>${t('ownNote')}</p><form id="ownf"><textarea id="oq" rows="4" placeholder="${t('ownPh')}" aria-label="${t('ownAdd')}"></textarea><button class="dk">${t('ownAdd')}</button></form>
    <ul>${V.own.map(o => `<li><span>${esc(o.text)}</span><button class="ln" data-own="${o.id}">${t('del')}</button></li>`).join('')}</ul>`);
}

$('dbody').onclick = async e => {
  const b = e.target.closest('button');
  if (!b) return;
  const { a, see: id, leave, tale, own } = b.dataset;
  if (id) return see(+id);
  if (a === 'copy') return copyAlbum();
  if (a) $('dlg').close();
  if (a === 'yes') onYes();
  if (a === 'home') home();
  if (a === 'finish') { await act('finish'); end(true); }
  if (leave) { await act('leave', { player: +leave }); $('dlg').close(); play(); }
  if (tale) { await act('deleteTale', { tale: +tale }); home(); V.tales.length ? albumBox() : $('dlg').close(); }
  if (own) { await act('deleteOwn', { id: +own }); home(); ownBox(); }
};
$('dbody').onsubmit = async e => {
  e.preventDefault();
  if (e.target.id === 'ownf') {
    if (await act('addOwn', { text: $('oq').value })) return;
    home();
    ownBox();
    return $('oq').focus();
  }
  const error = await act('join', { name: $('lname').value });
  if (error) return ($('lmsg').textContent = problem(error));
  play();
  board();
};

/* ---------- Final ---------- */

function end(party = false) {
  const G = V.game;
  show('end');
  const top = G.winners.length ? G.winners : G.ranking;
  $('crown').innerHTML = top.slice(0, 4).map(avatar).join('');
  $('wint').textContent = !G.winners.length ? t('noWin')
    : G.winners.length === 1 ? t('wins', names(G.winners), t('cards', player(G.winners[0]).points))
    : t('tie', names(G.winners));
  $('undoEnd').hidden = !G.canUndo;
  ranking($('rank'));
  stories();
  $('bondbox').hidden = !G.bonds.length;
  $('bonds').innerHTML = G.bonds.map(b =>
    `<div class="row">${avatar(b.player)}<span>${t('bond', esc(player(b.player).name), esc(names(b.best)), t('cards', b.cards))}</span></div>`).join('');
  if (party && G.winners.length) confetti();
}
function stories() {
  const tonight = V.tales.filter(x => x.player !== null).reverse();
  $('talebox').hidden = !tonight.length;
  $('tales').innerHTML = tonight.map(x =>
    `<button data-k="${x.id}" aria-pressed="${x.favorite}">${avatar(x.player)}<span><strong>${esc(x.title)}</strong><br><small>${x.favorite ? t('night') : `${esc(x.by)} · ${kind(x)}`}</small></span></button>`).join('');
}
function confetti() {
  $('wint').focus({ preventScroll: true });
  const decks = ['me', 'would', 'who', 'memories', 'heart', 'silly', 'tale'];
  $('conf').replaceChildren(...Array.from({ length: 36 }, (_, i) => {
    const bit = document.createElement('i');
    bit.className = `d-${decks[i % 7]}`;
    bit.style.left = `${Math.random() * 100}%`;
    bit.style.animationDuration = `${2 + Math.random() * 2}s`;
    bit.style.animationDelay = `${Math.random() * .8}s`;
    bit.style.setProperty('--s', `${Math.random() * 1400 - 700}deg`);
    return bit;
  }));
  setTimeout(() => $('conf').replaceChildren(), 5200);
}
$('rank').onclick = e => { const b = e.target.closest('[data-see]'); if (b) see(+b.dataset.see); };
$('tales').onclick = async e => {
  const b = e.target.closest('button');
  if (!b) return;
  await act('toggleFavorite', { tale: +b.dataset.k });
  stories();
};
$('undoEnd').onclick = async () => { await act('undo'); play(); };
$('more').onclick = async () => { await act('keepPlaying'); play(); };
$('fresh').onclick = async () => { await act('newGame'); home(); };

V = await invoke('load');
words();
home();
