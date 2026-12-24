# MCQ Advanced

<p>
  <img src="packaging/icons/mcq-studio.svg" alt="MCQ Advanced icon: a blue tile with a pencil and bars" width="56">
</p>

Free and open-source multiple-choice quizzes that tell a teacher what to explain again tomorrow.
Write a quiz, open the room: students scan a code and answer on any device, without an account or
the internet. Their copies arrive by themselves, marked, with what the class believed, who, and
what to say to them.

<p align="center"><img src="https://mickaelmancini.com/mcq-advanced/media/analysis-en.gif" alt="The Studio has marked 32 fictional copies and opens on what to explain again: three questions, with how many students made the same mistake. Each one is detailed: 14 students out of 32 believe that a price cut then raised by 20 % comes back to the same; the right answer, what to say and who is concerned follow. Then the key to check: it says 1/6, the best students chose 5/6. One click replaces it, every copy is marked again and the mean goes from 11.2 to 12.0 out of 20; the marks and their histogram follow."></p>
<p align="center"><em>What to explain again, to whom, and what to say; then a wrong key, fixed in one
click. Real app, fictional class.</em></p>

**One program, for the teacher.** The Studio writes, opens the room, marks and analyses. It is a
desktop program for Windows and Linux:
[download it](https://mickaelmancini.com/mcq-advanced/#telecharger) or take it from the
[GitHub releases](https://github.com/Chmyke/mcq-advanced/releases/latest), the same files with
their SHA-256. It also runs in the browser, for everything but the room. Students install nothing.

**Teachers, start here:** the
[five-minute tutorial](https://mickaelmancini.com/mcq-advanced/en/tutorial/)
([en français](https://mickaelmancini.com/mcq-advanced/tutorial/)) writes a first quiz in the
[Studio](https://mickaelmancini.com/mcq-advanced/studio/), publishes it, and shows how students
take it in the [player](https://mickaelmancini.com/mcq-advanced/player/) and send their copy back.
The [sample class](https://mickaelmancini.com/mcq-advanced/studio/?demo=teacher&lang=en) opens the
analysis of 32 fictional copies. The images on this page come from the
[website](https://mickaelmancini.com/mcq-advanced/en/), recorded from the real app by
`tools/site-media.mjs`. The rest of this page is for developers.

## What it does

**The exam room, for a class**
- The Studio serves the paper on the local network: a code to scan or an address to type, no
  internet, no account, nothing to install.
- Every answer is kept on the teacher's computer as it is given. The teacher sees who is writing,
  who has handed in and who left; nobody has a file to save or send, and a flat battery loses
  nothing.
- One click ends the exam and collects every copy, one opens the results, one shows the correction
  on every device. From afar, a link or a file does the same job.

<p align="center"><img src="https://mickaelmancini.com/mcq-advanced/media/room-en.webp" alt="The exam room in the Studio: 3 copies handed in, 5 students still writing, each with their number of answers. There is no news from Jade W., but the answers are safe. One button ends the exam and collects the copies."></p>
<p align="center"><em>Who is writing, who has handed in, who left. Every answer is already on the
teacher's computer.</em></p>

**Class analysis, the heart of it**
- What to explain again, three questions at most: the wrong answer they believed, how many and
  who, the right answer, and what to say, from the explanation the teacher wrote.
- Every copy graded again from the answer key: marks out of 20, partly right answers, penalties.
- Grade statistics: mean, median, standard deviation, lowest and highest mark, a histogram of the
  marks, sortable tables.
- Mastery per theme for the class and for each student (mastered, fragile, to take up again), and
  the themes to teach again.
- Statistics per question: success rate, blanks, the wrong answer most chosen, discrimination in
  words, reliability of the marks (KR-20) in words, shared misconceptions, dead distractors.
- Questions students reported as unclear, and keys that look wrong: neutralise a question, accept
  another answer or replace the key, and every mark is graded again at once, with the effect on the
  mean shown and undone in a click.
- Copies worth a question: identical answers, window exits, overtime, very fast copies, with the
  timeline of each copy.
- A printable revision sheet per student, and `notes.csv`, `themes.csv`, `questions.csv` for any
  spreadsheet.

<table>
  <tr>
    <td width="50%"><img src="https://mickaelmancini.com/mcq-advanced/media/questions-en.webp" alt="The &quot;All the questions&quot; table: for each, the success with its bar, partly right, blank, the wrong answer chosen most and the discrimination D. Question 2 is red: minus 0.50, reversed, key to check."><br><em>Every question. Sortable by any column; D says whether the question separates students well, and turns red when the key looks wrong.</em></td>
    <td width="50%"><img src="https://mickaelmancini.com/mcq-advanced/media/sheet-en.webp" alt="Revision sheet of Hugo F., 15 out of 20: his three topics acquired at 75 %, then his mistakes. On question 2, whose key is being checked, the sheet tells him to ask in class; on question 7, his answer, the right one, the working and the rule to remember."><br><em>One sheet per student. Their mistakes, the right answer explained and the rule to remember.</em></td>
  </tr>
  <tr>
    <td width="50%"><img src="https://mickaelmancini.com/mcq-advanced/media/timeline-en.webp" alt="Timeline of Hugo F.&#x27;s copy, handed in after 8 minutes 07: 9 exits from the exam window for 4 minutes away, a coloured strip, then each answer and each exit to the second."><br><em>The timeline of a copy. Every answer, every exit from the exam window.</em></td>
    <td width="50%"><img src="https://mickaelmancini.com/mcq-advanced/media/anomalies-en.webp" alt="Copies to look at closely: Elena V. and Milo Q. have the same answers, 9 identical mistakes among them; Hugo F. left the exam window 9 times; Rose C. went 7 minutes over the time limit."><br><em>Copies to look at closely. Facts, not accusations: yours to talk over with the student.</em></td>
  </tr>
</table>

**Writing (for the teacher)**
- Single and multiple correct answers, true or false, an explanation per answer shown in the
  correction, the rule to remember, where to revise, themes, levels, formulas, coloured code,
  images, sound and video.
- A pedagogical validator based on published item-writing guidelines (Haladyna, Downing and
  Rodriguez): longest-answer bias, answer position bias, negative stems, "all of the above",
  near-duplicate questions, unbalanced themes; missing explanations are gentle advice.
- Undo, a live student preview of the question and of its correction, on a computer or a phone.
- Settings: time limit or none, extra time students may declare, penalties, partial credit,
  shuffling, introduction, interface languages.
- Imports Moodle GIFT, Moodle XML, Aiken and CSV banks; exports Moodle XML and a paper to print
  without answers; a prompt turns a course into a draft with any AI.

<p align="center"><img src="https://mickaelmancini.com/mcq-advanced/media/write-en.gif" alt="In the Studio, &quot;What is the capital of Australia?&quot; is typed, then four answers, one of them long: &quot;Canberra, chosen in 1908 as a compromise between Sydney and Melbourne&quot;. Once Canberra is ticked, the validator warns that the correct answer is 7.7 times longer than the others and that students often spot the longest one. The answer is shortened to &quot;Canberra&quot;: the warning goes away and the student preview follows."></p>
<p align="center"><em>A correct answer that is too long gives itself away: the validator says so, and goes quiet once
it is fixed.</em></p>

**Taking the quiz (for the student)**
- In the browser on any device, offline once loaded.
- Keyboard navigation, flags for review, an overview bar, autosave and resume after a crash, the
  number of boxes to tick, time warnings.
- Practice mode with the correction at once and a new try; in an exam, the correction opens with
  the teacher's end code.

<table>
  <tr>
    <td width="50%"><img src="https://mickaelmancini.com/mcq-advanced/media/student-en.gif" alt="A student opens the demo quiz, may pick extra time, answers the six questions (with one classic mistake: it is warmer in summer because the Earth would be closer to the Sun) and hands in. They get 16.7 out of 20, their success per topic, then the correction of their mistake: their choice crossed out, the right answer, the explanation and the rule to remember."><br><em>The student's side. Take the exam, hand in, then read the correction: each mistake explained, with the rule to remember.</em></td>
    <td width="50%"><img src="https://mickaelmancini.com/mcq-advanced/media/paper-en.webp" alt="The Studio&#x27;s printed paper: title, a line for the name, instructions and scoring, then the questions with their tick boxes, the fraction 1/2 + 1/3 and the figure of a right triangle."><br><em>Or on paper. The same quiz, ready to print or save as PDF, with its answer key apart.</em></td>
  </tr>
</table>

**Security, without an account**
- The quiz is signed by the teacher and encrypted; it opens with a code given at the start.
- The answer key is encrypted apart, out of the students' reach during the exam.
- Answers are sealed for the teacher's key before any correction is shown.
- Per-student order of questions and answers; window exits are logged and reported, not hidden.
- The code is public, so protection comes from keys alone, with a published threat model that says
  what is guaranteed and what is not: [security](SECURITY.md).

## Principles

- **Diagnose, explain, then grade.** Mastery per theme, an explanation for every option, the
  grade last.
- **No server on the internet, no account, no tracking.** Everything runs on the teacher's and the
  students' devices, over the classroom's network. Student data never goes further unless the
  teacher moves a file.
- **Text first.** A quiz is a readable Markdown file: easy to write by hand, to keep in Git, or to
  draft with an AI. The visual editor works on that same file.
- **Accessible.** Aims at WCAG 2.2 AA, including adjustable time limits.

## Writing a paper

A paper is a Markdown file: see [the format](docs/format.md). Check it with:

```powershell
cargo run -p mcq-cli -- check my-paper/my-paper.qcm.md
```

Every problem has a stable code, listed in [checks and writing advice](docs/lint-rules.md).

## Bringing in an existing bank

```powershell
cargo run -p mcq-cli -- import bank.gift --out my-paper/my-paper.qcm.md
cargo run -p mcq-cli -- export my-paper/my-paper.qcm.md --to moodle --out bank.xml
cargo run -p mcq-cli -- handout my-paper/my-paper.qcm.md --out my-paper/handout.md
```

GIFT, Moodle XML, Aiken and CSV come in; Moodle XML goes out; the handout is the paper for
students, without answers. What each format keeps is in [exchanging papers](docs/exchange.md).

## Publishing a paper

```powershell
cargo run -p mcq-cli -- identity new teacher.mcqid
cargo run -p mcq-cli -- publish my-paper/my-paper.qcm.md --identity teacher.mcqid --out exam.mcqpack --end-code
```

The first command creates the teacher identity; the second prints the opening code to give when
the exam starts, and an end code that opens the correction later. Both codes are derived from the teacher's
key and the package, so the Studio finds them again from the package alone. `--no-opening-code` publishes an
exam that opens at once, its answers still hidden. In the Studio the room needs no code
to give; from afar, both codes are options, each explained where it is ticked. Both read the passphrase from
the first line of input. See [security](SECURITY.md) for what is guaranteed and what is not.

## Taking a paper

The player opens a `.mcqpack` file, or a link such as `index.html?paper=exam.mcqpack`. It shows the
paper's title and mode, asks for the student's name and the opening code if there is one, then runs the exam:
coloured code, images, sound and video, single and multiple answers (announced before reading),
flags for review, a clickable bar of the questions, keyboard keys, light and dark themes, larger text, and a save
after every click so a closed tab loses nothing. At the end it seals the copy for the teacher;
practice papers, or the teacher's end code, show the correction.

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File tools/build-web.ps1
```

builds the static web player into `target/web/player`. There is no desktop player.

A link can also say `name=` (pre-filled, the student can change it), `lang=fr` or `lang=en` (the
interface language), and `source=`, the paper's `.qcmz` on the same site: the player then offers
"Open this paper in the editor" once the paper is handed in, which opens the Studio (`../studio/`,
next to the player) with `?open=`. The Studio opens such a paper over its draft, asking first when
the draft would be lost.

## The online version

The website serves the full Studio and player in the browser, the same version as the
desktop download. [`examples/demo`](examples/demo) holds the fictional
six-question sample paper its first button opens, in English and French: a formula, a picture,
coloured code, a multiple-answer question and a true or false. `crates/mcq-demo` builds its
packages and `.qcmz` files byte for byte the same at every build, with a public sample identity
that signs sample packages only, and its tests keep both languages identical in structure and free
of validator warnings.

The sample class, `studio/?demo=teacher&lang=en` (or `fr`), opens a fictional twelve-question
paper in the Studio with the sealed copies of a fictional class of 32 already in the Correct space,
and a short tour of what to try. The Studio builds it in the browser from
[`examples/demo`](examples/demo); the copies are made to reveal a key ticked by mistake, a shared
confusion, a theme to reteach, two identical copies, a student who often left the window and one
past the time limit, and tests check that the analysis finds exactly those. The sample identity only
opens these copies: it never becomes the teacher's identity, so nothing real is published with it.

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File tools/build-site.ps1 -Out <folder>
```

writes `player/`, `studio/`, `demo/`, `shots/` and `ai-prompt/` into the folder, as the website
serves them. It only builds the commit that set the current version, with no local change, and
writes that version into `player/version.txt` and `studio/version.txt`, which the website's check
compares with its downloads; `-Unreleased` builds any checkout for a local look.

## Writing in the Studio

The Studio is the teacher's editor, in the browser or on the desktop, without an account or a
server. Questions are listed by theme with the validator's verdict; the selected question is
edited in the middle (single or multiple answers, true or false, text, code, media, an
explanation per answer, the rule to remember) with the validator's advice beside it and a live
preview exactly as students will see it, on a computer or a phone, light or dark. The `.qcm.md`
text stays the file format, exported on demand; a file the reader cannot understand is refused
with its first error and line. Images, sounds and videos are dropped, pasted, chosen or recorded
from the microphone, each with its text alternative. Publishing builds the signed
package, its opening and end codes, and a sheet to print for the exam room. The draft is kept in the browser after every change; the paper and its media go in
and out as one `.qcmz` file.

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File tools/build-web.ps1 -App studio
powershell -NoProfile -ExecutionPolicy Bypass -File tools/build-web.ps1 -App player
$env:MCQ_PLAYER_WEB = "$PWD/target/web/player"
cargo run -p mcq-studio --features desktop
```

The desktop program embeds the player its exam room serves (`MCQ_PLAYER_WEB`, read by
`apps/mcq-studio/build.rs`): without it a debug build runs but opens no room, and a release build
stops. The room itself is `crates/mcq-room`: a small HTTP server that serves the player and the
sealed package, receives sealed copies and drafts, and nothing else.

## Correcting and analysing

In the Studio's Correct space, the copies of the room are already in; from afar, the teacher drops
them as they came (files, a zip, pasted text). They open with the teacher's identity only. Every copy is graded again from the answer key, then the
class's diagnosis reads in the order a teacher acts on it: a key the strongest students contradict,
settled in one click; the three questions to explain again, with what the students believed; the
marks, with their statistics and histogram; the copies worth a question (identical answers, many
window exits, overtime); then, folded, the themes and the questions to review (too hard or too
easy, dead distractors). A table of the questions, sortable, opens the sheet of each one, where
the teacher can neutralise it or change its key and see every mark graded again. Small classes
are told their figures are trends. Loaded copies and decisions stay in the browser until the
teacher clears them. Each student gets a printable revision sheet; `notes.csv`,
`themes.csv` and `questions.csv` open in any spreadsheet. The rules are in
[class analysis](docs/analysis.md).

## Desktop download

One program for Windows and Linux (x64). `packaging/windows/THIRD-PARTY-NOTICES.txt` and
`packaging/linux/THIRD-PARTY-NOTICES.txt` list the licenses of the crates it links, kept current by
`tools/notices.ps1` like the web one.

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File tools/package-windows.ps1
```

builds the per-user installer with Inno Setup 6, `target/dist/MCQ-Advanced-Setup-<version>.exe`. The
Linux archive is built and started on Ubuntu 22.04 by the `Build` workflow, which checks every push
on Windows and Linux; `tools/fetch-linux.ps1` downloads the archive of a commit into `target/dist`
and checks its hash. Neither is signed with a code-signing certificate.

A version ships in one command, once its section of [CHANGELOG.md](CHANGELOG.md) is written:

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File tools/release.ps1 -Version <x.y.z> -Site <website checkout>
```

It sets the version, runs the check, commits and pushes, builds the installer, waits for the
workflow's Linux archive of that commit, puts the online version and the downloads on the website
and deploys it, then `tools/release-github.ps1` publishes the same files as the GitHub release,
byte for byte, and checks GitHub's digests against the site's `SHA256.txt`. Run again after a
failure, it skips what is done.

The program's icon is `packaging/icons/mcq-studio.svg`; `tools/icons.ps1` renders it into the PNG
used by the Linux window and menu and the ICO embedded in the Windows program (`build.rs`) and its
installer. `packaging/icons/mcq-advanced.svg` stays the website's icon.

## Building and checking

The core crates (`mcq-model`, `mcq-format`, `mcq-grade`, `mcq-lint`) have no dependency;
`mcq-crypto` depends only on RustCrypto and dalek crates. All of them also build for WebAssembly. The single check of the repository runs on Windows PowerShell:

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File tools/check.ps1
```

It runs rustfmt, clippy, the tests, the WebAssembly build of the core and of both apps, the desktop
build, then drives both apps in Microsoft Edge and lives through an exam room with eight students,
their early leavers and their cut-off phone. It also includes a
content guard: real exam subjects, answer keys, results and keys must never enter
this repository, and the guard refuses them.

## License

GPL-3.0-only. See [LICENSE](LICENSE).
