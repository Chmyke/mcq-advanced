# Changelog

What a teacher or a student notices in each desktop version. `tools/release-github.ps1` takes the
section of a version as the notes of its GitHub release, and refuses a version without one.

## Unreleased

- **The exam room.** In class, the Studio opens a room: students scan a code or type an address and
  take the paper in their browser, on the same network, without internet. Their answers are kept
  on the teacher's computer as they are given: nobody has a file to save or to send, and a student
  who leaves early or whose battery dies loses nothing. The teacher sees who is writing and who
  has handed in, ends the exam, reads the results, and shows the correction on every device.
- **What to explain again comes first.** Correct opens on three questions at most: what the
  students believed, how many and who, the right answer, and what to say to them. A key the best
  students contradict comes right after, fixed in one click, and one slip in a small class no
  longer casts doubt on a key. Statistics are still there, below.
- **No key to understand.** The first publication creates it in silence; the Studio offers to save
  it afterwards. Teachers who have a key keep it.
- **One program.** MCQ Advanced Candidate is gone: a browser is enough for students.
- Copies sent by e-mail: Correct takes a zip as it comes and a copy pasted as text, and keeps one
  copy per attempt, the most complete. A paper can travel in a link.
- Writing starts with the statement; level, time, rule and reference fold away until needed.

## 0.5.1

- Two downloads: the teacher's (the Studio and the candidate program) and the candidate's (the
  candidate program alone), so a student no longer installs the Studio to take a paper.
- The student's program is now called MCQ Advanced Candidate (Candidat in French), and each
  program has its own icon: blue with a pencil and bars for the Studio, green with ticked boxes
  for the candidate program.
- The opening screen no longer shows a teacher fingerprint to compare: students never did, and a
  copy taken on a paper signed by someone else is still refused at correction.
- The EXAM pill keeps its shape on the opening screen and in Correct.
- A copy to look at closely says why under the student's name (left the window three times, same
  answers as another student...), the whole sentence on hover.
- The teacher key says in three lines what it is for, how to get one and why to keep it.
- In Write, "shown to the student in the correction" is said quietly after the field's name.

## 0.5.0

- The class analysis shows the statistics of the marks (mean, median, standard deviation, lowest
  and highest, a histogram), mastery per theme with its thresholds, and a sortable table of the
  questions. Reliability and discrimination are said in words.
- Any question can be neutralised or given another key from its sheet in Correct, reported
  questions first; the effect on the mean shows and can be undone. Shared misconceptions are found
  in small classes too, marked as to confirm.
- Correct keeps the copies and decisions in the browser, and finds the end code again from the
  package: codes now come from the teacher's key.
- Exam and practice packages carry their mode in their file name and on every sheet; a teacher
  sheet prints both codes.
- The paper without answers is a page to print, answers shuffled, with its answer key apart.
- The editor undoes deletions and type changes (Ctrl+Z), says which texts students see in the
  correction, previews that correction, offers a formula palette and makes themes in place.
  Missing explanations are advice, no longer warnings.
- Students resume their copy even with a misspelt name, keep the language they chose, see how many
  boxes they ticked, and get points per question, partly right answers and missed answers in the
  correction. After handing in, they are told where the file is and what to do with it; practice
  can be taken again, and the revision sheet prints.
- The scoring reads the same in the settings, the student's instructions and the paper: what a
  question is worth, a wrong answer's cost out of 20, and whether guessing pays.
- Results export as `marks.csv` with commas in English and `notes.csv` with semicolons in French.
- The opening screen names the paper and shows whether it is an exam or practice. The Studio loads
  a teacher key first, can lock it or change it on a shared computer, and keeps the correction in
  progress while it is locked.

## 0.4.0

- The Studio opens with four ways to start: write, import, copy the AI prompt, or the sample
  class, which now sets your draft aside and gives it back when you leave.
- Paste reads every bank the import reads: Moodle XML, GIFT, Aiken and CSV.
- Plainer words in the Studio: no Markdown or LaTeX labels, no theme ids, a one-line explanation
  of each figure in the class analysis. French texts say "candidats".
- The identity can stay in the browser, locked by its passphrase; once kept, creating another one
  is folded away, and Enter submits every passphrase.
- Opening and end codes are optional and off by default; the receipt code is gone.
- Correct reopens the last paper published from this browser, names questions by the paper's own
  numbers, and marks partly right answers as such. The revision sheet falls back on the theme's
  reference.
- Students are told at the start whether some questions have several right answers, and are never
  told a question is incomplete, which would hint at the count. Marks show to the tenth.
- The player keeps time with the wall clock, asks before leaving the exam, offers to resume a copy
  left on the device, and shares the copy from a phone.
- The desktop programs ask where to save files.
- Moodle export keeps formulas and coloured code.

## 0.3.0

- Paste an AI's draft into the Studio in one click, or with Ctrl+V: the paper opens and whatever
  the AI wrote around it is left out. The website offers the prompt to give the AI.
- Students can report a question as unclear or wrong; the class analysis lists reported
  questions first.
- Icons with tips across the Studio and the player, with a short label under each on phones.
- Buttons answer the pointer, and keep still when the system asks for reduced motion.
- The teacher demo is now called the sample class.

## 0.2.0

- The Studio has a single visual editor: the Markdown source view is gone, and a file that cannot
  be read is refused with the line at fault.
- The author picks which interface languages students may use for a paper.
- In practice mode, handing in opens the correction straight away, with save and share first.
- The student correction has no print button any more, and theme rates sit under their names on
  phones.
- The validator speaks French as well as English and links each warning to the writing guide.
- With copies loaded in Correct, the editor shows the class results of every question.

## 0.1.1

- The Studio and the player carry the MCQ Advanced icon: programs, windows, shortcuts and menus.

## 0.1.0

- First desktop builds of the Studio and the player, for Windows and Linux.
