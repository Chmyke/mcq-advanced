# MCQ Advanced

Free and open-source multiple-choice quizzes, with a class analysis that tells you what your
students know. A teacher writes a quiz, the editor points out badly written questions as they are
typed, students take it on any device without an account, and the teacher drops their copies in to
get the marks, the class statistics and what to teach again, theme by theme.

**Ready to use.** The Studio (writing, publishing, correcting and class analysis) and the candidate
program (taking the quiz, also called the player) run in the browser, with nothing to install, and as desktop programs for Windows
and Linux: [download them](https://mickaelmancini.com/mcq-advanced/#telecharger) or take them from
the [GitHub releases](https://github.com/Chmyke/mcq-advanced/releases/latest), the same files with
their SHA-256.

**Teachers, start here:** the
[five-minute tutorial](https://mickaelmancini.com/mcq-advanced/en/tutorial/)
([en français](https://mickaelmancini.com/mcq-advanced/tutorial/)) writes a first quiz in the
[Studio](https://mickaelmancini.com/mcq-advanced/studio/), publishes it, and shows how students
take it in the [player](https://mickaelmancini.com/mcq-advanced/player/) and send their copy back.
The [sample class](https://mickaelmancini.com/mcq-advanced/studio/?demo=teacher&lang=en) opens the
analysis of 32 fictional copies. The rest of this page is for developers.

## What it does

**Class analysis, the heart of it**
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

**Taking the quiz (for the student)**
- In the browser on any device, offline once loaded, or on the desktop.
- Keyboard navigation, flags for review, an overview bar, autosave and resume after a crash, the
  number of boxes to tick, time warnings.
- Practice mode with the correction at once and a new try; in an exam, the correction opens with
  the teacher's end code.

**Security, without a server**
- The quiz is signed by the teacher and encrypted; it opens with a code given at the start.
- The answer key is encrypted apart, out of the students' reach during the exam.
- Answers are sealed for the teacher's key before any correction is shown.
- Per-student order of questions and answers; window exits are logged and reported, not hidden.
- The code is public, so protection comes from keys alone, with a published threat model that says
  what is guaranteed and what is not: [security](SECURITY.md).

## Principles

- **Diagnose, explain, then grade.** Mastery per theme, an explanation for every option, the
  grade last.
- **No server, no account, no tracking.** Everything runs on the teacher's and the students'
  devices. Student data never leaves them unless the teacher moves a file.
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
exam that opens at once, its answers still hidden. In the Studio both codes are options, off by
default, each explained where it is ticked. Both read the passphrase from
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
cargo run -p mcq-player --features desktop
```

The first builds the static web player into `target/web/player`; the second opens the desktop
window.

A link can also say `name=` (pre-filled, the student can change it), `lang=fr` or `lang=en` (the
interface language), and `source=`, the paper's `.qcmz` on the same site: the player then offers
"Open this paper in the editor" once the paper is handed in, which opens the Studio (`../studio/`,
next to the player) with `?open=`. The Studio opens such a paper over its draft, asking first when
the draft would be lost.

## The online version

The website serves the full Studio and player in the browser, the same programs as the desktop
downloads and always the same version. [`examples/demo`](examples/demo) holds the fictional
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
cargo run -p mcq-studio --features desktop
```

## Correcting and analysing

In the Studio's Correct space, the teacher drops the package and the students' copies, which
open with the teacher's identity only. Every copy is graded again from the answer key, then the
class's diagnosis reads as sentences, in the order a teacher acts on it: the themes to teach
again, the shared confusions (a distractor chosen beyond chance), the questions to review (a key
the strongest students avoid, questions too hard or too easy, dead distractors), the copies worth
a question (identical answers, many window exits, overtime), and the marks last, with their
statistics and histogram. A table of the questions, sortable, opens the sheet of each one, where
the teacher can neutralise it or change its key and see every mark graded again. Small classes
are told their figures are trends. Loaded copies and decisions stay in the browser until the
teacher clears them. Each student gets a printable revision sheet; `notes.csv`,
`themes.csv` and `questions.csv` open in any spreadsheet. The rules are in
[class analysis](docs/analysis.md).

## Desktop downloads

The website offers two downloads for Windows and Linux (x64): the teacher's, with the Studio and
the candidate program (MCQ Advanced Candidate, the desktop player), and the candidate's, with the
candidate program alone, for students who only take papers.
Each build lists the licenses of the crates it links in its own notices:
`packaging/windows/THIRD-PARTY-NOTICES.txt` and `packaging/linux/THIRD-PARTY-NOTICES.txt`, kept
current by `tools/notices.ps1` like the web one.

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File tools/package-windows.ps1
```

builds both per-user installers, made with Inno Setup 6 from one script:
`target/dist/MCQ-Advanced-Setup-<version>.exe` (teacher) and
`target/dist/MCQ-Advanced-Candidate-Setup-<version>.exe` (candidate). The two Linux archives are built and started on Ubuntu 22.04 by the `Build` workflow, which checks
every push on Windows and Linux; `tools/fetch-linux.ps1` downloads the archives of a commit into
`target/dist` and checks their hashes. Neither is signed with a code-signing certificate.

A version ships in one command, once its section of [CHANGELOG.md](CHANGELOG.md) is written:

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File tools/release.ps1 -Version <x.y.z> -Site <website checkout>
```

It sets the version, runs the check, commits and pushes, builds the installer, waits for the
workflow's Linux archive of that commit, puts the online version and the downloads on the website
and deploys it, then `tools/release-github.ps1` publishes the same files as the GitHub release,
byte for byte, and checks GitHub's digests against the site's `SHA256.txt`. Run again after a
failure, it skips what is done.

Each program has its own icon, so that its role shows at a glance: `packaging/icons/mcq-studio.svg`
(blue, a pencil and bars: write and analyse) and `packaging/icons/mcq-candidate.svg` (green, ticked
boxes: take the paper). `tools/icons.ps1` renders each into the PNG used by the Linux windows and
menus and the ICO embedded in the Windows program (`build.rs`) and its installer.
`packaging/icons/mcq-advanced.svg` stays the website's icon.

## Building and checking

The core crates (`mcq-model`, `mcq-format`, `mcq-grade`, `mcq-lint`) have no dependency;
`mcq-crypto` depends only on RustCrypto and dalek crates. All of them also build for WebAssembly. The single check of the repository runs on Windows PowerShell:

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File tools/check.ps1
```

It runs rustfmt, clippy, the tests, the WebAssembly build of the core and of both apps, and
the desktop build of both apps. It also includes a
content guard: real exam subjects, answer keys, results and keys must never enter
this repository, and the guard refuses them.

## License

GPL-3.0-only. See [LICENSE](LICENSE).
