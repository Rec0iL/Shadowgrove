// Uses every control of the built page (dist/index.html) with a real mouse and looks after each one
// whether the page is still whole: npm test. Needs Chrome, nothing else.
import { spawn } from 'node:child_process';
import fs from 'node:fs';
import http from 'node:http';
import os from 'node:os';
import path from 'node:path';

const app = path.resolve(import.meta.dirname, '..');
const CHROME = process.env.CHROME ?? ['/usr/bin/google-chrome', '/usr/bin/chromium', '/Applications/Google Chrome.app/Contents/MacOS/Google Chrome'].find((p) => fs.existsSync(p));
const wait = (ms) => new Promise((ok) => setTimeout(ok, ms));
const tmp = fs.mkdtempSync(path.join(os.tmpdir(), 'shadowgrove-ui-'));
const picture = path.join(tmp, 'star.svg');
fs.writeFileSync(picture, '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 100 100"><path d="M50 5 61 39H97L68 60 79 95 50 74 21 95 32 60 3 39H39Z"/></svg>');

/** Runs in the page. */
function helpers() {
  const text = (e) => [...e.childNodes].filter((n) => n.nodeType === 3 || n.tagName === 'SPAN' || n.tagName === 'B').map((n) => (n.nodeType === 3 ? n.data : text(n))).join(' ').replace(/\s+/g, ' ').trim();
  const shown = (e) => e.checkVisibility() && !e.hidden;
  const name = (e) => {
    const label = e.labels?.[0];
    if (e.type === 'radio') return `${text(e.closest('fieldset').querySelector('legend'))}: ${text(label)}`;
    return label ? text(label) : e.getAttribute('aria-label') || text(e);
  };
  const root = () => document.querySelector('dialog[open]') ?? document.querySelector('aside');
  const ui = (window.ui = {
    list: () => [...root().querySelectorAll('input, button')].filter((e) => e.type !== 'file' && !e.disabled && shown(e.labels?.[0] ?? e) && !/, exact value$/.test(e.getAttribute('aria-label') ?? '')).map(name),
    find: (key) => [...root().querySelectorAll('input, button')].find((e) => e.type !== 'file' && name(e) === key),
    state: (key) => { const e = ui.find(key); return e && { type: e.type, checked: e.checked, value: e.value, min: +e.min, max: +e.max }; },
    /** Scrolls only what the user can scroll too, and says where to click; `part`: how far along. */
    place: (e, part = 0.5) => {
      if (!e) return { why: 'is gone' };
      const box = e.type === 'radio' ? e.labels[0] : e;
      for (let p = box.parentElement; p; p = p.parentElement) if (/auto|scroll/.test(getComputedStyle(p).overflowY)) { const [a, b] = [box.getBoundingClientRect(), p.getBoundingClientRect()]; p.scrollTop += a.top + a.height / 2 - b.top - b.height / 2; }
      const r = box.getBoundingClientRect(), [x, y] = [r.left + r.width * part, r.top + r.height / 2], hit = document.elementFromPoint(x, y);
      if (!r.width || !r.height) return { why: 'has no size' };
      if (!hit || !(box.contains(hit) || hit.contains(box) && hit.tagName === 'LABEL')) return { why: `is covered by or outside of ${hit?.tagName ?? 'the window'}` };
      return { x, y };
    },
    /** What is wrong with the page, if anything. */
    broken: () => {
      const out = [];
      for (const e of document.querySelectorAll('*')) if ((e.scrollTop || e.scrollLeft) && /hidden|clip/.test(getComputedStyle(e).overflowY)) out.push(`${e.tagName.toLowerCase()} slid by ${Math.round(e.scrollTop)} px, though nobody can scroll it back`);
      if (document.querySelector('dialog[open]')) return out;
      for (const [what, e] of [['title', document.querySelector('h1')], ['tabs', document.querySelector('aside > fieldset')], ['settings', document.querySelector('.tab')?.firstElementChild?.closest('.scroll')]]) {
        const r = e?.getBoundingClientRect();
        if (!r || r.width < 50 || r.height < 20 || r.top < 0 || r.bottom > innerHeight + 1 || r.left < 0 || r.right > innerWidth + 1) out.push(`the sidebar's ${what} cannot be seen`);
      }
      if (!document.querySelector('.tab')?.innerText.trim()) out.push('the sidebar is empty');
      const list = document.querySelector('.scroll'); if (list?.scrollWidth > list?.clientWidth) out.push(`the sidebar is ${list.scrollWidth - list.clientWidth} px too wide`);
      return out;
    },
  });
}

/** One Chrome with the page open. */
async function open({ width, height, graphics, lang = 'en', url = `file://${app}/dist/index.html` }) {
  const dir = fs.mkdtempSync(path.join(tmp, 'chrome-'));
  const chrome = spawn(CHROME, ['--headless=new', '--remote-debugging-port=0', `--user-data-dir=${dir}`, `--window-size=${width},${height}`, '--no-first-run', '--allow-file-access-from-files', '--disable-gpu',
    ...(graphics ? ['--use-angle=swiftshader', '--enable-unsafe-swiftshader'] : ['--disable-3d-apis']), ...(process.env.CI ? ['--no-sandbox'] : []), 'about:blank'], { stdio: 'ignore' });
  const file = path.join(dir, 'DevToolsActivePort');
  for (let i = 0; i < 200 && !fs.existsSync(file); i++) await wait(100);
  await wait(100);
  const port = fs.readFileSync(file, 'utf8').split('\n')[0];
  const page = (await (await fetch(`http://127.0.0.1:${port}/json`)).json()).find((t) => t.type === 'page');
  const ws = new WebSocket(page.webSocketDebuggerUrl);
  await new Promise((ok) => ws.addEventListener('open', ok));
  const open = new Map(), t = { errors: [], downloads: 0, choosers: 0 };
  let id = 0;
  ws.addEventListener('message', ({ data }) => {
    const m = JSON.parse(data);
    if (m.id) { if (!open.has(m.id)) return; const { ok, no } = open.get(m.id); open.delete(m.id); m.error ? no(new Error(m.error.message)) : ok(m.result); }
    else if (m.method === 'Runtime.exceptionThrown') t.errors.push(m.params.exceptionDetails.exception?.description?.split('\n')[0] ?? m.params.exceptionDetails.text);
    else if (m.method === 'Browser.downloadWillBegin') t.downloads++;
    else if (m.method === 'Page.fileChooserOpened') t.choosers++;
  });
  t.send = (method, params = {}) => new Promise((ok, no) => { open.set(++id, { ok, no }); ws.send(JSON.stringify({ id, method, params })); });
  /** A function of the page's `ui`, run there. */
  t.ask = async (f, ...args) => {
    const r = await t.send('Runtime.evaluate', { expression: `(${f})(${args.map((a) => JSON.stringify(a)).join(',')})`, returnByValue: true, awaitPromise: true });
    if (r.exceptionDetails) throw new Error(r.exceptionDetails.exception?.description ?? r.exceptionDetails.text);
    return r.result.value;
  };
  t.until = async (what, f, ...args) => { for (let i = 0; i < 600; i++) { if (await t.ask(f, ...args)) return; await wait(100); } throw new Error(`waited a minute for ${what}`); };
  const mouse = (type, x, y, buttons) => t.send('Input.dispatchMouseEvent', { type, x, y, button: 'left', buttons, clickCount: 1 });
  t.click = async (x, y) => { await mouse('mousePressed', x, y, 1); await mouse('mouseReleased', x, y, 0); await wait(60); };
  t.drag = async (x, y, dx, dy) => { await mouse('mouseMoved', x, y, 0); await mouse('mousePressed', x, y, 1); for (const k of [0.3, 0.7, 1]) await mouse('mouseMoved', x + dx * k, y + dy * k, 1); await mouse('mouseReleased', x + dx, y + dy, 0); await wait(200); };
  t.type = async (s) => { await t.send('Input.insertText', { text: s }); for (const type of ['keyDown', 'keyUp']) await t.send('Input.dispatchKeyEvent', { type, key: 'Enter', code: 'Enter', windowsVirtualKeyCode: 13, text: type === 'keyDown' ? '\r' : undefined }); await wait(60); };
  t.close = async () => { const gone = new Promise((ok) => chrome.once('exit', ok)); ws.send(JSON.stringify({ id: ++id, method: 'Browser.close' })); await gone; };
  for (const d of ['Runtime', 'Page', 'DOM']) await t.send(`${d}.enable`);
  await t.send('Emulation.setEmulatedMedia', { features: [{ name: 'prefers-reduced-motion', value: 'reduce' }] });
  await t.send('Emulation.setDeviceMetricsOverride', { width, height, deviceScaleFactor: 1, mobile: false });
  await t.send('Page.setInterceptFileChooserDialog', { enabled: true });
  await t.send('Browser.setDownloadBehavior', { behavior: 'deny', eventsEnabled: true });
  // Controls are found by their English names, whatever this computer speaks.
  await t.send('Page.addScriptToEvaluateOnNewDocument', { source: `localStorage.setItem('shadowgrove-lang', '${lang}')` });
  await t.send('Page.navigate', { url });
  await t.until('the page', () => !!document.querySelector('.tab'));
  await t.ask(helpers);
  return t;
}

const problems = [], seen = new Set();
/** A step of one run: what goes wrong is noted under its name, the run goes on. */
const step = (t, run) => async (name, f) => {
  const had = t.errors.length;
  let why;
  try { why = await f(); } catch (e) { why = e.message; }
  const all = [why, ...(await t.ask(() => ui.broken())), ...t.errors.slice(had)].filter(Boolean);
  if (all.length) problems.push(`${run} › ${name}: ${[...new Set(all)].join('; ')}`);
  return !all.length;
};
const press = async (t, key, part) => {
  const p = await t.ask((key, part) => ui.place(ui.find(key), part), key, part);
  if (p.why) throw new Error(p.why);
  await t.click(p.x, p.y);
};
const FILES = /3MF|STL|^Download|^Save the project/;

/** Every control of the sidebar, also those that only come up with others. */
async function sidebar(run, { mode, ...size }) {
  const t = await open({ ...size, graphics: false }), at = step(t, run), done = new Set();
  const visit = async (key) => {
    done.add(key); seen.add(key); if (process.env.LOG) console.log(run, key);
    const before = await t.ask(() => ui.list()), was = await t.ask((k) => ui.state(k), key);
    if (!was) return;
    const chosen = was.type === 'radio' && (await t.ask((k) => { const e = ui.find(k), on = [...document.getElementsByName(e.name)].find((r) => r.checked); return on && ui.list().find((k) => ui.find(k) === on); }, key));
    const fine = await at(key, async () => {
      const [files, choosers] = [t.downloads, t.choosers];
      await press(t, key, was.type === 'range' ? ((was.value - was.min) / (was.max - was.min) > 0.5 ? 0.25 : 0.75) : 0.5);
      const now = await t.ask((k) => ui.state(k), key);
      if (was.type === 'radio' && !now?.checked) return 'is not chosen after a click';
      if (was.type === 'checkbox' && now?.checked === was.checked) return 'does not switch';
      if (was.type === 'range') {
        if (now?.value === was.value) return 'does not move';
        const box = await t.ask((k) => ui.place(ui.find(k).closest('.slider').querySelector('[type=text]')), key);
        if (box.why) return `its number ${box.why}`;
        // The engine may still be at work on the change before and move the largest while this is typed.
        const { max } = await t.ask((k) => ui.state(k), key);
        await t.click(box.x, box.y); await t.type('99999');
        const top = await t.ask((k) => ui.state(k), key);
        if (Math.min(Math.abs(top.value - top.max), Math.abs(top.value - max)) > 0.11) return `takes ${top.value} for a number over its largest, ${top.max}`;
        await t.click(box.x, box.y); await t.type(was.value);
      }
      if (was.type === 'number') { await t.ask((k) => ui.find(k).select(), key); await t.type('1'); if (+(await t.ask((k) => ui.state(k), key)).value < was.min) return 'goes below its smallest'; await t.ask((k) => ui.find(k).select(), key); await t.type(was.value); }
      if (FILES.test(key)) for (let i = 0; t.downloads === files; i++) { if (i > 400) return 'saves nothing'; await wait(100); }
      if (/Open a project|own picture|another picture|Add a picture/.test(key) && t.choosers === choosers) return 'asks for no file';
      if (FILES.test(key)) await t.until('the files', () => !document.querySelector('.button.main:disabled'));
    });
    if (await t.ask(() => !!document.querySelector('dialog[open]'))) await t.ask(() => document.querySelector('dialog[open]').close());
    const after = await t.ask(() => ui.list());
    // What this hides is looked at later: first what it brings up, then back.
    if (fine && before.some((k) => !done.has(k) && !after.includes(k))) {
      for (const k of after) if (!before.includes(k) && !done.has(k)) await visit(k);
      if (was.type === 'checkbox') await at(`${key}, back`, () => press(t, key));
      else if (chosen && chosen !== key) await at(`${chosen}, back`, () => press(t, chosen));
    }
  };
  const all = async () => { for (let k; (k = (await t.ask(() => ui.list())).find((k) => !done.has(k))); ) await visit(k); };
  let n = 0;
  for (const tab of ['Lamp', 'Picture', 'Print']) {
    done.clear(); // two tabs may use the same name
    for (const k of ['Undo', 'Redo']) done.add(k);
    await at(tab, () => press(t, `Step: ${tab}`));
    if (tab === 'Lamp') { await at(mode, () => press(t, `Where the picture appears: ${mode}`)); for (const m of ['Wall', 'Corner', 'Ceiling']) done.add(`Where the picture appears: ${m}`); seen.add(`Where the picture appears: ${mode}`); }
    for (const m of ['Picture', 'Lamp', 'Print']) done.add(`Step: ${m}`);
    if (tab === 'Print') await t.until('the parts', () => !document.querySelector('.work.busy') && !document.querySelector('.button.main')?.disabled);
    await all();
    if (tab === 'Picture') {
      await at('a picture of my own', async () => {
        const { root } = await t.send('DOM.getDocument'), { nodeId } = await t.send('DOM.querySelector', { nodeId: root.nodeId, selector: '.tab input[type=file]' });
        await t.send('DOM.setFileInputFiles', { nodeId, files: [picture] }); // The star is a little uneven: its switch comes once it is read. The preview is there before, with the last picture.
        await t.until('the picture', () => !!ui.find('Make it perfectly even'));
      });
      await all();
    }
    n += done.size - 5;
  }
  await t.close(); return n;
}

const pressing = (t) => (sel, part) => t.ask((sel, part) => ui.place([...document.querySelectorAll(sel)].at(-1), part), sel, part).then(async (p) => { if (p.why) throw new Error(`${sel} ${p.why}`); await t.click(p.x, p.y); });
/** What lies round the sidebar. Two halves, as drawing in 3D without a graphics card takes its time. */
async function stage(run, size) {
  const t = await open({ ...size, graphics: true }), at = step(t, run);
  await t.until('the lamp', () => !document.querySelector('.wait') && !document.querySelector('.work.busy'));
  await (run === 'guide' ? guide : views)(t, at);
  await t.close(); return run === 'guide' ? 3 : 9;
}

/** The views, lamp, day, camera, undo and the picture's handles. */
async function views(t, at) {
  const on = pressing(t), value = (key) => t.ask((k) => +ui.state(k).value, key);
  await at('the picture can be moved, sized and turned', async () => {
    for (const [what, sel, key, dx, dy] of [['move', '[role=application]', 'Sideways', 60, 0], ['size', 'rect[role=presentation]', 'Width', 40, 40], ['turn', 'circle[role=presentation]', 'Turn', 70, 30]]) {
      const was = await value(key), p = await t.ask((sel) => { const r = [...document.querySelectorAll(sel)].at(-1).getBoundingClientRect(); return [r.left + r.width / 2, r.top + r.height / 2]; }, sel);
      await t.drag(...(what === 'move' ? [p[0] + 110, p[1] + 20] : p), dx, dy);
      if ((await value(key)) === was) return `cannot ${what} it`;
    }
  });
  await at('undo and redo', async () => {
    const was = await value('Turn'); await press(t, 'Undo'); const back = await value('Turn'); await press(t, 'Redo');
    if (back === was || (await value('Turn')) !== was) return 'do not go back and forth';
  });
  for (const v of ['Parts', 'Room', 'Front']) await at(v, async () => { const e = await t.ask((v) => ui.place([...document.querySelectorAll('nav label')].find((l) => l.textContent.trim() === v)), v); if (e.why) return e.why; await t.click(e.x, e.y); if (!(await t.ask((v) => [...document.querySelectorAll('nav label')].find((l) => l.textContent.trim() === v).classList.contains('on'), v))) return 'is not chosen'; });
  for (const [name, sel, attr] of [['the lamp’s switch', '.corner .lamp', 'aria-pressed'], ['day and evening', '.corner .tool:nth-child(2)', 'aria-label']]) await at(name, async () => {
    const read = () => t.ask((s, a) => document.querySelector(s).getAttribute(a), sel, attr), was = await read();
    await on(sel); if ((await read()) === was) return 'does nothing'; await on(sel); if ((await read()) !== was) return 'does not go back';
  });
  await at('the camera', async () => { const was = t.downloads; await on('.corner .tool:nth-child(3)'); for (let i = 0; t.downloads === was; i++) { if (i > 200) return 'saves nothing'; await wait(100); } });
}

/** The build guide, the Impressum and the links. */
async function guide(t, at) {
  const on = pressing(t);
  await at('the guide', async () => {
    await t.until('the parts', () => !document.querySelector('.foot .main').disabled); await on('.foot .main'); await t.until('the guide', () => !!document.querySelector('dialog[open]'));
    const steps = await t.ask(() => document.querySelectorAll('dialog li button').length), now = () => t.ask(() => [...document.querySelectorAll('dialog li button')].findIndex((b) => b.getAttribute('aria-current')));
    if (steps < 4) return `has only ${steps} steps`;
    for (let i = 1; i < steps; i++) { await on('dialog .button.main'); for (let w = 0; (await now()) !== i; w++) { if (w > 50) return `does not get to step ${i + 1}`; await wait(100); } }
    await on('dialog .move .button:first-child'); if ((await now()) !== steps - 2) return 'does not go back';
    await on('dialog section li:nth-child(2) button'); if ((await now()) !== 1) return 'does not go to the step picked';
    await on('dialog [type=range]', 0.9); const late = await t.ask(() => +document.querySelector('dialog [type=range]').value); if (Math.abs(late - 0.9) > 0.05) return `is at ${late} after a click at 0.9`;
    await on('dialog .icon.wide'); if (!(await t.ask(() => !!document.querySelector('dialog [aria-label=Pause]')))) return 'does not play'; await on('dialog [aria-label=Pause]');
    await on('dialog section li:last-child button'); await on('dialog .button.main'); if (await t.ask(() => !!document.querySelector('dialog[open]'))) return 'does not close when done';
    await on('.foot .main'); await on('dialog [aria-label=Close]'); if (await t.ask(() => !!document.querySelector('dialog[open]'))) return 'does not close';
  });
  // Name and address are only there where the page is published from.
  if (await t.ask(() => !!document.querySelector('.foot .legal'))) await at('the Impressum', async () => { await on('.foot .legal'); if (!(await t.ask(() => !!document.querySelector('dialog[open]')))) return 'does not open'; await on('dialog[open] .icon'); if (await t.ask(() => !!document.querySelector('dialog[open]'))) return 'does not close'; });
  await at('links', () => t.ask(() => { const bad = [...document.querySelectorAll('a')].filter((a) => !/^(https|mailto):/.test(a.href)); return bad.length ? `${bad.length} lead nowhere` : ''; }));
}

/** Hands files to the last file input that `selector` finds. */
async function give(t, selector, file) {
  const { root } = await t.send('DOM.getDocument', { depth: 0 }), { nodeId } = await t.send('DOM.querySelector', { nodeId: root.nodeId, selector });
  await t.send('DOM.setFileInputFiles', { nodeId, files: [file] });
}
const ready = (t) => t.until('the lamp', () => !document.querySelector('.work.busy') && !document.querySelector('.foot .main')?.disabled);
/** Closes what is open; the page hears of it a moment later. */
const shut = async (t) => { await t.ask(() => document.querySelector('dialog[open]').close()); await wait(50); };

/** What is done with more than one control: text, several pictures, pasting, kept lamps, the photo of the wall. */
async function together(run, size) {
  const t = await open({ ...size, graphics: false }), at = step(t, run), on = pressing(t);
  const kept = () => t.ask(() => JSON.parse(localStorage.getItem('shadowgrove') ?? '{}'));
  await ready(t);
  await at('a text on top of the picture', async () => {
    await press(t, 'Add text'); await t.until('the text field', () => !!document.querySelector('.tab textarea'));
    await t.ask(() => { const e = document.querySelector('.tab textarea'); e.focus(); e.select(); }); await t.send('Input.insertText', { text: 'Lina & Tom' });
    await t.until('the text in the list', () => document.querySelector('.tab').innerText.includes('Lina & Tom')); await ready(t); await wait(700);
    const p = await kept(); if (p.source.text !== 'Lina & Tom' || p.others?.length !== 1) return `keeps ${JSON.stringify(p.source)} and ${p.others?.length} others`;
  });
  await at('another picture worked on while one is still being drawn', async () => {
    const faces = () => t.ask(() => [...document.querySelectorAll('.pick canvas')].map((c) => c.toDataURL())), was = await faces();
    await on('.pick'); await wait(200); await ready(t); // the lower one, the tree
    await t.ask(() => { ui.find('Another one').click(); document.querySelector('.pick').click(); });
    for (let i = 0, now = was; now[0] === was[0] && now[1] === was[1]; now = await faces()) { if (i++ > 300) return 'the tree is still the same'; await wait(100); }
    await ready(t); await wait(600); if ((await faces())[0] !== was[0]) return 'the text has become another picture';
    if ((await kept()).source.text !== 'Lina & Tom') return 'the text is not the one worked on';
  });
  await at('the order of the pictures, dragged and with the keys', async () => {
    const names = () => t.ask(() => [...document.querySelectorAll('.pick')].map((e) => e.textContent.trim()).join()), was = await names(), grip = (i) => t.ask((i) => { const e = document.querySelectorAll('.grip')[i]; e.scrollIntoView({ block: 'center' }); e.focus(); const r = e.getBoundingClientRect(); return [r.left + r.width / 2, r.top + r.height / 2]; }, i);
    await t.drag(...(await grip(0)), 0, 50); if ((await names()) !== was.split(',').reverse().join()) return `after dragging ${was} it is ${await names()}`;
    for (let i = 0, p = await kept(); p.source.text !== 'Lina & Tom' || p.below !== 0; p = await kept()) { if (i++ > 200) return 'another one is worked on now, or the order is not kept'; await wait(100); } await ready(t);
    await grip(1); for (const type of ['keyDown', 'keyUp']) await t.send('Input.dispatchKeyEvent', { type, key: 'ArrowUp', code: 'ArrowUp', windowsVirtualKeyCode: 38 }); await wait(100);
    if ((await names()) !== was) return 'the arrow key does not move it'; if (!(await t.ask(() => document.activeElement === document.querySelector('.grip')))) return 'the focus does not follow';
  });
  await at('a file with a very long name', async () => {
    const long = path.join(tmp, `SnapInsta.to_${'902677890_'.repeat(12)}n.svg`); fs.copyFileSync(picture, long);
    await give(t, '.tab section input[type=file]', long); await t.until('the third picture', () => document.querySelectorAll('.pick').length === 3); await ready(t); await wait(600);
  });
  await at('undo takes the text away again', async () => { for (let i = 0; i < 8 && (await kept()).others?.length; i++) { await press(t, 'Undo'); await wait(400); } if ((await kept()).others?.length) return 'does not'; await ready(t); });
  await at('several pictures dropped at once', async () => {
    const drop = (where, ...names) => t.ask((where, names) => { const d = new DataTransfer(); names.forEach((n, i) => d.items.add(new File([`<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 9 9"><path d="M1 1h${3 + i}v7h-7z"/></svg>`], n, { type: n.endsWith('.svg') ? 'image/svg+xml' : 'text/plain' }))); document.querySelector(where).dispatchEvent(new DragEvent('drop', { dataTransfer: d, bubbles: true, cancelable: true })); }, where, names);
    const back = async () => { for (let i = 0; i < 8 && (await kept()).source.type !== 'pattern'; i++) { await press(t, 'Undo'); await wait(400); } await ready(t); return (await kept()).source.type === 'pattern' && !(await kept()).others?.length; };
    for (const [where, ...names] of [['body', 'one.svg', 'two.svg', 'three.svg', 'four.svg'], ['.drop', 'broken.txt', 'one.svg', 'two.svg']]) {
      const want = names.filter((n) => n.endsWith('.svg')).join(); let p, got;
      await drop(where, ...names);
      for (let i = 0; got !== want; i++) { if (i > 80) return `on ${where}: the lamp has ${got}, not ${want}`; await wait(100); p = await kept(); got = [...(p.others ?? []), { source: p.source }].map((l) => l.source.name).join(); }
      const spots = [...p.others.map((l) => l.placement), p.spec.placement].map((q) => `${q.x} ${q.y}`);
      if (new Set(spots).size !== spots.length) return `some lie on the same spot: ${spots.join(', ')}`;
      await ready(t); if (!(await back())) return 'undo does not lead back';
    }
  });
  await at('a picture pasted with Ctrl+V', async () => {
    await t.ask(() => { const d = new DataTransfer(); d.items.add(new File(['<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 9 9"><path d="M1 1h7v7h-7z"/></svg>'], 'pasted.svg', { type: 'image/svg+xml' })); document.body.dispatchEvent(new ClipboardEvent('paste', { clipboardData: d, bubbles: true, cancelable: true })); });
    for (let i = 0; (await kept()).source?.name !== 'pasted.svg'; i++) { if (i > 80) return 'does not arrive'; await wait(100); }
    await ready(t);
  });
  await at('my lamps', async () => {
    const first = (await kept()).spec.half, dialog = async () => { await press(t, 'My lamps'); await wait(300); }, names = () => t.ask(() => [...document.querySelectorAll('dialog li input')].map((i) => i.value));
    await dialog(); await press(t, 'Keep this lamp'); await t.until('the lamp kept', () => document.querySelectorAll('dialog li').length === 1); await shut(t);
    await press(t, 'Step: Lamp'); await press(t, 'Width of the shade', 0.8); await ready(t); await wait(600);
    if ((await kept()).spec.half === first) return 'the width did not change';
    await dialog(); await press(t, 'Keep as another lamp'); await t.until('two lamps', () => document.querySelectorAll('dialog li').length === 2);
    if ((await names()).join() !== 'pasted,pasted') return `are called ${await names()}`;
    await on('dialog li:last-child .face'); await t.until('the dialog to close', () => !document.querySelector('dialog[open]')); await wait(700);
    if ((await kept()).spec.half !== first) return 'the first one does not come back';
    const mine = () => t.ask(() => localStorage.getItem('shadowgrove-lamp')), opened = await mine(); await press(t, 'Undo'); await wait(600);
    if ((await kept()).spec.half === first || (await mine()) === opened) return 'after undo the lamp from before is taken for the one just opened';
    await press(t, 'Redo'); await wait(600); if ((await mine()) !== opened) return 'redo does not lead back to the lamp opened';
    await dialog(); await on('dialog li:last-child .icon'); await press(t, 'Delete'); await t.until('one lamp', () => document.querySelectorAll('dialog li').length === 1); await shut(t);
  });
  await at('reset keeps a corner lamp a corner lamp', async () => {
    await press(t, 'Where the picture appears: Corner'); await ready(t); await wait(600); const was = (await kept()).spec; await press(t, 'Width of the shade', 0.9); await ready(t);
    await press(t, 'Reset to defaults'); await ready(t); await wait(600); const { spec } = await kept();
    if (spec.half === was.half && was.half !== 50) return 'the width stays'; if (spec.mode !== 'corner' || spec.led_height !== was.led_height) return `leaves ${spec.mode} with the light at ${spec.led_height}`;
    await press(t, 'Where the picture appears: Wall'); await ready(t);
  });
  await at('the photo of a wall', async () => {
    const photo = `${app}/public/icon-192.png`;
    await press(t, 'Step: Lamp'); await press(t, 'See it on your own wall'); await wait(200); await give(t, 'dialog input[type=file]', photo); await t.until('the photo', () => !!document.querySelector('dialog image'));
    const was = await t.ask(() => document.querySelector('dialog g.lamp').getAttribute('transform')), p = await t.ask(() => { const r = document.querySelector('dialog g.lamp rect').getBoundingClientRect(); return [r.left + r.width / 2, r.top + r.height / 2]; });
    await t.drag(...p, 60, 20); if ((await t.ask(() => document.querySelector('dialog g.lamp').getAttribute('transform'))) === was) return 'the lamp cannot be placed on it';
    await press(t, 'Show it'); await wait(300); await press(t, 'See it on your own wall'); await t.until('the photo again', () => !!document.querySelector('dialog image')); await press(t, 'Back to the plain wall'); await wait(200);
  });
  await at('a font of your own, and a file that is none', async () => {
    await press(t, 'Step: Picture'); await press(t, 'Add text');
    await t.until('a text', () => !!document.querySelector('.text input[type=file]')); await ready(t); await wait(700);
    const face = () => t.ask(() => [...document.querySelectorAll('.pick canvas')].map((c) => c.toDataURL()).join()), was = await face(), none = path.join(tmp, 'none.ttf'); fs.writeFileSync(none, 'no font');
    await give(t, '.text input[type=file]', none); await t.until('the message', () => document.body.innerText.includes('This font could not be read'));
    if ((await face()) !== was || (await kept()).source.own) return 'a broken font changes the text';
    await give(t, '.text input[type=file]', path.join(app, 'node_modules/@fontsource/pacifico/files/pacifico-latin-400-normal.woff2'));
    for (let i = 0, p; !(p = await kept()).source.own || (await face()) === was; ) { if (i++ > 200) return `the text looks as before (${p.source.own?.name})`; await wait(100); }
    const on = await t.ask(() => [...document.querySelectorAll('.fonts .on')].map((e) => e.title).join()); if (on !== 'pacifico-latin-400-normal') return `chosen is ${on}`;
    await t.send('Page.reload'); await wait(1500); await t.ask(helpers); await ready(t); await t.until('the font after a reload', () => document.querySelector('.fonts .on')?.title === 'pacifico-latin-400-normal');
  });
  await t.close(); return 10;
}

/** As on the internet: it still opens when there is none, and says so when there is something newer. */
async function online(run, size) {
  const dist = path.join(tmp, 'site'); fs.cpSync(`${app}/dist`, dist, { recursive: true });
  const TYPES = { '.html': 'text/html', '.js': 'text/javascript', '.json': 'application/json', '.png': 'image/png', '.webmanifest': 'application/manifest+json' };
  let ill = false;
  const server = http.createServer((q, r) => { if (ill) return r.writeHead(503).end('ill'); const f = path.join(dist, q.url === '/' ? 'index.html' : path.basename(q.url)); if (!fs.existsSync(f)) return r.writeHead(404).end(); r.writeHead(200, { 'content-type': TYPES[path.extname(f)] ?? 'application/octet-stream' }).end(fs.readFileSync(f)); });
  await new Promise((ok) => server.listen(0, '127.0.0.1', ok));
  const t = await open({ ...size, graphics: false, url: `http://127.0.0.1:${server.address().port}/` }), at = step(t, run);
  const again = async () => { await t.until('the page', () => document.readyState === 'complete' && !!document.querySelector('.tab')); await t.ask(helpers); };
  await ready(t);
  await at('it can be installed', async () => { await t.until('the worker', () => navigator.serviceWorker.ready.then((r) => !!r.active)); await wait(500); const { installabilityErrors: e } = await t.send('Page.getInstallabilityErrors'); return e.map((e) => e.errorId).filter((e) => e !== 'in-incognito').join(); });
  await at('a newer version', async () => {
    await press(t, 'Step: Lamp'); await press(t, 'Width of the shade', 0.8);
    const half = (await t.ask(() => ui.state('Width of the shade'))).value;
    fs.writeFileSync(path.join(dist, 'version.json'), '{"build":"newer"}');
    await t.ask(() => { const now = Date.now(); Date.now = () => now + 120_000; document.dispatchEvent(new Event('visibilitychange')); });
    await t.until('the hint', () => !!document.querySelector('.update')); await t.ask(() => { window.old = true; document.querySelector('.update .button').click(); });
    await t.until('the page again', () => !window.old && !!document.querySelector('dialog[open]')); await again(); await shut(t); await ready(t);
    await press(t, 'Step: Lamp'); if ((await t.ask(() => ui.state('Width of the shade'))).value !== half) return 'the lamp is not as it was';
  });
  await at('a server in trouble, after a look at the icon', async () => {
    const here = await t.ask(() => location.href); await t.send('Page.navigate', { url: `${here}icon-192.png` }); await wait(600);
    ill = true; await t.send('Page.navigate', { url: here }); await wait(300); await again(); await ready(t); ill = false;
  });
  await at('without internet', async () => {
    server.closeAllConnections(); await new Promise((ok) => server.close(ok));
    await t.ask(() => { window.old = true; }); await t.send('Page.reload'); await t.until('the page', () => !window.old && !!document.querySelector('.tab')); await again(); await ready(t);
  });
  server.close(); await t.close(); return 4;
}

/** Every language: picked with the flag, nothing runs out of its place, on a large window and a phone. */
async function languages(run, size) {
  const t = await open({ ...size, graphics: false }), at = step(t, run), on = pressing(t);
  const names = await t.ask(() => [...document.querySelectorAll('#languages button')].map((b) => [b.lang, b.textContent.trim()]));
  const shot = async (name) => { if (process.env.SHOTS) fs.writeFileSync(path.join(process.env.SHOTS, `${run}-${name}.png`), Buffer.from((await t.send('Page.captureScreenshot')).data, 'base64')); };
  const cut = () => t.ask(() => {
    const out = new Set(), root = document.querySelector('dialog[open]') ?? document.body, walk = document.createTreeWalker(root, NodeFilter.SHOW_TEXT);
    for (let n; (n = walk.nextNode()); ) {
      const e = n.parentElement;
      if (!n.data.trim() || e.closest('.sr, script, style, svg, #languages') || !e.checkVisibility()) continue;
      const box = e.closest('button, label, a, .number, aside, nav, dialog, .foot'), range = document.createRange();
      range.selectNodeContents(n);
      const [b, rows] = [box?.getBoundingClientRect(), [...range.getClientRects()].filter((r) => r.width > 1)];
      if (!b || getComputedStyle(e).clipPath !== 'none') continue;
      if (rows.some((r) => r.right > b.right + 1 || r.left < b.left - 1 || r.right > innerWidth + 1)) out.add(`"${n.data.trim()}" runs out of its place`);
      // The button for the Impressum and the privacy notice has room for two.
      if (e.closest('aside > fieldset, nav, .foot') && !e.closest('.legal') && new Set(rows.map((r) => Math.round(r.top))).size > 1) out.add(`"${n.data.trim()}" takes two lines`);
    }
    const [nav, tools] = ['nav', '.corner'].map((s) => document.querySelector(s).getBoundingClientRect());
    if (nav.right > tools.left) out.add('the views lie under the buttons beside them');
    return [...out].join('; ');
  });
  await t.until('the parts', () => !document.querySelector('.work.busy') && !document.querySelector('.foot .main')?.disabled);
  for (const [lang, name] of names) await at(name, async () => {
    await on('.corner > button:last-of-type'); await wait(50); if (lang === names[0][0]) await shot('list');
    await on(`#languages button[lang=${lang}]`);
    if (await t.ask(() => document.querySelector('#languages').matches(':popover-open'))) return 'the list stays open';
    if ((await t.ask(() => document.documentElement.lang)).slice(0, 2) !== lang || (await t.ask(() => localStorage.getItem('shadowgrove-lang'))) !== lang) return 'is not chosen';
    const bad = [];
    for (const i of [2, 1, 0]) { const p = await t.ask((i) => ui.place(document.querySelectorAll('aside > fieldset input')[i]), i); if (p.why) return p.why; await t.click(p.x, p.y); bad.push(await cut()); await shot(`${lang}-${i}`); }
    await on('.foot .main'); bad.push(await cut()); await shot(`${lang}-guide`); await shut(t);
    for (const [what, sel] of [['lamps', 'header .tool:nth-of-type(3)'], ['news', '.foot button:nth-of-type(2)'], ['trouble', '.foot button:nth-of-type(3)'], ['safety', '.foot .legal']]) { await on(sel); await wait(80); bad.push(await cut()); await shot(`${lang}-${what}`); await shut(t); }
    return bad.filter(Boolean).join('; ');
  });
  await t.close(); return names.length;
}

const big = { width: 1300, height: 900 }, phone = { width: 390, height: 844 };
const runs = { wall: () => sidebar('wall', { ...big, mode: 'Wall' }), corner: () => sidebar('corner', { ...big, mode: 'Corner' }), ceiling: () => sidebar('ceiling', { ...big, mode: 'Ceiling' }), phone: () => sidebar('phone', { ...phone, mode: 'Wall' }), stage: () => stage('stage', big), guide: () => stage('guide', big), together: () => together('together', big), online: () => online('online', big), languages: () => languages('languages', big), languagesPhone: () => languages('languagesPhone', phone) };
const only = process.argv.slice(2), t0 = Date.now();
const run = async ([n, f]) => { try { console.log(`${n}: ${await f()} controls, ${Math.round((Date.now() - t0) / 1000)} s`); } catch (e) { problems.push(`${n}: ${e.message}`); } };
const chosen = Object.entries(runs).filter(([n]) => !only.length || only.includes(n));
// ONE=1: one browser after the other, for a computer that is also used for something else.
if (process.env.ONE) for (const r of chosen) await run(r);
else await Promise.all(chosen.map(run));
if (!only.length) {
  // Every label in the source has to have been met above, so nothing new goes untested.
  const met = [...seen].join('\n');
  for (const f of ['PictureTab', 'LampTab', 'Socket', 'PrintTab']) {
    const src = fs.readFileSync(`${app}/src/ui/${f}.svelte`, 'utf8'), labels = [...src.matchAll(/\blabel(?:=\{([^}]*)\}|: (t\('[^']+'\)))/g)].flatMap((m) => [...(m[1] ?? m[2]).matchAll(/t\('([^']+)'\)/g)].map((m) => m[1]));
    for (const l of new Set(labels)) if (!met.includes(l)) problems.push(`${f}: "${l}" was never met`);
  }
}
process.on('exit', () => { try { fs.rmSync(tmp, { recursive: true, force: true }); } catch { /* Chrome still holds a file: the system clears it */ } });
if (problems.length) { console.log(`\n${problems.length} problems:\n- ${problems.join('\n- ')}`); process.exit(1); }
console.log('All controls work.');
