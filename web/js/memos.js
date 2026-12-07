// 備忘錄 (v0.10): a wall of sticky notes. Each note is a 大類 (考試、購物…) with its own items to add,
// tick off, edit and delete. Plain text, no model, no quota; the notes live on the computer, so the
// desktop and a paired phone see the same wall.
import { $, api, esc, toast } from './util.js';

const view = () => $('#view');
const COLORS = { yellow: '黃色', orange: '橘色', pink: '粉紅色', purple: '紫色', blue: '藍色', green: '綠色' };
let groups = [];
/** What is being edited, with the text so far: `{ gid, iid?, text, color? }` (no iid = the 大類). */
let editing = null;
/** Half-typed new items by 大類, kept across repaints. */
let drafts = {};

const enc = encodeURIComponent;
const groupPath = (gid) => `/api/memos/${enc(gid)}`;
const itemPath = (gid, iid) => `${groupPath(gid)}/items/${enc(iid)}`;
const post = (path, body = {}) => api(path, { method: 'POST', body });
const onPage = () => !!$('#memoWall');
const groupOf = (gid) => groups.find((g) => g.id === gid);
const isText = (el) => el.type === 'text' || el.type === 'textarea';
// Enter that only confirms a Chinese input-method candidate must not submit.
const isEnter = (e) => e.key === 'Enter' && !e.shiftKey && !e.isComposing && e.keyCode !== 229;

function colorsHtml(name, current) {
  return `<fieldset class="memo-colors"><legend class="sr">便利貼顏色</legend>${Object.entries(COLORS).map(([id, zh]) => `<label class="note-${id}" title="${zh}"><input type="radio" id="${name}-${id}" name="${name}" value="${id}" aria-label="${zh}"${id === current ? ' checked' : ''}><span></span></label>`).join('')}</fieldset>`;
}

function itemHtml(m) {
  if (editing?.iid === m.id) {
    return `<li class="note-item is-editing" data-item="${esc(m.id)}">
      <label class="sr" for="memoEdit">修改項目</label>
      <textarea id="memoEdit" rows="${Math.min(8, editing.text.split('\n').length + 1)}" maxlength="2000">${esc(editing.text)}</textarea>
      <div class="toolbar"><button class="btn small primary" type="button" data-do="save">儲存</button><button class="btn small" type="button" data-do="cancel">取消</button></div>
    </li>`;
  }
  return `<li class="note-item${m.done ? ' is-done' : ''}" data-item="${esc(m.id)}">
    <input type="checkbox" id="tick-${esc(m.id)}" aria-label="完成：${esc(m.text)}"${m.done ? ' checked' : ''}>
    <button class="note-text" type="button" data-do="edit-item" title="點一下修改">${esc(m.text)}</button>
    <button class="note-btn" type="button" data-do="remove-item" aria-label="刪除：${esc(m.text)}" title="刪除">✕</button>
  </li>`;
}

function headHtml(g, left) {
  if (editing?.gid === g.id && !editing.iid) {
    return `<div class="note-edit">
      <label class="sr" for="memoEdit">大類名稱</label><input type="text" id="memoEdit" maxlength="60" value="${esc(editing.text)}">
      ${colorsHtml('memoEditColor', editing.color)}
      <div class="toolbar"><button class="btn small primary" type="button" data-do="save">儲存</button><button class="btn small" type="button" data-do="cancel">取消</button><button class="btn small" type="button" data-do="remove-group">刪除大類</button></div>
    </div>`;
  }
  return `<div class="note-head">
    <h2>${esc(g.title)}${g.items.length ? `<span class="note-left">${left ? `剩 ${left} 項` : '都完成了'}</span>` : ''}</h2>
    <button class="note-btn" type="button" id="pin-${esc(g.id)}" data-do="pin" aria-pressed="${g.pinned}">${g.pinned ? '已釘選' : '釘選'}</button>
    <button class="note-btn" type="button" data-do="edit-group" aria-label="修改大類：${esc(g.title)}">修改</button>
  </div>`;
}

function noteHtml(g) {
  const open = g.items.filter((m) => !m.done);
  const done = g.items.filter((m) => m.done);
  const color = editing?.gid === g.id && !editing.iid ? editing.color : g.color;
  return `<article class="note note-${esc(color)}" data-group="${esc(g.id)}">
    ${headHtml(g, open.length)}
    ${g.items.length ? `<ul class="note-items">${[...open, ...done].map(itemHtml).join('')}</ul>` : ''}
    <div class="note-add"><label class="sr" for="add-${esc(g.id)}">在「${esc(g.title)}」新增項目</label><input type="text" id="add-${esc(g.id)}" data-add maxlength="2000" placeholder="新增項目" autocomplete="off" value="${esc(drafts[g.id] || '')}"><button class="btn small" type="button" data-do="add-item" aria-label="新增項目">＋</button></div>
    ${done.length ? `<button class="note-btn note-clear" type="button" data-do="clear">清除 ${done.length} 個已完成</button>` : ''}
  </article>`;
}

/** Redraw the wall; the cursor stays in the field it was in, or moves to `focusId`. */
function paint(focusId) {
  if (!onPage()) return;
  const was = document.activeElement;
  const inWall = $('#memoWall').contains(was);
  const id = focusId || (inWall ? was.id : '');
  const at = !focusId && inWall && isText(was) ? was.selectionStart : null;
  const sorted = [...groups.filter((g) => g.pinned), ...groups.filter((g) => !g.pinned)];
  const left = groups.reduce((n, g) => n + g.items.filter((m) => !m.done).length, 0);
  $('#memoCount').textContent = groups.length ? `${groups.length} 個大類，剩 ${left} 項` : '';
  $('#memoWall').innerHTML = sorted.length ? sorted.map(noteHtml).join('') : '<p class="muted">還沒有便利貼。先在上面新增一個大類，例如「考試」，再把項目加進去。</p>';
  const el = id && document.getElementById(id);
  if (!el) return;
  el.focus({ preventScroll: !focusId });
  if (isText(el)) { const p = at ?? el.value.length; el.setSelectionRange(p, p); }
}

async function refresh(focusId) {
  groups = (await api('/api/memos')).groups;
  if (editing && !(editing.iid ? groupOf(editing.gid)?.items.some((m) => m.id === editing.iid) : groupOf(editing.gid))) editing = null;
  paint(focusId);
}

/** Run one change, then show the wall as the server has it (also after a failure). */
async function change(fn) {
  try { await fn(); } catch (e) { toast(e.message, true); }
  try { await refresh(); } catch (e) { toast(e.message, true); }
}

let adding = false; // one add at a time: a double Enter must not create two
async function addGroup() {
  const box = $('#memoTitleBox');
  const title = box.value;
  if (adding || !title.trim()) { box.focus(); return; }
  adding = true;
  try {
    const color = $('input[name="memoNewColor"]:checked').value;
    const g = await post('/api/memos', { title, color });
    box.value = '';
    await refresh(`add-${g.id}`); // ready to type the first item
  } catch (e) { toast(e.message, true); }
  adding = false;
}

async function addItem(gid) {
  const text = drafts[gid] || '';
  const id = `add-${gid}`;
  if (adding || !text.trim()) { document.getElementById(id)?.focus(); return; }
  adding = true;
  try {
    await post(`${groupPath(gid)}/items`, { text });
    if (drafts[gid] === text) delete drafts[gid];
    await refresh(id);
  } catch (e) { toast(e.message, true); }
  adding = false;
}

async function saveEdit() {
  const e = editing;
  if (!e) return;
  if (!e.text.trim()) { toast('不能是空的；不要了請用刪除', true); return; }
  // Stay in the field if the save fails, so what was typed is not lost.
  try { await (e.iid ? post(itemPath(e.gid, e.iid), { text: e.text }) : post(groupPath(e.gid), { title: e.text, color: e.color })); }
  catch (err) { toast(err.message, true); return; }
  if (editing === e) editing = null;
  await change(async () => {});
}

const ACTIONS = {
  'add-item': (gid) => addItem(gid),
  save: () => saveEdit(),
  cancel: () => { editing = null; paint(); },
  pin: (gid) => change(() => post(groupPath(gid), { pinned: !groupOf(gid).pinned })),
  'edit-group': (gid) => { const g = groupOf(gid); editing = { gid, text: g.title, color: g.color }; paint('memoEdit'); },
  'edit-item': (gid, iid) => { editing = { gid, iid, text: groupOf(gid).items.find((m) => m.id === iid).text }; paint('memoEdit'); },
  'remove-item': (gid, iid) => { if (confirm('刪除這個項目？刪除後無法復原。')) change(() => api(itemPath(gid, iid), { method: 'DELETE' })); },
  'remove-group': (gid) => {
    const g = groupOf(gid);
    if (confirm(`刪除「${g.title}」${g.items.length ? `和裡面的 ${g.items.length} 個項目` : ''}？刪除後無法復原。`)) change(() => api(groupPath(gid), { method: 'DELETE' }));
  },
  clear: (gid) => { if (confirm(`刪除「${groupOf(gid).title}」裡已完成的項目？刪除後無法復原。`)) change(() => post(`${groupPath(gid)}/clear-done`)); },
};

export async function renderMemos() {
  editing = null;
  drafts = {};
  view().innerHTML = `<section class="memos" aria-labelledby="memoTitle">
    <div class="block-head"><span class="index">Memo</span><h1 id="memoTitle">備忘錄</h1><span class="aside" id="memoCount"></span></div>
    <div class="memo-new">
      <label class="sr" for="memoTitleBox">新的大類名稱</label>
      <input type="text" id="memoTitleBox" maxlength="60" placeholder="新的大類，例如：考試" autocomplete="off">
      ${colorsHtml('memoNewColor', 'yellow')}
      <button class="btn primary" type="button" id="memoAddGroup">＋ 新增大類</button>
    </div>
    <div class="memo-wall" id="memoWall"><p class="muted">載入中…</p></div>
  </section>`;
  $('#memoAddGroup').onclick = addGroup;
  $('#memoTitleBox').onkeydown = (e) => { if (isEnter(e)) { e.preventDefault(); addGroup(); } };
  const wall = $('#memoWall');
  const ids = (el) => [el.closest('[data-group]')?.dataset.group, el.closest('[data-item]')?.dataset.item];
  wall.onclick = (e) => {
    const b = e.target.closest('[data-do]');
    if (b) ACTIONS[b.dataset.do](...ids(b));
  };
  wall.oninput = (e) => {
    if (e.target.id === 'memoEdit' && editing) editing.text = e.target.value;
    else if (e.target.matches('[data-add]')) drafts[ids(e.target)[0]] = e.target.value;
  };
  wall.onchange = (e) => {
    const [gid, iid] = ids(e.target);
    if (e.target.type === 'checkbox') { const done = e.target.checked; change(() => post(itemPath(gid, iid), { done })); }
    else if (e.target.name === 'memoEditColor' && editing) {
      editing.color = e.target.value;
      e.target.closest('.note').className = `note note-${editing.color}`;
    }
  };
  wall.onkeydown = (e) => {
    if (e.target.matches('[data-add]') && isEnter(e)) { e.preventDefault(); addItem(ids(e.target)[0]); }
    else if (e.target.id === 'memoEdit' && isEnter(e)) { e.preventDefault(); saveEdit(); }
    else if (editing && e.key === 'Escape' && !e.isComposing) { e.stopPropagation(); editing = null; paint(); }
  };
  try { await refresh(); } catch (e) { if (onPage()) wall.innerHTML = `<p class="err">${esc(e.message)}</p>`; }
}

// Coming back to the page: pick up what was changed on the other device (never mid-edit).
document.addEventListener('visibilitychange', () => {
  if (!document.hidden && onPage() && !editing) refresh().catch(() => {});
});
