// Records the demos of the website's MCQ Advanced pages from the web builds themselves, so they
// never drift from the interface: three animated GIFs (the sample class analysed, with a wrong key
// fixed; a question written while the validator reads it; a student taking the demo paper, then
// reading the correction) and five WebP stills of the sample class, in each language.
// Microsoft Edge (headless) is driven like a teacher or a student would; frames are taken between
// scripted steps, so the timing is exact, and ffmpeg makes each GIF (palette of its own frames).
// Run: node tools/site-media.mjs <site folder with studio/, player/ and demo/> <output folder> [part-lang ...]
// Parts: analysis, write, student, stills; without any, all of them in both languages.
// (the folder tools/build-site.ps1 writes). Writes <output>/<name>-<lang>.gif|webp, nothing else;
// the website keeps them in mcq-advanced/media/ and its check holds each GIF under 2 MB.
// Needs Node, Microsoft Edge and ffmpeg; takes a few minutes, so tools/build-site.ps1 does not
// call it: run it when the interface the demos show has changed.

import { execFileSync } from 'node:child_process';
import { existsSync, mkdirSync, mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { EDGE, launch, serve, sleep, steps } from './edge.mjs';

const [site, out] = process.argv.slice(2, 4).map((p) => p && resolve(p));
if (!site || !out) {
  console.error('usage: node tools/site-media.mjs <site folder> <output folder> [part-lang ...]');
  process.exit(2);
}
if (!EDGE) throw new Error('Microsoft Edge is required to record the website demos.');
for (const part of ['studio', 'player', 'demo']) {
  if (!existsSync(join(site, part))) throw new Error(`No ${part}/ in ${site}`);
}
try {
  execFileSync('ffmpeg', ['-version'], { stdio: 'ignore' });
} catch {
  throw new Error('ffmpeg is required to make the GIFs.');
}
const LANGS = ['fr', 'en'];
const FPS = 12;
const FRAME = 1 / FPS;
const ease = (t) => (t < 0.5 ? 2 * t * t : 1 - (-2 * t + 2) ** 2 / 2);

// A drawn pointer, since a headless browser shows none; a ring marks the click.
const POINTER = `(() => { if (document.getElementById('demo-pointer')) return;
  const c = document.createElement('div'); c.id = 'demo-pointer';
  c.innerHTML = '<svg width="26" height="26" viewBox="0 0 24 24"><path d="M4 2l15 11.2-6.6.9 3.9 7.4-3 1.6-3.9-7.5L4 20z" fill="#fff" stroke="#111" stroke-width="1.5" stroke-linejoin="round"/></svg><span></span>';
  c.style.cssText = 'position:fixed;left:0;top:0;z-index:2147483647;pointer-events:none;width:26px;height:26px;transform:translate(-3px,-2px)';
  c.querySelector('span').style.cssText = 'position:absolute;left:-14px;top:-14px;width:32px;height:32px;border-radius:50%;border:3px solid #58a6ff;opacity:0';
  document.documentElement.appendChild(c); })()`;

// A page in its own Edge, dark and with reduced motion, served from the site folder.
async function open(base, url, width, height) {
  const browser = await launch(width, height);
  const { send } = browser;
  await send('Page.enable');
  await send('Runtime.enable');
  await send('Emulation.setDeviceMetricsOverride', { width, height, deviceScaleFactor: 1, mobile: false });
  await send('Emulation.setEmulatedMedia', { features: [{ name: 'prefers-color-scheme', value: 'dark' }, { name: 'prefers-reduced-motion', value: 'reduce' }] });
  await send('Page.navigate', { url: base + url });
  return { ...browser, page: steps(send) };
}

// A recording: frames with their durations, a pointer that glides, clicks and types.
// `view` keeps one part of the window (in window coordinates), the whole window without it.
function recorder({ send, page }, { width, height, view }) {
  const frames = mkdtempSync(join(tmpdir(), 'mcq-media-'));
  const list = [];
  let pointer = { x: width * 0.6, y: height * 0.6 };
  let shown = false;
  const place = async (ring = 0) => {
    if (!shown) return;
    await page.run(`${POINTER}; (() => { const c = document.getElementById('demo-pointer'); c.style.left = '${pointer.x}px'; c.style.top = '${pointer.y}px'; c.querySelector('span').style.opacity = '${ring}'; })()`);
  };
  const shot = async (seconds = FRAME) => {
    const params = { format: 'png' };
    if (view) params.clip = { ...view, y: view.y + (await page.run('scrollY')), scale: 1 };
    const { data } = await send('Page.captureScreenshot', params);
    const file = join(frames, `f${String(list.length + 1).padStart(4, '0')}.png`);
    writeFileSync(file, Buffer.from(data, 'base64'));
    list.push([file, seconds]);
  };
  const r = {
    shot,
    hold: (seconds) => shot(seconds),
    pointer: async (on) => {
      shown = on;
      if (on) await place();
      else await page.run("document.getElementById('demo-pointer')?.remove()");
    },
    moveTo: async (expression, count = 9) => {
      const to = await page.run(`(() => { const b = (${expression}).getBoundingClientRect(); return { x: b.left + Math.min(b.width / 2, 60), y: b.top + b.height / 2 }; })()`);
      const from = { ...pointer };
      for (let i = 1; i <= count; i++) {
        const t = ease(i / count);
        pointer = { x: from.x + (to.x - from.x) * t, y: from.y + (to.y - from.y) * t };
        await place();
        await shot();
      }
    },
    click: async (expression, after = 0.9) => {
      await page.waitFor(expression, 'a control to click');
      await r.moveTo(expression);
      await place(0.9);
      await shot(FRAME * 2);
      await page.run(`(${expression}).click()`);
      await sleep(500);
      await place(0);
      await shot(after);
    },
    type: async (expression, text, per = 2) => {
      await page.run(`(${expression}).focus()`);
      for (let i = 0; i < text.length; i += per) {
        await send('Input.insertText', { text: text.slice(i, i + per) });
        await sleep(60);
        await place();
        await shot();
      }
    },
    // Scroll so that an element's top sits `offset` pixels under the window's top.
    scrollTo: async (expression, count = 12, offset = 20) => {
      const from = await page.run('scrollY');
      const to = await page.run(`Math.max(0, (${expression}).getBoundingClientRect().top + scrollY - ${offset})`);
      for (let i = 1; i <= count; i++) {
        await page.run(`scrollTo(0, ${from + (to - from) * ease(i / count)})`);
        await sleep(30);
        await shot();
      }
    },
    gif: (file, gifWidth) => {
      const concat = join(frames, 'list.txt');
      const line = (f) => `file '${f.replace(/\\/g, '/')}'`;
      writeFileSync(concat, list.map(([f, s]) => `${line(f)}\nduration ${s.toFixed(4)}`).join('\n') + `\n${line(list.at(-1)[0])}\n`);
      const filter = `fps=${FPS},scale=${gifWidth}:-1:flags=lanczos,split[a][b];[a]palettegen=max_colors=192:stats_mode=diff[p];[b][p]paletteuse=dither=bayer:bayer_scale=4:diff_mode=rectangle`;
      execFileSync('ffmpeg', ['-y', '-loglevel', 'error', '-f', 'concat', '-safe', '0', '-i', concat, '-filter_complex', filter, '-loop', '0', file]);
      rmSync(frames, { recursive: true, force: true });
      console.log(file);
    },
  };
  return r;
}

// The Studio's Correct space on the sample class, its tour folded away.
async function sampleClass(base, lang, width, height) {
  const browser = await open(base, `/studio/?demo=teacher&lang=${lang}`, width, height);
  const { page } = browser;
  await page.waitFor("document.querySelectorAll('nav.spaces button').length >= 4", 'the Studio');
  await sleep(1500);
  await page.run("document.querySelectorAll('nav.spaces button')[3].click()");
  await page.waitFor("document.querySelector('.report-head')", 'the class report');
  await page.run("const tour = document.querySelector('details.tour'); if (tour) tour.open = false; const s = document.querySelector('.status-line [role=status]'); if (s) s.textContent = ''");
  await sleep(800);
  return browser;
}

// 1. The analysis: what to explain again, why, then a wrong key replaced by the answer most of the
// class chose; every copy is marked again and the mean moves, then the marks and their histogram.
async function analysis(base, lang) {
  const width = 1280, height = 760;
  const browser = await sampleClass(base, lang, width, height);
  try {
    const { page } = browser;
    const r = recorder(browser, { width, height });
    const top = (await page.run("document.querySelector('.studio-bar').getBoundingClientRect().bottom")) + 14;
    const show = (selector) => `document.querySelector('${selector}')`;
    await page.run(`scrollTo(0, ${show('.lesson-brief')}.getBoundingClientRect().top + scrollY - ${top})`);
    await sleep(400);
    await r.hold(3.2);
    await r.scrollTo(show('#lesson-1'), 12, top);
    await r.hold(3.2);
    await r.scrollTo(show('.lesson-doubt'), 10, top);
    await r.hold(2.4);
    await r.pointer(true);
    await r.click(show('.lesson-doubt button.primary'), 0.2);
    await page.waitFor("!document.querySelector('.lesson-doubt')", 'the key replaced');
    await r.pointer(false);
    await page.run('scrollTo(0, 0)');
    await sleep(400);
    await r.hold(2.8);
    // A cut, not a scroll: a whole report flying past weighs more than all the rest.
    await page.run(`scrollTo(0, ${show('.report-head')}.getBoundingClientRect().top + scrollY - ${top})`);
    await sleep(300);
    await r.hold(3.6);
    r.gif(join(out, `analysis-${lang}.gif`), 960);
  } finally {
    await browser.close();
  }
}

const WRITE = {
  fr: { stem: "Quelle est la capitale de l'Australie ?", answers: ['Sydney', 'Melbourne', 'Canberra, choisie en 1908 comme compromis entre Sydney et Melbourne', 'Perth'], short: 'Canberra' },
  en: { stem: 'What is the capital of Australia?', answers: ['Sydney', 'Melbourne', 'Canberra, chosen in 1908 as a compromise between Sydney and Melbourne', 'Perth'], short: 'Canberra' },
};

// 2. Writing: a correct answer far longer than the others draws the validator's warning, which
// goes away once it is shortened. Only the editor column is kept.
async function write(base, lang) {
  const width = 1280, height = 800, bar = 92;
  const text = WRITE[lang];
  const browser = await open(base, `/studio/?lang=${lang}`, width, height);
  try {
    const { page } = browser;
    const r = recorder(browser, { width, height, view: { x: 336, y: bar, width: 913, height: height - bar } });
    const stem = "document.querySelector('section.statement textarea')";
    await page.waitFor(`${stem} && document.querySelectorAll('.answer-text').length === 4`, 'the editor');
    await sleep(1200);
    const top = bar + 12;
    await page.run(`scrollTo(0, document.querySelector('section.statement').getBoundingClientRect().top + scrollY - ${top})`);
    await sleep(300);
    await r.hold(0.8);
    await r.pointer(true);
    await r.moveTo(stem, 8);
    await r.type(stem, text.stem, 4);
    await r.hold(0.4);
    await r.scrollTo("document.querySelector('section.answers')", 8, top);
    for (const [i, answer] of text.answers.entries()) {
      const field = `document.querySelectorAll('.answer-text')[${i}]`;
      await r.moveTo(field, 5);
      await r.type(field, answer, answer.length > 12 ? 7 : 3);
    }
    await r.hold(0.4);
    await r.click("document.querySelectorAll('section.answers input[type=radio]')[2]", 0.6);
    await page.waitFor("document.querySelector('li.issue.warning')", 'the length warning');
    await r.pointer(false);
    await r.scrollTo("document.querySelector('section.advice')", 10, top);
    await r.hold(3.2);
    await r.scrollTo("document.querySelectorAll('section.answers .answer')[2]", 10, top);
    await r.pointer(true);
    const third = "document.querySelectorAll('.answer-text')[2]";
    await r.moveTo(third, 6);
    await page.run(`(${third}).focus(); (${third}).select()`);
    await r.shot(0.5);
    await r.type(third, text.short, 4);
    await r.hold(0.5);
    await r.pointer(false);
    await r.scrollTo("document.querySelector('section.advice')", 10, top);
    await page.waitFor("!document.querySelector('li.issue.warning')", 'the warning gone');
    await r.hold(3.2);
    r.gif(join(out, `write-${lang}.gif`), 913);
  } finally {
    await browser.close();
  }
}

// What the student ticks, found by the option's text without spaces (exactly after the letter,
// else contained): right answers, and one classic misconception on question 3.
const PICKS = {
  fr: [['=4'], ['5cm'], ['plusproche'], ['6'], ['indice0', 'types'], ['Vrai']],
  en: [['=4'], ['5cm'], ['closer'], ['6'], ['index0', 'mix'], ['True']],
};

// 3. The student: open the demo paper, answer, hand in, read the mark and the mistake explained.
async function student(base, lang) {
  const width = 840, height = 700;
  const name = lang === 'fr' ? 'Invit%C3%A9' : 'Guest';
  const browser = await open(base, `/player/?paper=../demo/${lang}.mcqpack&source=../demo/${lang}.qcmz&name=${name}&lang=${lang}`, width, height);
  try {
    const { page } = browser;
    const r = recorder(browser, { width, height });
    await page.waitFor("document.querySelector('button.primary')", 'the start');
    await sleep(1000);
    await r.hold(0.8);
    await r.pointer(true);
    await r.click("document.querySelector('button.primary')", 1.6);
    await r.click("document.querySelector('button.primary')", 0.5);
    await page.waitFor("document.querySelector('article.question')", 'a question');
    for (const [i, picks] of PICKS[lang].entries()) {
      for (const text of picks) {
        const t = JSON.stringify(text);
        const option = `((all) => all.find((l) => l.innerText.replace(/\\s/g, '').slice(1) === ${t}) ?? all.find((l) => l.innerText.replace(/\\s/g, '').includes(${t})))([...document.querySelectorAll('article.question label.option')])`;
        await page.waitFor(option, `the option ${text}`);
        await r.moveTo(option, 6);
        await page.run(`(${option}).querySelector('input').click()`);
        // A little real time, so that the correction's answer times read like a person's.
        await sleep(1600);
        await r.shot(i < 3 ? 0.6 : 0.25);
      }
      if (i < PICKS[lang].length - 1) await r.click("document.querySelector('button.next')", 0.15);
    }
    await r.click("document.querySelector('button.end')", 1.2);
    await r.click("[...document.querySelectorAll('button.primary')].find((b) => !b.classList.contains('end') && !b.classList.contains('next'))", 0.2);
    await page.waitFor("document.querySelector('article.review-item')", 'the correction');
    await sleep(800);
    await r.pointer(false);
    await page.run('scrollTo(0, 0)');
    await r.hold(2.4);
    await r.scrollTo("document.querySelector('article.review-item')", 14, 64);
    await r.hold(4.2);
    r.gif(join(out, `student-${lang}.gif`), width);
  } finally {
    await browser.close();
  }
}

// The stills: a part of the sample class, from an element's top down `height` pixels (the whole
// element without it), the sticky bars and floating buttons hidden. Fixed heights, so that the
// website's width and height attributes stay true from one recording to the next.
const STILLS = {
  questions: {
    action: "document.querySelector('table.questions').closest('details').open = true",
    show: "document.querySelector('table.questions').closest('details')",
    height: 610,
  },
  anomalies: { show: "document.querySelector('section.card.finding-group')" },
  sheet: {
    action: "document.querySelectorAll('.report-head tbody tr')[12].querySelectorAll('button')[0].click()",
    show: "document.querySelector('.revision-sheet')",
    height: 850,
  },
  timeline: {
    action: "document.querySelectorAll('.report-head tbody tr')[12].querySelectorAll('button')[1].click()",
    show: "document.querySelector('.timeline')",
    height: 526,
  },
  paper: {
    action: "document.querySelectorAll('nav.spaces button')[2].click(); await new Promise((ok) => setTimeout(ok, 1200)); document.querySelector('section.paper-sheet') || [...document.querySelectorAll('button')].find((b) => /sujet papier|paper to print/i.test(b.innerText)).click()",
    show: "document.querySelector('section.paper-sheet')",
    height: 1060,
  },
};

async function stills(base, lang) {
  const width = 1280;
  for (const [name, still] of Object.entries(STILLS)) {
    const browser = await sampleClass(base, lang, width, 900);
    try {
      const { page, send } = browser;
      if (still.action) {
        await page.run(`(async () => { ${still.action} })()`);
        await sleep(1500);
      }
      await page.waitFor(still.show, `the ${name} still`);
      await page.run("document.querySelectorAll('.studio-bar, .status-line').forEach((e) => { e.style.visibility = 'hidden'; }); [...document.querySelectorAll('body *')].filter((e) => getComputedStyle(e).position === 'fixed').forEach((e) => { e.style.visibility = 'hidden'; })");
      const clip = await page.run(`(() => { const b = (${still.show}).getBoundingClientRect(); const m = 14;
        return { x: Math.max(0, b.left + scrollX - m), y: Math.max(0, b.top + scrollY - m), width: Math.min(b.width + 2 * m, ${width}), height: ${still.height ?? 'b.height + 2 * m'} }; })()`);
      const { data } = await send('Page.captureScreenshot', { format: 'webp', quality: 82, captureBeyondViewport: true, clip: { ...clip, scale: 1 } });
      const file = join(out, `${name}-${lang}.webp`);
      writeFileSync(file, Buffer.from(data, 'base64'));
      console.log(file);
    } finally {
      await browser.close();
    }
  }
}

mkdirSync(out, { recursive: true });
const server = await serve(site);
try {
  const base = `http://127.0.0.1:${server.address().port}`;
  const parts = { analysis, write, student, stills };
  const all = LANGS.flatMap((lang) => Object.keys(parts).map((part) => `${part}-${lang}`));
  const asked = process.argv.length > 4 ? process.argv.slice(4) : all;
  const unknown = asked.filter((name) => !all.includes(name));
  if (unknown.length) throw new Error(`Unknown part: ${unknown.join(', ')}`);
  for (const name of asked) {
    const [part, lang] = name.split('-');
    await parts[part](base, lang);
  }
} finally {
  server.close();
}
