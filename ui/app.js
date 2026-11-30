'use strict';
const TAURI = window.__TAURI__;
const call = (cmd, args) => TAURI.core.invoke(cmd, args);
const $ = (s, el = document) => el.querySelector(s);
const $$ = (s, el = document) => [...el.querySelectorAll(s)];
const esc = s => String(s ?? '').replace(/[&<>"']/g, c => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[c]));
const dec = s => { const t = document.createElement('textarea'); t.innerHTML = s ?? ''; return t.value; }; // Nexus text holds HTML entities
const cssUrl = u => /^https:\/\/[^'"()\\\s]+$/.test(u || '') ? u : '';
const NEXUS = 'https://www.nexusmods.com/stateofdecay2/mods/';

// ---------------------------------------------------------------- icons (stroke, 24x24)
const ICONS = {
  layers: '<path d="M12 3l9 5-9 5-9-5z"/><path d="M3 13l9 5 9-5"/><path d="M3 17.5l9 5 9-5" opacity=".55"/>',
  compass: '<circle cx="12" cy="12" r="9"/><path d="M15.5 8.5l-2.2 4.8-4.8 2.2 2.2-4.8z"/>',
  sliders: '<path d="M4 7h9M17 7h3M4 12h3M11 12h9M4 17h11M19 17h1"/><circle cx="15" cy="7" r="2"/><circle cx="9" cy="12" r="2"/><circle cx="17" cy="17" r="2"/>',
  plus: '<path d="M12 5v14M5 12h14"/>',
  play: '<path d="M8 5.5v13l10.5-6.5z" fill="currentColor"/>',
  search: '<circle cx="11" cy="11" r="6.5"/><path d="M20 20l-4.2-4.2"/>',
  grip: '<circle cx="9" cy="6" r="1.2" fill="currentColor"/><circle cx="15" cy="6" r="1.2" fill="currentColor"/><circle cx="9" cy="12" r="1.2" fill="currentColor"/><circle cx="15" cy="12" r="1.2" fill="currentColor"/><circle cx="9" cy="18" r="1.2" fill="currentColor"/><circle cx="15" cy="18" r="1.2" fill="currentColor"/>',
  external: '<path d="M14 4h6v6M20 4l-9 9"/><path d="M18 14v5a1 1 0 0 1-1 1H5a1 1 0 0 1-1-1V7a1 1 0 0 1 1-1h5"/>',
  trash: '<path d="M4 7h16M10 11v6M14 11v6M9 7V4h6v3M6 7l1 13h10l1-13"/>',
  refresh: '<path d="M20 11a8 8 0 1 0-2.3 5.7"/><path d="M20 4v7h-7"/>',
  download: '<path d="M12 4v11M7 10l5 5 5-5M5 20h14"/>',
  up: '<path d="M6 15l6-6 6 6"/>',
  down: '<path d="M6 9l6 6 6-6"/>',
  x: '<path d="M6 6l12 12M18 6L6 18"/>',
  alert: '<path d="M12 4l9 16H3z"/><path d="M12 10v4M12 17v.5"/>',
  check: '<path d="M5 12.5l4.5 4.5L19 7.5"/>',
  user: '<circle cx="12" cy="8" r="4"/><path d="M4.5 20.5c1.5-4 4.4-6 7.5-6s6 2 7.5 6"/>',
  folder: '<path d="M3.5 7a1.5 1.5 0 0 1 1.5-1.5h4.5l2 2H19a1.5 1.5 0 0 1 1.5 1.5v8.5A1.5 1.5 0 0 1 19 19H5a1.5 1.5 0 0 1-1.5-1.5z"/>',
  pencil: '<path d="M4 20h4L19 9l-4-4L4 16z"/><path d="M13.5 6.5l4 4"/>',
  power: '<path d="M12 4v8"/><path d="M7 6.5a7 7 0 1 0 10 0"/>',
  type: '<path d="M5 20l7-15 7 15M8.3 14h7.4"/><path d="M11 3.5l2.5-1.5"/>',
};
const icon = (n, cls = '') => `<svg class="i ${cls}" viewBox="0 0 24 24" aria-hidden="true">${ICONS[n] || ''}</svg>`;
const fillIcons = (root = document) => $$('i[data-icon]', root).forEach(el => { el.outerHTML = icon(el.dataset.icon, el.className); });

// ---------------------------------------------------------------- i18n
const LANGS = {
  en: 'English', tr: 'Türkçe', de: 'Deutsch', fr: 'Français', es: 'Español', it: 'Italiano', 'pt-BR': 'Português (Brasil)',
  ru: 'Русский', pl: 'Polski', uk: 'Українська', cs: 'Čeština', nl: 'Nederlands', ja: '日本語', ko: '한국어', 'zh-CN': '简体中文', 'zh-TW': '繁體中文',
};
let EN = {}, DICT = {}, lang = 'en';

function systemLang() {
  for (const raw of navigator.languages?.length ? navigator.languages : [navigator.language || 'en']) {
    const l = raw.toLowerCase();
    if (l.startsWith('zh')) return /tw|hk|mo|hant/.test(l) ? 'zh-TW' : 'zh-CN';
    if (l.startsWith('pt')) return 'pt-BR';
    const base = l.split('-')[0];
    if (LANGS[base]) return base;
  }
  return 'en';
}

async function loadLang(pref) {
  const next = pref && pref !== 'auto' && LANGS[pref] ? pref : systemLang();
  if (!EN['app.name']) EN = await fetch('locales/en.json').then(r => r.json());
  DICT = next === 'en' ? EN : await fetch(`locales/${next}.json`).then(r => r.json()).catch(() => EN);
  lang = next;
  document.documentElement.lang = lang;
  $$('[data-i18n]').forEach(el => { el.textContent = t(el.dataset.i18n); });
  $$('[data-i18n-ph]').forEach(el => { el.placeholder = t(el.dataset.i18nPh); });
  $$('[data-i18n-title]').forEach(el => { el.title = t(el.dataset.i18nTitle); el.setAttribute('aria-label', el.title); });
}

function t(key, args) {
  let s = DICT[key] ?? EN[key] ?? key;
  if (args) s = s.replace(/\{(\w+)\}/g, (_, k) => args[k] ?? '');
  return s;
}
// backend messages: {code, args}; codes without a dot are errors
const msg = (m, prefix = 'err.') => m && m.code ? t(m.code.includes('.') ? m.code : prefix + m.code, m.args || {}) : String(m ?? '');
const num = n => n == null ? '–' : new Intl.NumberFormat(lang, { notation: 'compact' }).format(n);
const day = s => s ? new Date(s).toLocaleDateString(lang, { day: 'numeric', month: 'short', year: 'numeric' }) : '';
const ver = v => v ? (/^\d/.test(v) ? 'v' + v : v) : '';

// ---------------------------------------------------------------- theme
const darkMq = matchMedia('(prefers-color-scheme: dark)');
const applyTheme = pref => { document.documentElement.dataset.theme = pref === 'light' || pref === 'dark' ? pref : (darkMq.matches ? 'dark' : 'light'); };
darkMq.addEventListener('change', () => applyTheme(S?.settings.theme));

// ---------------------------------------------------------------- state
let S = null, sel = null, tab = 'mods', dtab = 'desc', loading = null, langPref = null;
const F = { q: '', status: 'all', cat: '' };
const D = { items: [], total: 0, installed: new Set(), loaded: false, busy: false };
const seenTasks = new Set();

function toast(text, kind = 'info', ms = 5000) {
  const el = document.createElement('div');
  el.className = 'toast ' + kind;
  el.innerHTML = icon(kind === 'bad' || kind === 'warn' ? 'alert' : 'check') + `<span>${esc(text)}</span>`;
  $('#toasts').append(el);
  if (ms) setTimeout(() => el.remove(), ms);
  return el;
}

async function load() {
  if (loading) return loading;
  loading = (async () => {
    try {
      S = await call('get_state');
      if (S.settings.lang !== langPref) {
        langPref = S.settings.lang;
        await loadLang(langPref);
      }
      applyTheme(S.settings.theme);
      render();
      if (S.notice) toast(msg(S.notice), 'warn', 15000); // one-time (sign-in expired, old API key removed)
    } catch (e) { toast(msg(e), 'bad'); }
    loading = null;
  })();
  return loading;
}

let reloadTimer;
const reloadSoon = () => { clearTimeout(reloadTimer); reloadTimer = setTimeout(load, 60); };

async function act(fn, okText) { // run a change, report it, refresh
  try {
    const r = await fn();
    if (okText) toast(okText, 'ok');
    if (r && r.backups) toast(t('toast.backups', { n: r.backups }), 'warn', 9000);
    return r;
  } catch (e) {
    toast(msg(e), 'bad', 10000);
    if (e && (e.code === 'not_found' || e.code === 'order_changed')) sel = null;
  } finally { await load(); }
}

async function ask({ title, body = '', input = null, ok = t('act.ok'), danger = false }) {
  const m = $('#modal');
  m.innerHTML = `<div class="dialog" role="dialog" aria-modal="true" aria-labelledby="dlg-t"><h3 id="dlg-t">${esc(title)}</h3>
    ${body ? `<p>${esc(body)}</p>` : ''}${input !== null ? `<input type="text" id="dlg-in" value="${esc(input)}" spellcheck="false">` : ''}
    <div class="actions"><button class="btn" data-r="0">${esc(t('act.cancel'))}</button><button class="btn ${danger ? 'danger' : 'primary'}" data-r="1">${esc(ok)}</button></div></div>`;
  m.hidden = false;
  const field = $('#dlg-in', m);
  (field || $('[data-r="1"]', m)).focus();
  field?.select();
  return new Promise(resolve => {
    const done = v => { m.hidden = true; m.innerHTML = ''; document.removeEventListener('keydown', key, true); resolve(v); };
    const key = e => {
      if (e.key === 'Escape') { e.preventDefault(); done(null); }
      if (e.key === 'Enter') { e.preventDefault(); done(field ? field.value : true); }
    };
    document.addEventListener('keydown', key, true);
    m.onclick = e => {
      const b = e.target.closest('[data-r]');
      if (b) done(b.dataset.r === '1' ? (field ? field.value : true) : null);
      else if (e.target === m) done(null);
    };
  });
}

// ---------------------------------------------------------------- helpers
const modById = id => S.mods.find(m => m.id === id);
const title = m => dec(m.info?.name || m.name);
const cat = m => m.info?.modCategory?.name || t('cat.none');
const owner = id => id.startsWith('ext:') ? t('conf.unmanaged', { name: id.slice(4) }) : (modById(id) ? title(modById(id)) : id);
const low = s => String(s || '').toLocaleLowerCase(lang);
const filtered = () => Boolean(F.q || F.cat || F.status !== 'all');
const profName = n => n === 'Default' ? t('profile.default') : n;

function visible(m) {
  if (F.q && !low(`${title(m)} ${m.name} ${dec(m.info?.author)}`).includes(F.q)) return false;
  if (F.cat && cat(m) !== F.cat) return false;
  return { all: true, on: m.enabled, off: !m.enabled, conflict: m.wins + m.loses > 0, update: m.update, warn: m.warnings.length > 0 }[F.status];
}

// ---------------------------------------------------------------- render
function render() {
  renderRail();
  renderToolbar();
  renderList();
  renderDetail();
  renderTasks();
  if (tab === 'settings' && !$('#settings').contains(document.activeElement)) renderSettings();
  if (tab === 'discover' && D.loaded) renderGrid();
}

function renderRail() {
  $('#nav-count').textContent = S.mods.length || '';
  $('#profile').innerHTML = S.profiles.map(p => `<option value="${esc(p)}"${p === S.active ? ' selected' : ''}>${esc(profName(p))}</option>`).join('');
  $('[data-act="profile-delete"]').disabled = S.profiles.length < 2;
  const u = S.settings.user;
  const av = cssUrl(u?.avatar);
  $('#account').innerHTML = `<span class="avatar"${av ? ` style="background-image:url('${av}')"` : ''}>${av ? '' : icon('user')}</span>
    <span><b>${esc(u?.name || (S.settings.connected ? 'Nexus Mods' : t('nexus.notSignedIn')))}</b>
    <small>${esc(u ? (u.premium ? t('nexus.premium') : t('nexus.free')) : 'Nexus Mods')}</small></span>`;
}

function renderToolbar() {
  const ms = S.mods;
  const counts = { all: ms.length, on: ms.filter(m => m.enabled).length, off: ms.filter(m => !m.enabled).length,
    conflict: ms.filter(m => m.wins + m.loses).length, update: ms.filter(m => m.update).length, warn: ms.filter(m => m.warnings.length).length };
  if (F.status !== 'all' && !counts[F.status]) F.status = 'all';
  $('#chips').innerHTML = ['all', 'on', 'off', 'conflict', 'update', 'warn'].filter(k => k === 'all' || counts[k]).map(k =>
    `<button class="chip" data-act="status" data-v="${k}" aria-pressed="${F.status === k}">${esc(t('filter.' + k))}<small>${counts[k]}</small></button>`).join('');
  const cats = {};
  ms.forEach(m => { cats[cat(m)] = (cats[cat(m)] || 0) + 1; });
  if (F.cat && !cats[F.cat]) F.cat = '';
  $('#cat').innerHTML = `<option value="">${esc(t('filter.allCats'))}</option>` + Object.keys(cats).sort((a, b) => a.localeCompare(b, lang))
    .map(c => `<option value="${esc(c)}"${F.cat === c ? ' selected' : ''}>${esc(c)} (${cats[c]})</option>`).join('');
}

function badges(m) {
  const b = [];
  if (m.loses) b.push(`<span class="pill warn" title="${esc(t('tip.loses', { n: m.loses }))}">${icon('alert')}${esc(t('badge.loses', { n: m.loses }))}</span>`);
  else if (m.wins) b.push(`<span class="pill" title="${esc(t('tip.wins', { n: m.wins }))}">${esc(t('badge.wins', { n: m.wins }))}</span>`);
  if (m.update) b.push(`<span class="pill ok">${icon('download')}${esc(t('badge.update', { v: m.info.version }))}</span>`);
  if (m.warnings.length) b.push(`<span class="pill warn" title="${esc(m.warnings.map(w => msg(w, 'warn.')).join('\n'))}">${icon('alert')}</span>`);
  return b.join('');
}

function rowHTML(m, drag) {
  const i = m.info || {}, name = title(m), th = cssUrl(i.thumbnailUrl || i.pictureUrl);
  const sub = [i.author && dec(i.author), ver(m.version), i.modCategory?.name].filter(Boolean).join(' · ') || m.source;
  return `<li class="row${m.enabled ? '' : ' off'}${sel === m.id ? ' sel' : ''}" data-id="${esc(m.id)}" tabindex="0" aria-label="${m.pos}. ${esc(name)}">
    <span class="grip${drag ? '' : ' disabled'}" title="${esc(t('list.hint'))}">${icon('grip')}</span>
    <span class="pos">${m.pos}</span>
    <span class="thumb">${th ? `<img src="${esc(th)}" alt="" loading="lazy">` : (m.paks.length ? 'PAK' : 'COOKED')}</span>
    <span class="meta"><span class="name">${esc(name)}</span><span class="sub">${esc(sub)}</span></span>
    <span class="badges">${badges(m)}</span>
    <label class="switch" title="${esc(t(m.enabled ? 'act.disable' : 'act.enable'))}"><input type="checkbox" role="switch" data-act="toggle" ${m.enabled ? 'checked' : ''} aria-label="${esc(name)}"><span></span></label>
  </li>`;
}

function renderList() {
  const shown = S.mods.filter(visible);
  $('#stats').textContent = S.mods.length ? t('list.stats', { total: S.mods.length, on: S.mods.filter(m => m.enabled).length, conflicts: S.conflicts.length }) : '';
  $('#filtered').textContent = filtered() && S.mods.length ? '· ' + t('list.filtered', { n: shown.length }) : '';
  $('#list').innerHTML = shown.map(m => rowHTML(m, !filtered())).join('');
  $('#empty').hidden = S.mods.length > 0;
  $('#hint').hidden = S.mods.length < 2;
  const u = S.unmanaged;
  const what = [u.paks.length && t('unmanaged.paks', { n: u.paks.length }), u.cooked && t('unmanaged.cooked', { n: u.cooked })].filter(Boolean).join(', ');
  let html = '';
  if (!S.settings.saved_ok) html += `<div class="banner bad">${icon('alert')}<span>${esc(t('banner.saved', { path: S.settings.saved_dir || '—' }))}</span><button class="btn" data-act="tab" data-v="settings">${esc(t('nav.settings'))}</button></div>`;
  if (what) html += `<div class="banner">${icon('alert')}<span>${esc(t('banner.unmanaged', { what }))}</span><button class="btn" data-act="import">${esc(t('act.import'))}</button></div>`;
  $('#banners').innerHTML = html;
}

function renderDetail() {
  const el = $('#detail'), m = sel && modById(sel);
  el.classList.toggle('open', Boolean(m));
  if (!m) {
    el.innerHTML = `<div class="placeholder">${icon('layers', 'big')}<h3>${esc(t('detail.pick'))}</h3><p>${esc(t('detail.pickBody'))}</p></div>`;
    return;
  }
  const i = m.info || {}, name = title(m), pic = cssUrl(i.pictureUrl);
  const mine = S.conflicts.filter(c => c.mods.includes(m.id));
  el.innerHTML = `
    <button class="icon-btn closer" data-act="close" title="${esc(t('act.close'))}" aria-label="${esc(t('act.close'))}">${icon('x')}</button>
    <div class="hero${pic ? '' : ' none'}"${pic ? ` style="background-image:url('${pic}')"` : ''}></div>
    <div class="dbody">
      <h2>${esc(name)}</h2>
      <div class="muted">${esc([i.author && t('detail.by', { author: dec(i.author) }), cat(m)].filter(Boolean).join(' · '))}</div>
      <div class="stats">
        <span>${esc(t('detail.installed'))}: <b>${esc(ver(m.version) || '?')}</b></span>
        ${i.version ? `<span>${esc(t('detail.onNexus'))}: <b class="${m.update ? 'ok-text' : ''}">${esc(ver(i.version))}</b></span>` : ''}
        ${i.endorsements != null ? `<span>♥ <b>${num(i.endorsements)}</b></span><span>${icon('download')} <b>${num(i.downloads)}</b></span><span>${esc(t('detail.updated', { date: day(i.updatedAt) }))}</span>` : ''}
        <span>${esc(t('detail.position', { pos: m.pos, total: S.mods.length }))}</span>
      </div>
      <div class="actions">
        <button class="btn" data-act="toggle-d">${icon('power')}${esc(t(m.enabled ? 'act.disable' : 'act.enable'))}</button>
        <button class="icon-btn" data-act="move" data-v="-1" title="${esc(t('act.moveUp'))}" aria-label="${esc(t('act.moveUp'))}" ${m.pos === 1 || filtered() ? 'disabled' : ''}>${icon('up')}</button>
        <button class="icon-btn" data-act="move" data-v="1" title="${esc(t('act.moveDown'))}" aria-label="${esc(t('act.moveDown'))}" ${m.pos === S.mods.length || filtered() ? 'disabled' : ''}>${icon('down')}</button>
        ${m.update && m.nexus_id ? `<button class="btn primary" data-act="download" data-v="${m.nexus_id}">${icon('download')}${esc(t('act.update'))}</button>` : ''}
        ${m.nexus_id ? `<button class="icon-btn" data-act="open-url" data-url="${NEXUS}${m.nexus_id}" title="${esc(t('act.openNexus'))}" aria-label="${esc(t('act.openNexus'))}">${icon('external')}</button>
          <button class="icon-btn" data-act="refresh-one" title="${esc(t('act.refresh'))}" aria-label="${esc(t('act.refresh'))}">${icon('refresh')}</button>` : ''}
        <button class="icon-btn" data-act="remove" title="${esc(t('act.remove'))}" aria-label="${esc(t('act.remove'))}">${icon('trash')}</button>
      </div>
      ${m.warnings.map(w => `<div class="note">${icon('alert')}<span>${esc(msg(w, 'warn.'))}</span></div>`).join('')}
      <div class="field">
        <label for="nlink">${esc(t('detail.nexusLink'))}</label>
        <div class="row2"><input id="nlink" type="text" value="${m.nexus_id ? NEXUS + m.nexus_id : ''}" placeholder="${NEXUS}…" spellcheck="false"><button class="btn" data-act="link">${esc(t('act.link'))}</button></div>
      </div>
      <div class="tabs" role="tablist">
        ${[['desc', t('tab.desc')], ['files', t('tab.files')], ['conf', t('tab.conflicts', { n: mine.length })]].map(([k, l]) =>
          `<button role="tab" data-act="dtab" data-v="${k}" aria-selected="${dtab === k}">${esc(l)}</button>`).join('')}
      </div>
      <div id="dtab">${dtabHTML(m, mine)}</div>
    </div>`;
  if (dtab === 'files') loadFiles(m.id);
}

function dtabHTML(m, mine) {
  if (dtab === 'desc') {
    if (!m.nexus_id) return `<p class="muted">${esc(t('desc.unlinked'))}</p><p class="muted">${esc(t('desc.source', { file: m.source || '—' }))}</p>`;
    if (!m.info) return `<p class="muted">${esc(t('desc.loading'))}</p>`;
    return `${m.info.summary ? `<p class="summary">${esc(dec(m.info.summary))}</p>` : ''}<div class="desc">${bb(m.info.description)}</div>`;
  }
  if (dtab === 'conf') {
    if (!mine.length) return `<p class="muted">${esc(t('conf.none'))}</p>`;
    return `<p class="muted">${esc(t('conf.help'))}</p><ul class="conf">${mine.map(c => `<li class="${c.winner === m.id ? 'win' : ''}">
      <code>${esc(c.asset)}</code><span>${c.winner === m.id ? esc(t('conf.thisWins')) : esc(t('conf.winner', { name: owner(c.winner) }))}</span>
      <small>${esc(t('conf.others', { names: c.mods.filter(x => x !== m.id).map(owner).join(', ') }))}</small></li>`).join('')}</ul>`;
  }
  return `<p class="muted">${esc(t('files.loading'))}</p>`;
}

async function loadFiles(id) {
  try {
    const f = await call('mod_files', { id });
    if (sel !== id || dtab !== 'files') return;
    const box = (name, on, extra = '') => `<label class="frow"><input type="checkbox" data-act="file" data-name="${esc(name)}" ${on ? 'checked' : ''}><span>${esc(name)}</span>${extra}</label>`;
    $('#dtab').innerHTML =
      (f.paks.length ? `<h4>${esc(t('files.paks'))}</h4>` + f.paks.map(p => box(p.name, p.enabled, `<small class="muted">→ ${esc(p.deployed_as)}</small>`) +
        (p.error ? `<div class="note">${icon('alert')}<span>${esc(t('files.error', { detail: p.error }))}</span></div>`
          : `<details><summary>${esc(t('files.contains', { n: p.files.length }))}</summary><ul class="flist">${p.files.map(x => `<li>${esc(x)}</li>`).join('')}</ul></details>`)).join('') : '') +
      (f.cooked.length ? `<h4>${esc(t('files.cooked', { n: f.cooked.length }))}</h4>` + f.cooked.map(c => box(c.name, c.enabled)).join('') : '') +
      (f.skipped.length ? `<h4>${esc(t('files.skipped'))}</h4><ul class="flist">${f.skipped.map(x => `<li>${esc(x)}</li>`).join('')}</ul>` : '');
  } catch (e) { toast(msg(e), 'bad'); }
}

function bb(src) { // Nexus description: HTML-escaped BBCode with <br>. Only whitelisted tags are produced.
  let s = String(src || '').replace(/<br\s*\/?>/gi, '\n').replace(/<[^>]*>/g, '').replace(/</g, '&lt;').replace(/>/g, '&gt;');
  const clean = u => u.trim().replace(/^(&quot;|["'])|(&quot;|["'])$/g, '');
  const safe = u => /^https?:\/\/[^\s"'<>]+$/i.test(u) ? u : null;
  const link = (u, txt) => safe(clean(u)) ? `<a href="${clean(u)}">${txt}</a>` : txt;
  for (let n = 0; n < 3; n++) {
    s = s.replace(/\[(b|i|u|s)\]([\s\S]*?)\[\/\1\]/gi, '<$1>$2</$1>')
      .replace(/\[center\]([\s\S]*?)\[\/center\]/gi, '<div class="c">$1</div>')
      .replace(/\[quote(?:=[^\]]*)?\]([\s\S]*?)\[\/quote\]/gi, '<blockquote>$1</blockquote>')
      .replace(/\[spoiler\]([\s\S]*?)\[\/spoiler\]/gi, '<details><summary>Spoiler</summary>$1</details>')
      .replace(/\[heading\]([\s\S]*?)\[\/heading\]/gi, '<h4>$1</h4>');
  }
  return s.replace(/\[code\]([\s\S]*?)\[\/code\]/gi, '<code>$1</code>')
    .replace(/\[url=([^\]]+)\]([\s\S]*?)\[\/url\]/gi, (_, u, txt) => link(u, txt))
    .replace(/\[url\]([\s\S]*?)\[\/url\]/gi, (_, u) => link(u, u))
    .replace(/\[img(?:=[^\]]*)?\]([\s\S]*?)\[\/img\]/gi, (_, u) => safe(clean(u)) ? `<img src="${clean(u)}" alt="" loading="lazy">` : '')
    .replace(/\[youtube\]([\w-]+)\[\/youtube\]/gi, (_, id) => link('https://www.youtube.com/watch?v=' + id, '▶ YouTube'))
    .replace(/\[list(?:=\w+)?\]/gi, '<ul>').replace(/\[\/list\]/gi, '</ul>').replace(/\[\*\]/g, '<li>')
    .replace(/\[line\]/gi, '<hr>')
    .replace(/\[\/?[a-z]+(?:=[^\]]*)?\]/gi, '')
    .replace(/\n/g, '<br>');
}

function renderTasks() {
  $('#tasks').innerHTML = S.tasks.filter(x => x.state === 'running').map(x =>
    `<div class="task">${esc(msg(x.label))}<div class="bar${x.progress ? '' : ' indet'}"><span style="width:${x.progress}%"></span></div></div>`).join('');
  for (const x of S.tasks) {
    if (x.state !== 'running' && !seenTasks.has(x.id)) {
      seenTasks.add(x.id);
      toast(x.state === 'done' ? msg(x.label) : msg(x.error), x.state === 'done' ? 'ok' : 'bad', 9000);
    }
  }
}

function renderSettings() {
  const s = S.settings, u = s.user, av = cssUrl(u?.avatar);
  const opt = (v, label, cur) => `<option value="${v}"${v === cur ? ' selected' : ''}>${esc(label)}</option>`;
  $('#settings').innerHTML = `
  <section class="panel"><h3>${esc(t('set.appearance'))}</h3>
    <div class="field"><label for="s-lang">${esc(t('set.language'))}</label>
      <select id="s-lang" data-act="lang">${opt('auto', t('set.langAuto', { lang: LANGS[systemLang()] }), s.lang)}${Object.entries(LANGS).map(([k, v]) => opt(k, v, s.lang)).join('')}</select></div>
    <div class="field"><label>${esc(t('set.theme'))}</label>
      <div class="seg" role="group">${['system', 'light', 'dark'].map(k => `<button data-act="theme" data-v="${k}" aria-pressed="${s.theme === k}">${esc(t('theme.' + k))}</button>`).join('')}</div></div>
  </section>
  <section class="panel"><h3>${esc(t('set.nexus'))}</h3>
    ${s.connected ? `<div class="user"><span class="avatar"${av ? ` style="background-image:url('${av}')"` : ''}>${av ? '' : icon('user')}</span>
        <div><b>${esc(t('nexus.signedInAs', { name: u?.name || 'Nexus Mods' }))}</b><div class="muted">${esc(u ? (u.premium ? t('nexus.premium') : t('nexus.free')) : '')}</div></div>
        <div class="grow"></div><button class="btn" data-act="logout">${esc(t('act.signOut'))}</button></div>
        <p class="muted">${esc(t('nexus.stored', { where: t('store.' + s.key_store) }))} <a href="${esc(s.manage_url)}">${esc(t('nexus.manage'))} ↗</a></p>`
      : s.login ? `<p class="muted">${esc(t('nexus.waiting'))}</p>
        <div class="actions"><button class="btn" data-act="login-cancel">${esc(t('act.cancel'))}</button></div>`
      : `<p class="muted">${esc(t('nexus.intro'))}</p>
        <div class="actions"><button class="btn primary" data-act="login" ${s.oauth_ready ? '' : 'disabled'}>${icon('user')}${esc(t('act.signIn'))}</button></div>
        <p class="muted">${esc(t(s.oauth_ready ? 'nexus.signInHint' : 'nexus.pending'))}</p>`}
    <label class="check"><input type="checkbox" data-act="nxm" ${s.nxm ? 'checked' : ''}><span>${esc(t('nexus.nxm'))}<br><small class="muted">${esc(t('nexus.nxmHint'))}</small></span></label>
    <div class="actions"><button class="btn" data-act="refresh-all">${icon('refresh')}${esc(t('nexus.refreshAll'))}</button></div>
  </section>
  <section class="panel"><h3>${esc(t('set.folders'))}</h3>
    <div class="field"><label for="s-saved">${esc(t('set.saved'))} · <span class="${s.saved_ok ? 'ok-text' : 'bad-text'}">${esc(t(s.saved_ok ? 'set.found' : 'set.notFound'))}</span></label>
      <div class="row2"><input id="s-saved" type="text" value="${esc(s.saved_dir)}" spellcheck="false"><button class="icon-btn" data-act="open-dir" data-v="saved" title="${esc(t('act.open'))}" aria-label="${esc(t('act.open'))}">${icon('folder')}</button></div>
      <span class="path-hint">${s.platform === 'windows'
        ? 'Steam / Epic: %LOCALAPPDATA%\\StateOfDecay2\\Saved<br>Microsoft Store: %LOCALAPPDATA%\\Packages\\Microsoft.Dayton_8wekyb3d8bbwe\\LocalCache\\Local\\StateOfDecay2\\Saved'
        : 'Steam (Proton): …/steamapps/compatdata/495420/pfx/drive_c/users/steamuser/AppData/Local/StateOfDecay2/Saved'}</span></div>
    <div class="field"><label for="s-game">${esc(t('set.game'))} · <span class="${s.game_ok ? 'ok-text' : 'muted'}">${esc(t(s.game_ok ? 'set.found' : 'set.notFound'))}</span></label>
      <div class="row2"><input id="s-game" type="text" value="${esc(s.game_dir)}" spellcheck="false"><button class="icon-btn" data-act="open-dir" data-v="game" title="${esc(t('act.open'))}" aria-label="${esc(t('act.open'))}">${icon('folder')}</button></div>
      <span class="muted">${esc(t('set.gameHint'))}</span></div>
    <button class="btn primary" data-act="save-paths">${esc(t('act.save'))}</button>
  </section>
  <section class="panel"><h3>${esc(t('set.fonts'))}</h3>
    <p class="muted">${esc(t('fonts.intro'))}</p>
    <div class="actions"><button class="btn" data-act="fonts" ${s.game_ok ? '' : 'disabled'}>${icon('type')}${esc(t('fonts.build'))}</button><span class="muted">${esc(t('fonts.hint'))}</span></div>
  </section>
  <section class="panel"><h3>${esc(t('set.maintenance'))}</h3>
    <div class="field"><div class="actions"><button class="btn" data-act="redeploy">${icon('refresh')}${esc(t('act.redeploy'))}</button><span class="muted">${esc(t('set.redeployHint'))}</span></div></div>
    <div class="field"><div class="actions"><button class="btn danger" data-act="purge">${icon('trash')}${esc(t('act.purge'))}</button><span class="muted">${esc(t('set.purgeHint'))}</span></div></div>
    <div class="actions">${['paks', 'cooked', 'library', 'backup'].map(d => `<button class="btn quiet" data-act="open-dir" data-v="${d}">${icon('folder')}${esc(t('dir.' + d))}</button>`).join('')}</div>
  </section>
  <section class="panel"><h3>${esc(t('set.about'))}</h3>
    <ul>${[1, 2, 3, 4, 5].map(n => `<li>${esc(t('about.' + n))}</li>`).join('')}</ul>
    <p class="muted" style="margin-top:14px">${esc(t('about.version', { v: S.version }))}</p>
  </section>`;
}

function setTab(next) {
  tab = next;
  $$('.nav [data-act="tab"]').forEach(b => (b.dataset.v === next ? b.setAttribute('aria-current', 'page') : b.removeAttribute('aria-current')));
  $('#v-mods').hidden = next !== 'mods';
  $('#v-discover').hidden = next !== 'discover';
  $('#v-settings').hidden = next !== 'settings';
  if (next === 'discover' && !D.loaded) discover();
  if (next === 'settings') renderSettings();
}

async function discover(more) {
  if (D.busy) return;
  D.busy = true;
  try {
    const r = await call('discover', { q: $('#dq').value.trim(), sort: $('#dsort').value, offset: more ? D.items.length : 0 });
    D.items = more ? D.items.concat(r.nodes) : r.nodes;
    D.total = r.totalCount;
    D.installed = new Set(r.installed);
    D.loaded = true;
    renderGrid();
  } catch (e) { $('#grid').innerHTML = `<p class="muted">${esc(msg(e))}</p>`; }
  D.busy = false;
}

function renderGrid() {
  $('#grid').innerHTML = D.items.map(n => `<article class="card">
      <div class="img" style="background-image:url('${cssUrl(n.thumbnailUrl || n.pictureUrl)}')"></div>
      <div class="cb">
        <h3>${esc(dec(n.name))}</h3>
        <div class="sub">${esc([dec(n.author), n.modCategory?.name, ver(n.version)].filter(Boolean).join(' · '))}</div>
        <p>${esc(dec(n.summary))}</p>
        <div class="stats"><span>♥ <b>${num(n.endorsements)}</b></span><span>${icon('download')} <b>${num(n.downloads)}</b></span><span>${day(n.updatedAt)}</span></div>
        <div class="actions">${D.installed.has(n.modId) ? `<span class="pill ok">${icon('check')}${esc(t('disc.installed'))}</span>` : ''}
          <div class="grow"></div>
          <button class="icon-btn" data-act="open-url" data-url="${NEXUS}${n.modId}" title="${esc(t('act.openNexus'))}" aria-label="${esc(t('act.openNexus'))}">${icon('external')}</button>
          <button class="btn primary" data-act="download" data-v="${n.modId}">${icon('download')}${esc(t('act.download'))}</button></div>
      </div></article>`).join('') || `<p class="muted">${esc(t('disc.none'))}</p>`;
  $('#more').hidden = D.items.length >= D.total;
  $('#dcount').textContent = D.total ? t('disc.count', { n: num(D.total) }) : '';
}

function select(id) {
  if (sel !== id) dtab = 'desc';
  sel = id;
  renderList();
  renderDetail();
}

async function move(id, d, refocus) {
  const o = S.mods.map(m => m.id), i = o.indexOf(id), j = i + d;
  if (j < 0 || j >= o.length) return;
  [o[i], o[j]] = [o[j], o[i]];
  await act(() => call('set_order', { order: o }));
  if (refocus) $(`.row[data-id="${id}"]`)?.focus();
}

async function installPaths(paths) {
  if (!paths?.length) return;
  setTab('mods');
  const waiting = toast(t('toast.installing', { name: paths.map(p => p.split(/[\\/]/).pop()).join(', ') }), 'info', 0);
  try {
    const results = await call('install_paths', { paths });
    for (const r of results) {
      if (r.ok) {
        sel = r.ok.id;
        toast(t(r.ok.updated ? 'toast.updated' : 'toast.installed', { name: r.ok.name }), 'ok');
        r.ok.warnings.forEach(w => toast(msg(w, 'warn.'), 'warn', 12000));
        if (r.ok.backups) toast(t('toast.backups', { n: r.ok.backups }), 'warn', 9000);
      } else toast(`${r.name}: ${msg(r.err)}`, 'bad', 12000);
    }
  } catch (e) { toast(msg(e), 'bad'); }
  waiting.remove();
  await load();
}

async function download(nid) {
  try {
    const r = await call('download_mod', { nid: Number(nid) });
    if (r.opened) toast(t('toast.openedNexus'), 'info', 9000);
  } catch (e) { toast(msg(e), 'bad', 10000); }
  await load();
}

// ---------------------------------------------------------------- events
// Every link opens in the system browser, never inside the app (the backend also blocks any
// other navigation). True when the event was a link.
function openLink(e) {
  const link = e.target.closest('a[href]');
  if (!link || e.target.closest('[data-act]')) return false;
  e.preventDefault();
  if (/^https?:/i.test(link.getAttribute('href'))) call('open_url', { url: link.href }).catch(err => toast(msg(err), 'bad'));
  return true;
}
document.addEventListener('auxclick', e => { if (e.button === 1) openLink(e); }); // middle click

document.addEventListener('click', async e => {
  const a = e.target.closest('[data-act]');
  if (openLink(e)) return;
  if (!a) { const row = e.target.closest('.row'); if (row && !e.target.closest('.grip')) select(row.dataset.id); return; }
  const v = a.dataset.v, m = sel && modById(sel);
  switch (a.dataset.act) {
    case 'tab': setTab(v); break;
    case 'status': F.status = v; render(); break;
    case 'add': installPaths(await call('pick_files')); break;
    case 'launch': act(() => call('launch_game'), t('toast.launching')); break;
    case 'import': act(() => call('import_unmanaged'), t('toast.imported')); break;
    case 'close': sel = null; renderList(); renderDetail(); break;
    case 'dtab': dtab = v; renderDetail(); break;
    case 'toggle-d': act(() => call('toggle_mod', { id: m.id, enabled: !m.enabled })); break;
    case 'move': move(m.id, Number(v)); break;
    case 'download': download(v); break;
    case 'open-url': call('open_url', { url: a.dataset.url }).catch(err => toast(msg(err), 'bad')); break;
    case 'refresh-one': act(() => call('link_mod', { id: m.id, text: String(m.nexus_id) }), t('toast.refreshed')); break;
    case 'link': {
      const text = $('#nlink').value;
      act(() => call('link_mod', { id: m.id, text }), t(text.trim() ? 'toast.linked' : 'toast.unlinked'));
      break;
    }
    case 'remove':
      if (await ask({ title: t('act.remove'), body: t('confirm.remove', { name: title(m) }), ok: t('act.remove'), danger: true })) {
        const id = m.id;
        sel = null;
        act(() => call('remove_mod', { id }), t('toast.removed'));
      }
      break;
    case 'open-dir': call('open_dir', { which: v }).catch(err => toast(msg(err), 'bad')); break;
    case 'redeploy': act(() => call('redeploy'), t('toast.redeployed')); break;
    case 'fonts': act(() => call('build_font_patch')); break; // progress and result arrive as a task
    case 'purge':
      if (await ask({ title: t('act.purge'), body: t('confirm.purge'), ok: t('act.purge'), danger: true })) act(() => call('purge'), t('toast.purged'));
      break;
    case 'refresh-all': act(() => call('refresh_all'), t('toast.refreshed')); break;
    case 'save-paths': await act(() => call('update_settings', { patch: { saved_dir: $('#s-saved').value, game_dir: $('#s-game').value } }), t('toast.saved')); renderSettings(); break;
    case 'login': { // finished in the browser; the call returns when Nexus Mods sends the user back
      S.settings.login = true;
      renderSettings();
      try {
        const u = await call('nexus_login', { ok: t('oauth.pageOk'), fail: t('oauth.pageFail') });
        toast(u?.name ? t('toast.signedIn', { name: u.name }) : t('toast.signedInNoName'), 'ok');
      } catch (e) { if (e?.code !== 'login_cancelled') toast(msg(e), 'bad', 10000); }
      await load();
      renderSettings();
      break;
    }
    case 'login-cancel': call('nexus_login_cancel'); break;
    case 'logout':
      if (await ask({ title: t('act.signOut'), body: t('confirm.signOut'), ok: t('act.signOut'), danger: true })) {
        await act(() => call('nexus_logout'), t('toast.signedOut'));
        renderSettings();
      }
      break;
    case 'theme': await act(() => call('update_settings', { patch: { theme: v } })); renderSettings(); break;
    case 'more': discover(true); break;
    case 'profile-new': {
      const name = await ask({ title: t('profile.new'), body: t('profile.newPrompt'), input: '' });
      if (name !== null) act(() => call('profile_create', { name }));
      break;
    }
    case 'profile-rename': {
      const to = await ask({ title: t('act.rename'), body: t('profile.renamePrompt'), input: S.active });
      if (to !== null && to !== S.active) act(() => call('profile_rename', { from: S.active, to }));
      break;
    }
    case 'profile-delete':
      if (await ask({ title: t('act.delete'), body: t('profile.deleteConfirm', { name: profName(S.active) }), ok: t('act.delete'), danger: true })) act(() => call('profile_delete', { name: S.active }));
      break;
  }
});

document.addEventListener('change', async e => {
  const a = e.target.closest('[data-act]');
  if (e.target.id === 'profile') return act(() => call('profile_switch', { name: e.target.value }));
  if (e.target.id === 'cat') { F.cat = e.target.value; return render(); }
  if (!a) return;
  if (a.dataset.act === 'toggle') act(() => call('toggle_mod', { id: a.closest('.row').dataset.id, enabled: a.checked }));
  if (a.dataset.act === 'file') act(() => call('toggle_file', { id: sel, name: a.dataset.name, enabled: a.checked }));
  if (a.dataset.act === 'nxm') { await act(() => call('update_settings', { patch: { nxm: a.checked } }), t(a.checked ? 'toast.nxmOn' : 'toast.nxmOff')); renderSettings(); }
  if (a.dataset.act === 'lang') { await act(() => call('update_settings', { patch: { lang: a.value } })); renderSettings(); }
});

document.addEventListener('keydown', e => {
  const row = e.target.classList?.contains('row') ? e.target : null;
  if (!row) return;
  if (e.key === 'Enter' || e.key === ' ') { e.preventDefault(); select(row.dataset.id); }
  if (e.altKey && (e.key === 'ArrowUp' || e.key === 'ArrowDown') && !filtered()) { e.preventDefault(); move(row.dataset.id, e.key === 'ArrowUp' ? -1 : 1, true); }
});

$('#q').addEventListener('input', e => { F.q = low(e.target.value.trim()); renderList(); });
let dqTimer;
$('#dq').addEventListener('input', () => { clearTimeout(dqTimer); dqTimer = setTimeout(() => discover(), 450); });
$('#dsort').addEventListener('change', () => discover());

// Reorder by dragging the handle (pointer events; HTML5 drag & drop is taken by the window's file drop).
let drag = null;
const list = $('#list');
list.addEventListener('pointerdown', e => {
  const grip = e.target.closest('.grip');
  if (!grip || grip.classList.contains('disabled') || e.button !== 0) return;
  const row = grip.closest('.row');
  e.preventDefault();
  row.setPointerCapture(e.pointerId);
  row.classList.add('lifted');
  drag = { id: row.dataset.id, row, y: e.clientY, rows: $$('.row', list).filter(r => r !== row), target: null, after: false };
});
list.addEventListener('pointermove', e => {
  if (!drag) return;
  drag.row.style.transform = `translateY(${e.clientY - drag.y}px)`;
  let target = null, after = false;
  for (const r of drag.rows) {
    const b = r.getBoundingClientRect();
    if (e.clientY < b.top + b.height / 2) { target = r; after = false; break; }
    target = r; after = true;
  }
  drag.rows.forEach(r => r.classList.remove('drop-before', 'drop-after'));
  target?.classList.add(after ? 'drop-after' : 'drop-before');
  Object.assign(drag, { target, after });
  const col = $('#listcol').getBoundingClientRect();
  if (e.clientY < col.top + 40) $('#listcol').scrollBy(0, -12);
  if (e.clientY > col.bottom - 40) $('#listcol').scrollBy(0, 12);
});
const endDrag = commit => {
  if (!drag) return;
  const { id, target, after, row } = drag;
  drag.rows.forEach(r => r.classList.remove('drop-before', 'drop-after'));
  row.classList.remove('lifted');
  row.style.transform = '';
  drag = null;
  if (!commit || !target) return;
  const o = S.mods.map(m => m.id).filter(x => x !== id);
  o.splice(o.indexOf(target.dataset.id) + (after ? 1 : 0), 0, id);
  if (o.join() !== S.mods.map(m => m.id).join()) act(() => call('set_order', { order: o }));
};
list.addEventListener('pointerup', () => endDrag(true));
list.addEventListener('pointercancel', () => endDrag(false));

// files dropped on the window (Tauri gives real paths)
TAURI.webview.getCurrentWebview().onDragDropEvent(e => {
  const p = e.payload;
  $('#drop').hidden = !(p.type === 'enter' || p.type === 'over');
  if (p.type === 'drop') installPaths(p.paths);
});

TAURI.event.listen('changed', reloadSoon);
TAURI.event.listen('tasks', e => { if (S) { S.tasks = e.payload; renderTasks(); } });

fillIcons();
applyTheme('system');
load().then(() => setTab('mods'));
