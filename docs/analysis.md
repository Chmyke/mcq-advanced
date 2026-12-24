# Class analysis

Once the copies are in, the Studio tells the teacher what to explain again tomorrow, then gives
the marks, then the details of every theme and question, folded. Everything is computed on
the teacher's device from the published package (its answer key) and the sealed copies, which
open with the teacher's identity only.

## Grading again

Every copy is graded again from the answer key, with the paper's scoring: nothing in a copy is
trusted but the ticked boxes. A copy of another package is left out and reported.

**One denominator.** Every share about a question (right, partly right, left blank, each option)
is out of all the copies that met the question, blanks included, so the shares of a question's
options and its "No answer" line add up to the class. The questions table and the question page
say so.

## To explain again

The first thing on the page answers one question: what do I say to them tomorrow? It is computed
by `mcq-analysis` (`lesson`), from counts a teacher can check, not from indices.

A question is worth explaining again when at least a third of the copies that met it, and at least
two of them, did not get full credit. For each:

- **what they believed**: the wrong option most of them ticked, or, on a question with several
  right answers, the right option most of them forgot. It is said only when it is shared: at least
  2 students, 25 % of the class and 40 % of those who missed the question. Otherwise the page says
  that each missed it in their own way;
- **the right answer**, then **what to say**: the explanation written for the answer they
  believed, else the question's rule, else the explanation of the right answer;
- **who**, by name, and where to reread.

Three questions show in full, the mistakes most students made first; the others take one line
each, with the confusions of section 2 found in questions the class otherwise got.

The page opens on their list alone, read in one glance, each leading to its details.

**A doubtful key comes next.** When the students who did best prefer another answer than the key
(section 3), the page shows it right after the list, with one button to make that answer the key and one to accept
both. If the key is right, the same card says how many missed the question.

Below, the themes the class holds: enough questions, and a mean success of 75 % and more.

## The marks at a glance

Under the lesson: the number of copies, the mean, the median, the standard deviation (of a
sample, n-1, from 2 copies), the lowest and highest marks and the mean time; then the marks
counted in bands of 2 points (0 to 2, ..., 18 to 20, the last band closed), drawn as bars and
read aloud as one sentence. The marks table at the end sorts by any column and marks the copies
listed among those to look at closely. All of it is computed in `mcq-analysis` (`stats::summary`,
`stats::histogram`).

## 1. By theme

These figures are folded under "By theme"; the exports and the findings use the same rules.

A theme needs at least 3 questions for its rate to mean something. It is to be taught again when
the class's mean rate on it is under 50 %, or when at least 40 % of the class has to relearn it
(a student's rate under 50 %). Students in between ("fragile", 50 to 75 %) do not count: with
them, every theme of a class around 12/20 would come up.

When a theme to reteach holds a question whose key is in doubt (see below), the sentence says so:
the notion may be fine, the question may not.

The table gives every theme with its number of questions, the class's mean rate as a bar,
and how many students have it acquired (75 % and more), fragile (50 to 74 %) or to relearn (under
50 %). A theme of fewer than 3 questions is marked indicative. The legend under the table is
written from the constants the code applies (`mcq_grade::ACQUIRED_RATE`, `FRAGILE_RATE`,
`RETEACH_RATE`, `RETEACH_SHARE`, `MIN_THEME_QUESTIONS`).

## 2. Shared confusions

A wrong option is a candidate when at least 25 % of the class chose it (all the copies that met
the question, blanks included). It must also stand out:

- with two wrong options or more, it gathers more than its even share of the wrong answers;
- on a true or false (one wrong option), more students chose it than the right answer.

It is **confirmed** when chance is ruled out: were the answers spread evenly (over the wrong
options, or over true and false), a count as high would happen less than once in a hundred
(binomial test). A hard question spreads its mistakes; one misleading idea gathers them.

A confirmed confusion is always shown. An unconfirmed one is shown only in a small class (under 30
copies), with the words "to confirm: N copies are not enough to rule out chance": 3 students out
of 5 on the same wrong answer is worth a look, not a conclusion. Confirmed ones come first, then by
share.

**Forgotten right answers.** On a question with several right options, a right option that at
least 25 % of the class left unticked (among those who answered) and more often than the other
right options is a confusion too: "X % of the class did not tick «...», a right answer".

## 3. Questions to review

From 8 copies on, students are ranked by total credit and the upper and lower 27 % (rounded
down, at least one) are compared.

| Finding | Rule |
|---|---|
| Key to check | Discrimination (upper minus lower group success) is negative by at least three students, or a distractor chosen by most of the upper group, three students at least, separates strong and weak students by at least 0.2 and better than the key: it behaves like the right answer. In a class of about ten, one slip among the best is not a doubt. Nothing else is said about the question. |
| Too hard | 15 % of the class or fewer got it. |
| Dead distractors | From 8 copies, distractors nobody chose. |
| Too easy | 95 % or more got it. |
| Weak discrimination | Discrimination between 0 and 0.1. |

Reports by students come with their names, so the teacher can ask them; the player does not
record a reason.

The point-biserial (correlation between the question and the rest of the paper) is exported with
each question. The reliability of the marks is KR-20 (coefficient alpha with partial credit),
shown from 8 copies in words, with what to do with the mark: under 0.5 low, under 0.7 fragile
(count the mark with a reduced weight), under 0.8 fair, good above. The index's name is in the
tooltip.

D (discrimination) is said in words wherever it is shown: under 0 reversed (key to check), under
0.1 separates poorly, under 0.3 separates a little, separates well from 0.3. The groups are the
quarter of the class that did best and the quarter that did least well (27 % each).

## Every question

A table of every question in paper order, sortable by any column: number, the start of its
statement (Markdown and formulas written as read, `\frac{a}{b}` as a/b), % right, % partly right,
% blank, the wrong answer chosen most with its share, D with its colour and its words, the
number of reports, and a link to the question's page.

The question's page shows its statement, its figures, how the class answered (each option's bar
out of all the copies, the right answer's bar green with a tick and the words "right answer", a
"No answer" line), D in words, the students who reported it, and the decisions below. A button
opens the question in the editor.

## 4. Copies to look at closely

An anomaly is a reason to ask a question, never a verdict, and never changes a mark.

| Anomaly | Rule |
|---|---|
| Another paper | The copy answers another package: left out. |
| Same name | Several copies under one name (case and spaces aside): all kept. |
| Unknown questions | Answers to questions missing from the key. |
| Identical copies | The same answers on every question, at least 4 identical wrong ones. |
| Left the window | 3 times or more, or at least once with time away reaching 10 % of the copy's time (a 16-minute copy: 96 seconds). |
| Extra time | The student declared extra time (one third, half, double or no limit): not a fault, a point to check against the teacher's own list of arrangements. |
| Overtime | Past the student's own time limit, extra time included. |
| Unusually fast | Under 10 % of the estimated time (margin included) with at least 70 % success. |
| Hurried | Under 25 % of the estimated time (margin included), whatever the success, when not already unusually fast: handed in in 21 seconds for about 4 minutes planned. |

## Small classes

Under 30 copies, every figure is shown as a trend to confirm. Under 8 copies, discrimination,
reliability and dead distractors are not computed.

## Deciding about a key

On any question's page, whatever the figures say, the teacher decides, and every copy is marked
again at once:

- **Neutralize**: the question leaves the marks. A paper of N questions is marked on N-1; the
  question keeps its statistics but no finding.
- **Accept as well**: a wrong option counts as right too, the key stays right. On a single-answer
  question, a copy that ticked the accepted option alone is marked as if it ticked the key. On a
  multiple-answer question, the accepted option counts neither way: ticking it or not changes
  nothing. Several options can be accepted on the same question.
- **Replace the key** (single-answer questions): the option becomes the only right answer.

A later decision of another kind on the same question replaces the earlier one, and undoing one
grades the question with its key again. Each decision says its effect on the class mean ("mean
9.4 → 10.1/20"). Decisions are shown above the questions to review and on the question's page, in
`questions.csv` (the alert column says `NEUTRALIZED`, `KEY CORRECTED` or `ALSO ACCEPTED`) and on
the revision sheets, which show the key the copies were marked with and the answers accepted as
well.

## Keeping the correction

The copies loaded and the decisions are kept in the browser (IndexedDB) and come back when the
Studio is opened again. Copies stay sealed there: only the teacher's identity opens them. "Empty
the copies" asks for confirmation and removes the copies and decisions, never the files, and keeps
the paper. The sample class is never kept.

**A paper published again.** Each publication has its own identifier, and a copy is marked only
with the package it was taken on. When a second package of the same paper comes in, the copies
are marked with the one most of them answer; the other is set aside, said on screen, and can be
removed. Copies that answer no package loaded are said so, with the way out: load the package
given to the students. To change a key after the exam, decide on the question's page instead of
publishing again.

## Timeline of a copy

The player journals every tick, every change of answer, each exit from the exam window and the
hand-in, with the exam time. Each copy's timeline lists them in order on a strip along the
exam's duration, and counts the answer changes by kind (right to wrong, wrong to right, wrong to
wrong) with the key in force, and the time spent away. Every change of an answer already given
counts, even within the same second: a student who ticks C then B at once changed their answer.
One click that replaces the answer of a single-answer question is one change, not a clear and a
new answer. These are facts to talk about with the student, never a verdict. Durations read "handed in after
8 min 07 s"; the colours have a legend (green right, amber partly right, red wrong, grey away from
the exam window).

## Revision sheets

Each student's sheet, in the paper's language, lists where they stand per theme, each mistake by
its number in the paper with what was ticked wrongly and the right answers forgotten, the right
answer, its explanation and the rule to remember, and the (at most 3) weakest themes to start
with. A question whose key is in doubt is not corrected on the sheet: the student is told to ask
in class. "Print all revision sheets" prints the class's sheets, one per page.

## Spreadsheets

The marks (`notes.csv` in French, `marks.csv` in English; one row per student, one column per
theme), `themes.csv` and `questions.csv` (one row per question, one sub-row per option): UTF-8
with a byte order mark, numbers with one decimal. Fields and decimals follow the language of the
interface, as its spreadsheet software expects them: `;` between fields and a decimal comma in
French, as the earlier tool wrote them; `,` between fields and a decimal point in English, so an
English spreadsheet opens them in columns. The export menu says what each file is for.

**Compatible with the earlier tool.** Its columns keep their place and meaning; new columns are
added after them, never in place of one:

- the marks: "Partly correct" and "Questions graded" after the first nine columns, before the
  theme columns. "Minutes" and "Overtime (min)" are minutes to a tenth (49 s reads 0.8, never 0),
  the overtime against the student's own limit, extra time included. No footer row: a row that
  is not a student would be read as one.
- `questions.csv`: at the end of every row, the question's number, its theme's name, the level in
  words, the share of the class, % partly right, % blank and the row's role (right or wrong
  option). "Question" and "Theme" stay the ids the earlier tool wrote; the names follow.
- Statements and options are written whole and as read: no Markdown marks, formulas as by hand.
