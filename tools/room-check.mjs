// An exam room lived through by a class: the room of the Studio (apps/mcq-studio/examples/room.rs)
// serves a paper, every student has a browser of their own, and the usual incidents happen: some
// leave without handing in, one hands in then reloads, one loses the network, two share a name.
// Every copy must reach the teacher once, and the correction open on the pages.
//
// Run: node tools/room-check.mjs <room.exe> <player folder> <paper.qcm.md> <copies folder> [students]

import { spawn } from 'node:child_process';
import { createInterface } from 'node:readline';
import { launch, sleep, steps } from './edge.mjs';

const [program, player, paper, folder, count] = process.argv.slice(2);
const students = Number(count ?? 8);
const fail = (why) => { throw new Error(why); };

const room = spawn(program, [player, paper, folder], { stdio: ['pipe', 'pipe', 'inherit'] });
let last = '';
const lines = [];
createInterface({ input: room.stdout }).on('line', (line) => { last = line; lines.push(line); });
const heard = async (test, what, seconds = 40) => {
  for (let i = 0; i < seconds * 10; i++) {
    const line = lines.find(test);
    if (line) return line;
    if (room.exitCode !== null) fail(`the room stopped before: ${what}`);
    await sleep(100);
  }
  fail(`${what}; the room last said: ${last}`);
};

const edge = await launch(390, 844);
const watch = setTimeout(() => { console.error(`room: too long; ${last}`); room.kill(); process.exit(1); }, 170_000);
const t0 = Date.now();
try {
  const link = (await heard((l) => l.startsWith('room '), 'no room')).slice(5);
  const base = link;

  const arrive = async (k) => {
    const { send, leave } = await edge.visitor();
    await send('Page.enable');
    await send('Network.enable');
    const page = { ...steps(send), send, leave, k, name: k < 2 ? 'Alex Homonyme' : `Fictif ${String(k).padStart(2, '0')}` };
    await send('Page.navigate', { url: `${base}/?lang=fr` });
    await page.type("document.getElementById('name')", page.name, 'the name');
    await page.click("document.querySelector('form.identify button[type=submit]')", 'open');
    await page.click("document.querySelector('.intro ~ * button.primary, main button.primary')", 'start');
    await page.waitFor("document.getElementById('q-title')", 'the first question');
    return page;
  };
  const answer = async (page, from, to) => {
    for (let q = from; q < to; q++) {
      await page.click(`document.querySelectorAll('.exam-segments button')[${q}]`, `question ${q + 1}`);
      await page.click(`(() => { const o = document.querySelectorAll('.options input'); return o[${page.k * 7 + q * 3} % o.length]; })()`, 'an option');
    }
  };
  const handIn = async (page) => {
    await page.click("document.getElementById('finish')", 'finish');
    await page.click("document.querySelector('.confirm .nav button.primary')", 'hand in');
    await page.waitFor("document.querySelector('.delivery .received')", `${page.name}: received`);
  };

  // A few at a time: a class arrives over a minute, and the check shares its computer.
  const pages = [];
  for (let k = 0; k < students; k += 5) {
    const some = Array.from({ length: Math.min(5, students - k) }, (_, j) => arrive(k + j));
    pages.push(...await Promise.all(some));
  }
  const total = await pages[0].run("document.querySelectorAll('.exam-segments button').length");
  const half = Math.floor(total / 2);
  await Promise.all(pages.map((p) => answer(p, 0, half)));
  await heard((l) => l.startsWith(`students ${students} `), `${students} students seen writing`);

  // Two leave in the middle, without a word.
  const [gone1, gone2, cut, reloads, ...rest] = pages.slice(2);
  await Promise.all([gone1.leave(), gone2.leave()]);
  // One loses the network, goes on writing, and gets it back.
  const network = (offline) => cut.send('Network.emulateNetworkConditions', { offline, latency: 0, downloadThroughput: -1, uploadThroughput: -1 });
  await network(true);
  await answer(cut, half, total);
  await cut.waitFor("document.querySelector('.live .notice.warn')", 'the page says the network is cut');
  await cut.click("document.getElementById('finish')", 'finish');
  await cut.click("document.querySelector('.confirm .nav button.primary')", 'hand in');
  await cut.waitFor("document.querySelector('.delivery .warn')", 'offline is said once handed in');
  await network(false);
  await cut.waitFor("document.querySelector('.delivery .received')", 'the copy leaves by itself');

  // One hands in, then reloads: still one copy.
  await answer(reloads, half, total);
  await handIn(reloads);
  await reloads.send('Page.reload');
  await reloads.waitFor("document.getElementById('name') || document.querySelector('.unfinished, .submitted')", 'back after a reload');

  // Half of the others hand in; the teacher ends the exam for the rest.
  const quick = rest.slice(0, Math.ceil(rest.length / 2));
  const slow = [...rest.slice(quick.length), pages[0], pages[1]];
  await Promise.all(quick.map(async (p) => { await answer(p, half, total); await handIn(p); }));
  room.stdin.write('end\n');
  await Promise.all(slow.map((p) => p.waitFor("document.querySelector('.delivery .received')", `${p.name}: handed in by the end of the exam`)));
  await heard((l) => l.startsWith(`students ${students} in ${students - 2} `) && l.endsWith(`collected ${students}`), 'every copy collected');

  room.stdin.write('correction\n');
  await Promise.all([...quick, ...slow, cut].map((p) => p.waitFor("document.querySelector('.review, .results, .result')", `${p.name}: the correction`)));

  room.stdin.write('quit\n');
  const verdict = await heard((l) => l.startsWith('refused '), 'the class read');
  const marks = lines.filter((l) => l.startsWith('copy ')).length;
  if (marks !== students) fail(`${marks} copies marked for ${students} students`);
  if (!verdict.startsWith('refused 0 left out 0 ')) fail(verdict);
  // Two students may well tick alike; one student alike themself is a copy counted twice.
  const doubles = [...verdict.matchAll(/Identical { first: "([^"]*)", second: "([^"]*)"/g)].filter(([, a, b]) => a === b);
  if (doubles.length) fail(`one attempt taken for two: ${doubles[0][0]}`);
  console.log(`room: OK (${students} students, 2 gone early, 1 cut off, 1 reloaded, ${Math.round((Date.now() - t0) / 1000)} s)`);
} catch (error) {
  console.error(`room: FAIL ${error.message}`);
  console.error(lines.slice(-6).join('\n'));
  process.exitCode = 1;
} finally {
  clearTimeout(watch);
  room.kill();
  await edge.close();
  process.exit();
}
