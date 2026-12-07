// 稍後看 (v0.10): paste links, text, images or videos; Agora reads what it can itself (page text,
// subtitles, frames), one CLI model writes a key-point note, and the note is filed by category
// into your Obsidian vault (`稍後看/<分類>/`). This page is the inbox: add, read, mark as read.
import { $, $$, api, esc, rel, toast } from './util.js';
import { md } from './md.js';
import { S } from './state.js';

const view = () => $('#view');
const KIND = { web: '網頁', video: '影片', image: '圖片', video_file: '影片檔', text: '文字' };
const STATUS = { pending: '排隊中', working: '整理中…', failed: '失敗' };
let data = null;
let filter = 'unread';
let poll = null;

function obsidianLink(vault, notePath) {
  const sep = vault.includes('\\') ? '\\' : '/';
  const full = `${vault.replace(/[\\/]+$/, '')}${sep}${notePath.split('/').join(sep)}`;
  return `obsidian://open?path=${encodeURIComponent(full)}`;
}

function sourceHtml(i) {
  if (/^https?:\/\//.test(i.source)) return `<a href="${esc(i.source)}" target="_blank" rel="noopener noreferrer">${esc(i.source.length > 70 ? `${i.source.slice(0, 70)}…` : i.source)}</a>`;
  return esc(i.source.length > 70 ? `${i.source.slice(0, 70)}…` : i.source);
}

function itemHtml(i) {
  const busy = i.status === 'pending' || i.status === 'working';
  const state = STATUS[i.status] ? `<span class="ib-state ib-${esc(i.status)}">${STATUS[i.status]}</span>` : '';
  const actions = [];
  if (i.status === 'done') {
    actions.push(`<button class="btn small${i.read ? ' quiet' : ' primary'}" type="button" data-ib-read="${esc(i.id)}" data-read="${i.read ? '0' : '1'}">${i.read ? '改回未看' : '看完了 ✓'}</button>`);
    if (i.note_path && S.whoami?.local) actions.push(`<a class="btn small" href="${esc(obsidianLink(data.vault, i.note_path))}">在 Obsidian 開啟 ↗</a>`);
  }
  // Only the title could be read: worth another go once the cause (yt-dlp, 語音轉文字) is fixed.
  if (i.status === 'done' && i.kind === 'video' && (i.basis || '').startsWith('只有')) actions.push(`<button class="btn small" type="button" data-ib-retry="${esc(i.id)}">重新整理</button>`);
  if (i.status === 'failed') actions.push(`<button class="btn small primary" type="button" data-ib-retry="${esc(i.id)}">重試</button>`);
  if (!busy) actions.push(`<button class="btn small quiet" type="button" data-ib-remove="${esc(i.id)}" title="只從這個清單移除；Obsidian 裡的筆記會保留">移除</button>`);
  const body = i.status === 'done'
    ? `<details class="ib-body"${i.read ? '' : ' open'}><summary>重點</summary><div class="md">${md(i.summary || '')}</div></details>`
    : i.status === 'failed' ? `<p class="err">${esc(i.error || '整理失敗')}</p>`
    : `<p class="muted">Agora 正在讀內容、整理重點，完成後會自動出現。${i.kind === 'video' ? '沒有字幕的影片要先聽過一遍，會比較久。' : ''}</p>`;
  return `<article class="ib-item${i.read ? ' is-read' : ''}" data-ib="${esc(i.id)}">
    <p class="ib-meta"><span class="chip">${esc(KIND[i.kind] || i.kind)}</span>${i.category ? `<span class="ib-cat">${esc(i.category)}</span>` : ''}<span class="muted">${esc(rel(i.created_at))}</span>${state}</p>
    <h3>${esc(i.title)}</h3>
    ${i.attachment ? `<img class="ib-thumb" src="/api/inbox/${encodeURIComponent(i.id)}/attachment" alt="" loading="lazy">` : ''}
    <p class="ib-source">來源：${sourceHtml(i)}${i.basis ? ` · 整理時看到的：${esc(i.basis)}` : ''}</p>
    ${body}
    ${i.tags?.length ? `<p class="ib-tags">${i.tags.map((t) => `<span>#${esc(t)}</span>`).join('')}</p>` : ''}
    <div class="toolbar">${actions.join('')}</div>
  </article>`;
}

function listHtml() {
  const items = data.items;
  const cats = [...new Set(items.filter((i) => i.category).map((i) => i.category))].sort();
  const shown = items.filter((i) => {
    if (filter === 'unread') return !(i.status === 'done' && i.read);
    if (filter === 'all') return true;
    return i.category === filter;
  });
  const chip = (id, label, n) => `<button type="button" data-ib-filter="${esc(id)}" class="${filter === id ? 'on' : ''}" aria-pressed="${filter === id}">${esc(label)}${n != null ? `（${n}）` : ''}</button>`;
  const unreadCount = items.filter((i) => !(i.status === 'done' && i.read)).length;
  return `<div class="seg ib-filter" role="group" aria-label="篩選">${chip('unread', '未看', unreadCount)}${chip('all', '全部', items.length)}${cats.map((c) => chip(c, c, items.filter((i) => i.category === c).length)).join('')}</div>
    <div class="ib-list">${shown.length ? shown.map(itemHtml).join('') : `<p class="muted ib-empty">${filter === 'unread' ? '都看完了。貼上新的東西，或切到「全部」回顧。' : '這裡還沒有東西。'}</p>`}</div>`;
}

function paint() {
  const box = $('#ibListBox');
  if (box) box.innerHTML = listHtml();
  const count = $('#ibCount');
  if (count) count.textContent = data.unread ? `未看 ${data.unread} 則` : '都看完了';
  const busy = data.items.some((i) => i.status === 'pending' || i.status === 'working');
  if (busy && !poll) poll = window.setInterval(refresh, 3000);
  if (!busy && poll) { window.clearInterval(poll); poll = null; }
}

async function refresh() {
  if (!location.hash.startsWith('#/inbox')) { if (poll) window.clearInterval(poll); poll = null; return; }
  try {
    const open = new Set($$('.ib-body[open]').map((d) => d.closest('[data-ib]')?.dataset.ib));
    data = await api('/api/inbox');
    paint();
    $$('.ib-body').forEach((d) => { if (open.has(d.closest('[data-ib]')?.dataset.ib)) d.open = true; });
  } catch (e) { toast(e.message, true); }
}

async function uploadFile(file) {
  const res = await fetch('/api/inbox/upload', {
    method: 'POST',
    credentials: 'same-origin',
    headers: { 'Content-Type': 'application/octet-stream', 'X-File-Name': encodeURIComponent(file.name || 'pasted.png') },
    body: file,
  });
  let body = null;
  try { body = await res.json(); } catch { /* empty */ }
  if (!res.ok) throw new Error((body && body.error) || `${res.status} ${res.statusText}`);
}

async function addFiles(files) {
  const list = [...files].filter((f) => /^(image|video)\//.test(f.type) || /\.(png|jpe?g|gif|webp|mp4|mov|mkv|webm|avi|m4v)$/i.test(f.name));
  if (!list.length) { toast('只支援圖片和影片', true); return; }
  for (const f of list) {
    try { await uploadFile(f); toast(`已加入：${f.name || '貼上的圖片'}`); }
    catch (e) { toast(e.message, true); }
  }
  filter = 'unread';
  await refresh();
}

async function addText(text) {
  if (!text.trim()) { toast('先貼上網址或文字', true); return false; }
  try {
    const r = await api('/api/inbox', { method: 'POST', body: { text } });
    toast(`已加入 ${r.items.length} 則，整理好會自動出現`);
    filter = 'unread';
    await refresh();
    return true;
  } catch (e) { toast(e.message, true); return false; }
}

/** Phone share sheet (PWA share_target): `/?share_url=…&share_text=…` → added here once. */
export async function takeShared() {
  const q = new URLSearchParams(location.search);
  const parts = [q.get('share_title'), q.get('share_text'), q.get('share_url')].filter(Boolean);
  if (!parts.length) return false;
  history.replaceState(null, '', `${location.pathname}#/inbox`);
  await addText(parts.join(' '));
  return true;
}

export async function renderInbox() {
  view().innerHTML = `<section class="inbox" aria-labelledby="ibTitle">
    <div class="block-head"><span class="index">Later</span><h1 id="ibTitle">稍後看</h1><span class="aside" id="ibCount"></span></div>
    <p class="lede ib-lede">貼上網址、圖片或影片，Agora 會整理成重點筆記，自動分類存進 Obsidian，之後隨時回來看。</p>
    <div class="ib-drop" id="ibDrop">
      <label class="sr" for="ibText">貼上網址或文字</label>
      <textarea id="ibText" rows="3" placeholder="貼上網址（一次可以好幾個）或一段文字。也可以直接 Ctrl+V 貼圖片，或把圖片、影片拖進這裡。"></textarea>
      <div class="toolbar"><button class="btn primary" type="button" id="ibAdd">整理 ↗</button><label class="btn quiet ib-file">選圖片或影片<input type="file" id="ibFile" accept="image/*,video/*" multiple hidden></label><span class="hint" id="ibTools"></span></div>
    </div>
    <div id="ibListBox"><p class="muted">載入中…</p></div>
    <details class="ib-vault" id="ibSpeech" hidden><summary>語音轉文字（沒有字幕的影片）</summary><div id="ibSpeechBody"></div></details>
    <details class="ib-vault" id="ibVault"><summary>Obsidian 筆記庫</summary><div id="ibVaultBody"></div></details>
  </section>`;
  try { data = await api('/api/inbox'); }
  catch (e) { $('#ibListBox').innerHTML = `<p class="err">${esc(e.message)}</p>`; return; }
  paint();
  const t = data.tools;
  $('#ibTools').textContent = [t.yt_dlp ? '' : '沒有 yt-dlp：影片只能讀標題與簡介', t.ffmpeg ? '' : '沒有 ffmpeg：不能整理影片檔'].filter(Boolean).join('；');
  $('#ibVaultBody').innerHTML = `<p class="muted">筆記寫在 <code>${esc(data.vault)}</code> 的 <code>稍後看/</code> 資料夾：每個分類一個資料夾，<code>稍後看/首頁.md</code> 列出未看的與全部分類。用 Obsidian 選「開啟資料夾作為 vault」打開這個資料夾就能看。</p>
    ${S.whoami?.local ? `<label class="field"><span>換一個筆記庫（例如你已經有的 Obsidian vault；只會寫在裡面的「稍後看」資料夾）</span><input type="text" id="ibVaultPath" value="${esc(data.vault)}" spellcheck="false"></label><div class="toolbar"><button class="btn small" type="button" id="ibVaultSave">儲存</button></div>` : ''}`;
  paintSpeech();
  bind();
}

/** Which Python listens to videos without subtitles. Set on the computer only: it names a program. */
function paintSpeech() {
  if (!S.whoami?.local) return;
  const py = data.tools.whisper_python;
  $('#ibSpeech').hidden = false;
  $('#ibSpeechBody').innerHTML = `<p class="muted">${py ? '已開啟。' : '還沒設定，沒有字幕的影片只會有標題和簡介。'}聲音在這台電腦上轉成文字，不花額度，轉完就刪掉音檔。需要裝好 <code>faster-whisper</code> 並下載過模型的 Python。</p>
    <label class="field"><span>python.exe 的完整路徑（留空就關閉）</span><input type="text" id="ibSpeechPath" value="${esc(py || '')}" placeholder="D:\\Whisper\\.venv\\Scripts\\python.exe" spellcheck="false"></label><div class="toolbar"><button class="btn small" type="button" id="ibSpeechSave">檢查並儲存</button></div>`;
  $('#ibSpeechSave').onclick = async (e) => {
    e.target.disabled = true;
    try {
      const r = await api('/api/inbox/whisper', { method: 'POST', body: { path: $('#ibSpeechPath').value } });
      data.tools.whisper_python = r.whisper_python;
      toast(r.whisper_python ? '語音轉文字已開啟' : '語音轉文字已關閉');
      paintSpeech();
    } catch (err) { toast(err.message, true); e.target.disabled = false; }
  };
}

function bind() {
  const text = $('#ibText');
  $('#ibAdd').onclick = async () => { if (await addText(text.value)) text.value = ''; };
  text.addEventListener('keydown', async (e) => { if (e.key === 'Enter' && (e.ctrlKey || e.metaKey)) { e.preventDefault(); if (await addText(text.value)) text.value = ''; } });
  $('#ibFile').onchange = (e) => { addFiles(e.target.files); e.target.value = ''; };
  const drop = $('#ibDrop');
  drop.addEventListener('dragover', (e) => { e.preventDefault(); drop.classList.add('drag'); });
  drop.addEventListener('dragleave', () => drop.classList.remove('drag'));
  drop.addEventListener('drop', (e) => {
    e.preventDefault();
    drop.classList.remove('drag');
    if (e.dataTransfer.files.length) addFiles(e.dataTransfer.files);
    else { const s = e.dataTransfer.getData('text/uri-list') || e.dataTransfer.getData('text/plain'); if (s) addText(s); }
  });
  // Ctrl+V of an image anywhere on the page (a text paste goes into the box as usual).
  view().onpaste = (e) => {
    const files = [...(e.clipboardData?.files || [])];
    if (files.length) { e.preventDefault(); addFiles(files); }
  };
  $('#ibListBox').onclick = async (e) => {
    const f = e.target.closest('[data-ib-filter]');
    if (f) { filter = f.dataset.ibFilter; paint(); return; }
    const rd = e.target.closest('[data-ib-read]');
    if (rd) {
      try { await api(`/api/inbox/${encodeURIComponent(rd.dataset.ibRead)}`, { method: 'POST', body: { read: rd.dataset.read === '1' } }); await refresh(); }
      catch (err) { toast(err.message, true); }
      return;
    }
    const rt = e.target.closest('[data-ib-retry]');
    if (rt) {
      try { await api(`/api/inbox/${encodeURIComponent(rt.dataset.ibRetry)}/retry`, { method: 'POST', body: {} }); await refresh(); }
      catch (err) { toast(err.message, true); }
      return;
    }
    const rm = e.target.closest('[data-ib-remove]');
    if (rm) {
      if (!confirm('從清單移除這一則？Obsidian 裡的筆記會保留。')) return;
      try { await api(`/api/inbox/${encodeURIComponent(rm.dataset.ibRemove)}`, { method: 'DELETE' }); await refresh(); }
      catch (err) { toast(err.message, true); }
    }
  };
  const save = $('#ibVaultSave');
  if (save) save.onclick = async () => {
    try { const r = await api('/api/inbox/vault', { method: 'POST', body: { path: $('#ibVaultPath').value } }); toast(`筆記庫：${r.vault}`); await refresh(); }
    catch (err) { toast(err.message, true); }
  };
}
