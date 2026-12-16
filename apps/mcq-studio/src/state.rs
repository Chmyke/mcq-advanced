//! The Studio's state and every change the interface can make to it, without any screen: the
//! components only display it and call these methods, so tests drive the editor directly.
//!
//! INVARIANTS: every change to the paper goes through a recorded step of the history, so a
//! gesture undone gives back exactly the paper, the selection and the media it took away.

use std::collections::{BTreeMap, BTreeSet};

use mcq_edit::Project;
use mcq_edit::ops::{self, Kind};
use mcq_model::{Block, CodeBlock, Issue, Location, Media, MediaKind, Paper, Question, Severity};
use mcq_player::b64;
use mcq_player::render::mime;

/// What the Formula button inserts: a formula on its own line, to replace.
pub const FORMULA_EXAMPLE: &str = r"$$\frac{a}{b}$$";

/// The formulas the palette offers, as LaTeX to insert; their names are the interface's
/// (`Texts::palette`), in the same order.
pub const FORMULA_PALETTE: [&str; 9] = [
    r"\frac{1}{2}",
    r"\sqrt{2}",
    "x^{2}",
    "x_{1}",
    r"\times",
    r"\div",
    r"\leq",
    r"\geq",
    r"\pi",
];

/// How many steps the history keeps: enough for a writing session, bounded in memory.
pub const HISTORY_LIMIT: usize = 100;

/// The spaces of the Studio.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Space {
    Write,
    Settings,
    Publish,
    Correct,
}

/// The part of a question, or of the paper, a typing run changes: the undo names it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Part {
    Statement,
    Answer(char),
    Explanation(char),
    Rule,
    Revise,
    Level,
    Time,
    Code,
    Caption,
    Ticks,
    Id,
    Settings,
    ThemeName,
}

/// What a change of type did to the written answers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Answers {
    /// Nothing written was touched.
    Kept,
    /// True or false took the place of this many written answers, set aside for the way back.
    SetAside(usize),
    /// One answer only: right answers beyond the first were unticked.
    Unticked,
    /// Back to the earlier type: this many answers set aside came back.
    Restored(usize),
}

/// A step of the history, named as the banner tells it. Numbers are the question's place in
/// the paper, from 1, as the editor shows it; 0 is no question.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Gesture {
    /// Text typed or a setting changed, in a run on one field: one step until another field.
    Typing(usize, Part),
    QuestionAdded,
    QuestionRemoved(usize),
    QuestionDuplicated,
    QuestionMoved,
    /// The kind of a question changed, and what it did to the written answers.
    KindChanged(usize, Answers),
    AnswerAdded,
    AnswerRemoved(usize, char),
    AnswerMoved,
    BlockAdded,
    BlockRemoved(usize),
    BlockMoved,
    ThemeAdded,
    ThemeRemoved(String),
    ThemeMoved,
    /// A gesture taken back from the banner after other steps: its own step.
    TakenBack(Box<Gesture>),
}

impl Gesture {
    /// Gestures that take something away: the banner offers to undo them at once.
    pub fn is_destructive(&self) -> bool {
        matches!(
            self,
            Gesture::QuestionRemoved(_)
                | Gesture::KindChanged(_, Answers::SetAside(_) | Answers::Unticked)
                | Gesture::AnswerRemoved(..)
                | Gesture::BlockRemoved(_)
                | Gesture::ThemeRemoved(_)
        )
    }

    /// Gestures the banner tells as they happen: what takes something away, and what gives
    /// written answers back.
    pub fn is_announced(&self) -> bool {
        self.is_destructive()
            || matches!(
                self,
                Gesture::KindChanged(_, Answers::Restored(_)) | Gesture::TakenBack(_)
            )
    }
}

/// What the banner says: a gesture done, or just undone, and the step it belongs to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Announce {
    pub gesture: Gesture,
    pub undone: bool,
    /// The step of the history, to take it back from the banner after other steps.
    pub step: u64,
}

/// The state before a step: the paper, what the editor showed, and the media files the step
/// took away, moved here (never copied) so undoing gives them back.
#[derive(Debug, Clone)]
struct Snapshot {
    paper: Paper,
    selected: Option<String>,
    multiple: BTreeSet<String>,
    media: BTreeMap<String, Vec<u8>>,
    gesture: Gesture,
    /// The question or theme the step is about, to take it back after other steps.
    subject: Option<String>,
    step: u64,
}

#[derive(Debug, Default)]
struct History {
    undo: Vec<Snapshot>,
    redo: Vec<Snapshot>,
    /// The newest step is a typing run still going on, on this question and part.
    typing: Option<(Option<String>, Part)>,
    /// Numbers the steps.
    steps: u64,
}

/// A writable field of the question being edited, as the formula palette targets it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Field {
    /// A text block of the statement, by index.
    Block(usize),
    /// An answer's text.
    Answer(usize),
    /// An answer's explanation.
    Explanation(usize),
    Rule,
}

impl Field {
    /// The field named by a `data-field` value: `b-2`, `o-1`, `x-1`, `rule`.
    pub fn parse(name: &str) -> Option<Self> {
        if name == "rule" {
            return Some(Field::Rule);
        }
        let (kind, index) = name.split_once('-')?;
        let index = index.parse().ok()?;
        match kind {
            "b" => Some(Field::Block(index)),
            "o" => Some(Field::Answer(index)),
            "x" => Some(Field::Explanation(index)),
            _ => None,
        }
    }

    pub fn name(self) -> String {
        match self {
            Field::Block(k) => format!("b-{k}"),
            Field::Answer(k) => format!("o-{k}"),
            Field::Explanation(k) => format!("x-{k}"),
            Field::Rule => "rule".to_string(),
        }
    }

    fn text_mut(self, question: &mut Question) -> Option<&mut String> {
        match self {
            Field::Block(k) => match question.body.get_mut(k) {
                Some(Block::Text(text)) => Some(text),
                _ => None,
            },
            Field::Answer(k) => question.options.get_mut(k).map(|o| &mut o.text),
            Field::Explanation(k) => question.options.get_mut(k).map(|o| &mut o.explanation),
            Field::Rule => Some(&mut question.rule),
        }
    }
}

pub struct Studio {
    pub project: Project,
    pub space: Space,
    /// The question open in the editor.
    pub selected: Option<String>,
    /// What the reader reported on the file just opened; empty after an edit.
    read_issues: Vec<Issue>,
    /// Questions shown as multiple-answer although fewer than two options are ticked yet.
    multiple: BTreeSet<String>,
    /// Media as `data:` URLs for the previews, rebuilt only when files change.
    media_urls: BTreeMap<String, String>,
    /// Grows with every change: the autosave watches it.
    pub revision: u64,
    /// The question being dragged in the list, and the theme it is over.
    pub drag: Option<Drag>,
    /// The theme whose name is being edited in the list.
    pub renaming_theme: Option<String>,
    /// The gesture the banner tells, with its way back: it stays through later steps.
    pub announce: Option<Announce>,
    history: History,
    /// Written answers a switch to true or false (or back) set aside, by question: the way back
    /// to the earlier type gives them back, for as long as the Studio stays open.
    aside: BTreeMap<String, Vec<mcq_model::AnswerOption>>,
}

/// A question dragged from the list towards another place.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Drag {
    pub question: String,
    pub over: Option<String>,
}

impl Studio {
    pub fn new(project: Project) -> Self {
        Self::with_issues(project, Vec::new())
    }

    /// A project just read from a file, with what the reader reported.
    pub fn with_issues(project: Project, read_issues: Vec<Issue>) -> Self {
        let mut studio = Self {
            selected: project.paper.questions.first().map(|q| q.id.clone()),
            project,
            space: Space::Write,
            read_issues,
            multiple: BTreeSet::new(),
            media_urls: BTreeMap::new(),
            revision: 0,
            drag: None,
            renaming_theme: None,
            announce: None,
            history: History::default(),
            aside: BTreeMap::new(),
        };
        studio.refresh_media_urls();
        studio.open_statement();
        studio
    }

    /// A question without a statement shows an empty paragraph to type in, rather than a
    /// toolbar to discover. An empty paragraph writes nothing to the file.
    fn open_statement(&mut self) {
        let Some(id) = self.selected.clone() else {
            return;
        };
        if let Some(q) = self.project.paper.questions.iter_mut().find(|q| q.id == id)
            && q.body.is_empty()
        {
            q.body.push(Block::Text(String::new()));
        }
    }

    fn touch(&mut self) {
        self.revision += 1;
    }

    /// Opens another paper in place; the revision keeps growing so the autosave sees it.
    pub fn replace(&mut self, project: Project, read_issues: Vec<Issue>) {
        let revision = self.revision + 1;
        let space = self.space;
        *self = Self::with_issues(project, read_issues);
        self.revision = revision;
        self.space = space;
    }

    /// Adds an imported paper's questions after this one's and opens the first of them; this
    /// paper's settings stay. Returns how many questions came.
    pub fn append(&mut self, project: Project) -> usize {
        self.record(Gesture::QuestionAdded, None);
        let added = self.project.append(project);
        if let Some(id) = added.first() {
            self.selected = Some(id.clone());
            self.open_statement();
        }
        self.settle();
        added.len()
    }

    /// Nothing written yet: replacing it loses nothing.
    pub fn is_blank(&self) -> bool {
        self.project.media.is_empty() && self.project.paper.questions.iter().all(is_untouched)
    }

    /// Reader findings first, then the linter's and the media checks.
    pub fn issues(&self) -> Vec<Issue> {
        let mut issues = self.read_issues.clone();
        issues.extend(self.project.issues());
        issues
    }

    pub fn select(&mut self, id: &str) {
        self.selected = Some(id.to_string());
        // Typing in another question is another step.
        self.history.typing = None;
        self.open_statement();
    }

    pub fn selected_question(&self) -> Option<&Question> {
        self.project.paper.question(self.selected.as_deref()?)
    }

    /// The place of a question in the paper, from 1, as the editor numbers it.
    fn number(&self, id: &str) -> usize {
        self.project
            .paper
            .questions
            .iter()
            .position(|q| q.id == id)
            .map_or(0, |i| i + 1)
    }

    // ---- History ----

    /// Keeps the state before a step. A typing run keeps one step for all its keystrokes.
    /// The banner keeps telling a gesture it announced through later steps; an undo it told
    /// goes at the next step, its redo gone with it.
    fn record(&mut self, gesture: Gesture, subject: Option<&str>) {
        self.history.steps += 1;
        let step = self.history.steps;
        if gesture.is_announced() {
            self.announce = Some(Announce {
                gesture: gesture.clone(),
                undone: false,
                step,
            });
        } else if self.announce.as_ref().is_some_and(|a| a.undone) {
            self.announce = None;
        }
        self.history.typing = match &gesture {
            Gesture::Typing(_, part) => Some((subject.map(str::to_string), *part)),
            _ => None,
        };
        let mut snapshot = self.snapshot(gesture);
        snapshot.subject = subject.map(str::to_string);
        snapshot.step = step;
        self.history.undo.push(snapshot);
        if self.history.undo.len() > HISTORY_LIMIT {
            self.history.undo.remove(0);
        }
    }

    fn snapshot(&self, gesture: Gesture) -> Snapshot {
        Snapshot {
            paper: self.project.paper.clone(),
            selected: self.selected.clone(),
            multiple: self.multiple.clone(),
            media: BTreeMap::new(),
            gesture,
            subject: None,
            step: 0,
        }
    }

    /// After a step: a step that changed nothing leaves no trace; the media files no statement
    /// uses any more move into the step, to come back if it is undone.
    fn settle(&mut self) {
        // The type shown counts: "several answers" chosen before a second tick is a step.
        if let Some(top) = self.history.undo.last()
            && top.paper == self.project.paper
            && top.selected == self.selected
            && top.multiple == self.multiple
        {
            let top = self.history.undo.pop();
            if let Some(top) = top
                && self.announce.as_ref().is_some_and(|a| a.step == top.step)
            {
                self.announce = None;
            }
            self.history.typing = None;
            return;
        }
        // A new step: what was undone before it cannot be redone any more.
        self.history.redo.clear();
        let unused = self.unused_media();
        if let Some(top) = self.history.undo.last_mut() {
            for (path, data) in unused {
                top.media.insert(path, data);
            }
        }
        self.read_issues.clear();
        self.refresh_media_urls();
        self.touch();
    }

    /// Takes out of the project the media files the paper no longer uses.
    fn unused_media(&mut self) -> Vec<(String, Vec<u8>)> {
        let used = self.project.used_media();
        let unused: Vec<String> = self
            .project
            .media
            .keys()
            .filter(|path| !used.contains(path))
            .cloned()
            .collect();
        unused
            .into_iter()
            .filter_map(|path| self.project.media.remove(&path).map(|data| (path, data)))
            .collect()
    }

    pub fn can_undo(&self) -> bool {
        !self.history.undo.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.history.redo.is_empty()
    }

    /// Goes back one step; false when there is none.
    pub fn undo(&mut self) -> bool {
        let Some(before) = self.history.undo.pop() else {
            return false;
        };
        let mut now = self.snapshot(before.gesture.clone());
        now.subject.clone_from(&before.subject);
        now.step = before.step;
        self.history.redo.push(now);
        self.restore(before, false);
        true
    }

    /// Does again the step just undone; false when there is none.
    pub fn redo(&mut self) -> bool {
        let Some(after) = self.history.redo.pop() else {
            return false;
        };
        let mut now = self.snapshot(after.gesture.clone());
        now.subject.clone_from(&after.subject);
        now.step = after.step;
        self.history.undo.push(now);
        self.restore(after, true);
        true
    }

    /// The banner's way back: undoes its gesture when it is the last step; after other steps,
    /// gives back only what it took away, as a step of its own, leaving the later work as it
    /// is. False when nothing can be given back.
    pub fn take_back(&mut self) -> bool {
        let Some(announce) = self.announce.clone() else {
            return false;
        };
        if announce.undone {
            return false;
        }
        if self
            .history
            .undo
            .last()
            .is_some_and(|top| top.step == announce.step)
        {
            return self.undo();
        }
        let Some(before) = self
            .history
            .undo
            .iter()
            .find(|s| s.step == announce.step)
            .cloned()
        else {
            return false;
        };
        let subject = before.subject.clone().unwrap_or_default();
        let given_back = match &announce.gesture {
            Gesture::QuestionRemoved(_) => self.give_back_question(&before, &subject),
            Gesture::KindChanged(_, Answers::SetAside(_)) => {
                let earlier = before.paper.question(&subject).map(|q| {
                    if before.multiple.contains(&q.id) {
                        Kind::Multiple
                    } else {
                        ops::kind(q)
                    }
                });
                match earlier {
                    Some(kind) if self.project.paper.question(&subject).is_some() => {
                        self.set_kind(&subject, kind);
                        true
                    }
                    _ => false,
                }
            }
            Gesture::AnswerRemoved(..) | Gesture::BlockRemoved(_) => {
                self.give_back_part(&before, &subject, &announce.gesture)
            }
            Gesture::ThemeRemoved(_) => self.give_back_theme(&before, &subject),
            _ => false,
        };
        if given_back {
            self.announce = Some(Announce {
                gesture: announce.gesture,
                undone: true,
                step: self.history.steps,
            });
        } else {
            self.announce = None;
        }
        given_back
    }

    /// A removed question back at its place, with its files, unless it is there already.
    fn give_back_question(&mut self, before: &Snapshot, id: &str) -> bool {
        let Some(index) = before.paper.questions.iter().position(|q| q.id == id) else {
            return false;
        };
        if self.project.paper.question(id).is_some() {
            return false;
        }
        let question = before.paper.questions[index].clone();
        let gesture = Gesture::TakenBack(Box::new(before.gesture.clone()));
        self.record(gesture, Some(id));
        let at = index.min(self.project.paper.questions.len());
        self.project.paper.questions.insert(at, question);
        self.project.media.extend(before.media.clone());
        self.selected = Some(id.to_string());
        self.settle();
        true
    }

    /// A removed answer or block back in its question, at its place, with its files.
    fn give_back_part(&mut self, before: &Snapshot, id: &str, gesture: &Gesture) -> bool {
        let Some(old) = before.paper.question(id) else {
            return false;
        };
        if self.project.paper.question(id).is_none() {
            return false;
        }
        let old = old.clone();
        self.record(Gesture::TakenBack(Box::new(gesture.clone())), Some(id));
        if let Some(q) = self.project.paper.questions.iter_mut().find(|q| q.id == id) {
            match gesture {
                Gesture::AnswerRemoved(index, _) => {
                    if let Some(option) = old.options.get(*index) {
                        let at = (*index).min(q.options.len());
                        q.options.insert(at, option.clone());
                        ops::renumber_options(q);
                    }
                }
                Gesture::BlockRemoved(index) => {
                    if let Some(block) = old.body.get(*index) {
                        let at = (*index).min(q.body.len());
                        q.body.insert(at, block.clone());
                    }
                }
                _ => {}
            }
        }
        self.project.media.extend(before.media.clone());
        self.selected = Some(id.to_string());
        self.settle();
        true
    }

    /// A removed theme back at its place, unless it is there already.
    fn give_back_theme(&mut self, before: &Snapshot, id: &str) -> bool {
        let Some(index) = before.paper.themes.iter().position(|t| t.id == id) else {
            return false;
        };
        if self.project.paper.theme(id).is_some() {
            return false;
        }
        let theme = before.paper.themes[index].clone();
        self.record(
            Gesture::TakenBack(Box::new(before.gesture.clone())),
            Some(id),
        );
        let at = index.min(self.project.paper.themes.len());
        self.project.paper.themes.insert(at, theme);
        self.settle();
        true
    }

    /// Puts a kept state back. The files the current paper used and the kept one does not go
    /// to the step just pushed on the other stack; the kept state's own files come back.
    fn restore(&mut self, kept: Snapshot, redoing: bool) {
        let Snapshot {
            paper,
            selected,
            multiple,
            media,
            gesture,
            subject,
            step,
        } = kept;
        // The question the step changed opens, so the teacher sees what came back.
        let shown = match &gesture {
            Gesture::QuestionRemoved(_) if redoing => selected,
            _ => subject
                .filter(|id| paper.question(id).is_some())
                .or(selected),
        };
        self.project.paper = paper;
        self.selected = shown;
        self.multiple = multiple;
        self.history.typing = None;
        let unused = self.unused_media();
        let other = if redoing {
            self.history.undo.last_mut()
        } else {
            self.history.redo.last_mut()
        };
        if let Some(other) = other {
            other.media.extend(unused);
        }
        self.project.media.extend(media);
        self.announce = Some(Announce {
            gesture,
            undone: !redoing,
            step,
        });
        self.read_issues.clear();
        self.refresh_media_urls();
        self.touch();
    }

    /// Hides the banner without changing anything.
    pub fn dismiss_announce(&mut self) {
        self.announce = None;
    }

    // ---- Edits ----

    /// A typed change: one step per typing run on one field. Another field, another question,
    /// or any other gesture starts another step.
    fn typed(&mut self, subject: Option<&str>, part: Part, change: impl FnOnce(&mut Paper)) {
        let run = (subject.map(str::to_string), part);
        if self.history.typing.as_ref() != Some(&run) {
            let number = subject.map_or(0, |id| self.number(id));
            self.record(Gesture::Typing(number, part), subject);
        }
        change(&mut self.project.paper);
        self.settle();
    }

    /// A change to the paper's settings, typed or chosen.
    pub fn edit_paper(&mut self, change: impl FnOnce(&mut Paper)) {
        self.typed(None, Part::Settings, change);
    }

    /// A change typed or chosen in one part of a question.
    pub fn edit_question(&mut self, id: &str, part: Part, change: impl FnOnce(&mut Question)) {
        self.typed(Some(id), part, |paper| {
            if let Some(q) = paper.questions.iter_mut().find(|q| q.id == id) {
                change(q);
            }
        });
    }

    /// A gesture on the paper: its own step, announced when it takes something away.
    fn gesture(&mut self, gesture: Gesture, change: impl FnOnce(&mut Self)) {
        self.subject_gesture(gesture, None, change);
    }

    fn subject_gesture(
        &mut self,
        gesture: Gesture,
        subject: Option<&str>,
        change: impl FnOnce(&mut Self),
    ) {
        self.record(gesture, subject);
        change(self);
        self.settle();
    }

    fn question_gesture(&mut self, id: &str, gesture: Gesture, change: impl FnOnce(&mut Question)) {
        self.subject_gesture(gesture, Some(id), |s| {
            if let Some(q) = s.project.paper.questions.iter_mut().find(|q| q.id == id) {
                change(q);
            }
        });
    }

    pub fn add_question(&mut self, theme_id: &str) {
        self.gesture(Gesture::QuestionAdded, |s| {
            let id = ops::add_question(&mut s.project.paper, theme_id);
            s.selected = Some(id);
            s.open_statement();
        });
    }

    pub fn start_drag(&mut self, id: &str) {
        self.drag = Some(Drag {
            question: id.to_string(),
            over: None,
        });
    }

    /// Only redraws when the theme under the pointer changes.
    pub fn drag_over(&mut self, theme_id: &str) {
        if let Some(drag) = &mut self.drag
            && drag.over.as_deref() != Some(theme_id)
        {
            drag.over = Some(theme_id.to_string());
        }
    }

    pub fn end_drag(&mut self) {
        self.drag = None;
    }

    /// Drops the dragged question into a theme, before `before` or at its end, and keeps it open.
    pub fn drop_question(&mut self, theme_id: &str, before: Option<&str>) {
        let Some(drag) = self.drag.take() else {
            return;
        };
        self.gesture(Gesture::QuestionMoved, |s| {
            ops::move_question_to(&mut s.project.paper, &drag.question, theme_id, before);
            s.selected = Some(drag.question);
        });
    }

    /// Moves a question before or after its neighbour in its theme.
    pub fn move_question(&mut self, id: &str, up: bool) {
        self.gesture(Gesture::QuestionMoved, |s| {
            ops::move_question(&mut s.project.paper, id, up);
        });
    }

    /// Moves a question to the end of another theme.
    pub fn set_question_theme(&mut self, id: &str, theme_id: &str) {
        self.gesture(Gesture::QuestionMoved, |s| {
            ops::set_question_theme(&mut s.project.paper, id, theme_id);
        });
    }

    pub fn duplicate_question(&mut self, id: &str) {
        self.gesture(Gesture::QuestionDuplicated, |s| {
            if let Some(copy) = ops::duplicate_question(&mut s.project.paper, id) {
                s.selected = Some(copy);
            }
        });
    }

    /// Removes a question and opens the one before it in its theme, else the one after it in
    /// its theme, else its neighbour: the teacher stays where they were working.
    pub fn remove_question(&mut self, id: &str) {
        let questions = &self.project.paper.questions;
        let Some(index) = questions.iter().position(|q| q.id == id) else {
            return;
        };
        let theme = questions[index].theme_id.clone();
        let next = questions[..index]
            .iter()
            .rev()
            .chain(&questions[index + 1..])
            .find(|q| q.theme_id == theme)
            .or_else(|| questions.get(index + 1))
            .or_else(|| index.checked_sub(1).and_then(|i| questions.get(i)))
            .map(|q| q.id.clone());
        let number = index + 1;
        self.subject_gesture(Gesture::QuestionRemoved(number), Some(id), |s| {
            ops::remove_question(&mut s.project.paper, id);
            s.selected = next;
            s.open_statement();
        });
    }

    pub fn rename_question(&mut self, id: &str, new_id: &str) -> Result<(), ops::IdError> {
        ops::check_id(new_id)?;
        if new_id != id && self.project.paper.question(new_id).is_some() {
            return Err(ops::IdError::Taken);
        }
        let mut result = Ok(());
        self.typed(Some(id), Part::Id, |paper| {
            result = ops::rename_question(paper, id, new_id);
        });
        if let Some(aside) = self.aside.remove(id) {
            self.aside.insert(new_id.to_string(), aside);
        }
        if self.multiple.remove(id) {
            self.multiple.insert(new_id.to_string());
        }
        if self.selected.as_deref() == Some(id) {
            self.selected = Some(new_id.to_string());
        }
        result
    }

    /// The type shown in the editor: multiple once chosen, even before a second tick.
    pub fn kind(&self, question: &Question) -> Kind {
        match ops::kind(question) {
            Kind::Single if self.multiple.contains(&question.id) => Kind::Multiple,
            kind => kind,
        }
    }

    /// Changes the type of a question. Between true or false and the other types, the answers
    /// of the type left are set aside and those set aside earlier come back: switching to true
    /// or false and back loses nothing. Answers set aside or unticked are announced.
    pub fn set_kind(&mut self, id: &str, kind: Kind) {
        let lang = self.project.paper.lang.clone();
        let Some(question) = self.project.paper.question(id) else {
            return;
        };
        let from = self.kind(question);
        let crossing = (from == Kind::TrueFalse) != (kind == Kind::TrueFalse);
        let written = |q: &Question| {
            q.options
                .iter()
                .filter(|o| !o.text.trim().is_empty() || !o.explanation.trim().is_empty())
                .count()
        };
        // Only answers of the type chosen come back: an undo may have left others aside.
        let back = self.aside.get(id).filter(|options| {
            let probe = Question {
                options: options.to_vec(),
                ..Question::default()
            };
            crossing && probe.is_true_false() == (kind == Kind::TrueFalse)
        });
        let back = back.cloned();
        let answers = if let Some(back) = back.as_ref().filter(|b| {
            b.iter()
                .any(|o| !o.text.trim().is_empty() || !o.explanation.trim().is_empty())
        }) {
            Answers::Restored(back.len())
        } else if crossing && kind == Kind::TrueFalse && written(question) > 0 {
            Answers::SetAside(written(question))
        } else if kind == Kind::Single && question.correct_count() > 1 {
            Answers::Unticked
        } else {
            Answers::Kept
        };
        let left = question.options.clone();
        let number = self.number(id);
        self.subject_gesture(Gesture::KindChanged(number, answers), Some(id), |s| {
            if let Some(q) = s.project.paper.questions.iter_mut().find(|q| q.id == id) {
                if let Some(back) = back {
                    q.options = back;
                }
                ops::set_kind(q, kind, &lang);
            }
            if crossing {
                s.aside.insert(id.to_string(), left);
            }
            if kind == Kind::Multiple {
                s.multiple.insert(id.to_string());
            } else {
                s.multiple.remove(id);
            }
        });
    }

    pub fn toggle_correct(&mut self, id: &str, index: usize) {
        let single = self
            .project
            .paper
            .question(id)
            .is_some_and(|q| self.kind(q) != Kind::Multiple);
        self.edit_question(id, Part::Ticks, |q| ops::toggle_correct(q, index, single));
        // Each tick is a step of its own.
        self.history.typing = None;
    }

    pub fn add_option(&mut self, id: &str) {
        self.question_gesture(id, Gesture::AnswerAdded, ops::add_option);
    }

    pub fn remove_option(&mut self, id: &str, index: usize) {
        self.question_gesture(id, Gesture::AnswerRemoved(index, letter(index)), |q| {
            ops::remove_option(q, index);
        });
    }

    pub fn move_option(&mut self, id: &str, index: usize, up: bool) {
        self.question_gesture(id, Gesture::AnswerMoved, |q| {
            ops::move_option(q, index, up);
        });
    }

    pub fn add_text_block(&mut self, id: &str) {
        self.question_gesture(id, Gesture::BlockAdded, |q| {
            q.body.push(Block::Text(String::new()));
        });
    }

    /// A text block holding an example formula on its own line, ready to be replaced.
    pub fn add_formula_block(&mut self, id: &str) {
        self.question_gesture(id, Gesture::BlockAdded, |q| {
            q.body.push(Block::Text(FORMULA_EXAMPLE.to_string()));
        });
    }

    pub fn add_code_block(&mut self, id: &str, language: &str) {
        let language = language.to_string();
        self.question_gesture(id, Gesture::BlockAdded, |q| {
            q.body.push(Block::Code(CodeBlock {
                language,
                ..CodeBlock::default()
            }));
        });
    }

    pub fn remove_block(&mut self, id: &str, index: usize) {
        self.question_gesture(id, Gesture::BlockRemoved(index), |q| {
            if index < q.body.len() {
                q.body.remove(index);
            }
        });
    }

    pub fn move_block(&mut self, id: &str, index: usize, up: bool) {
        self.question_gesture(id, Gesture::BlockMoved, |q| {
            ops::move_item(&mut q.body, index, up);
        });
    }

    /// Stores a dropped, pasted, chosen or recorded file and shows it in the question.
    /// `None` when the file is not an image, a sound or a video.
    pub fn add_media(&mut self, id: &str, file_name: &str, data: Vec<u8>) -> Option<String> {
        self.project.paper.question(id)?;
        let kind = MediaKind::from_path(&mcq_edit::safe_file_name(file_name))?;
        let mut added = None;
        self.gesture(Gesture::BlockAdded, |s| {
            let Some(path) = s.project.add_media(file_name, data) else {
                return;
            };
            if let Some(q) = s.project.paper.questions.iter_mut().find(|q| q.id == id) {
                q.body.push(Block::Media(Media {
                    kind,
                    path: path.clone(),
                    alt: String::new(),
                }));
            }
            added = Some(path);
        });
        added
    }

    /// Inserts a formula of the palette where the caret was in a field of the question: on its
    /// own inside a formula, between dollars elsewhere. `start` and `end` count UTF-16 units, as
    /// the browser gives them. Without a field, the formula ends the statement's last paragraph.
    /// Returns where the caret goes, in UTF-16 units, when a field took it.
    pub fn insert_formula(
        &mut self,
        id: &str,
        target: Option<(Field, usize, usize)>,
        latex: &str,
    ) -> Option<usize> {
        let mut caret = None;
        let part = match target {
            Some((Field::Answer(k), ..)) => Part::Answer(letter(k)),
            Some((Field::Explanation(k), ..)) => Part::Explanation(letter(k)),
            Some((Field::Rule, ..)) => Part::Rule,
            _ => Part::Statement,
        };
        self.edit_question(id, part, |q| {
            if let Some((field, start, end)) = target
                && let Some(text) = field.text_mut(q)
            {
                let (new_text, at) = insert_formula(text, start, end, latex);
                *text = new_text;
                caret = Some(at);
                return;
            }
            let snippet = format!("${latex}$");
            match q.body.iter_mut().rev().find_map(|b| match b {
                Block::Text(text) => Some(text),
                _ => None,
            }) {
                Some(text) if text.trim().is_empty() => *text = snippet,
                Some(text) => {
                    text.push(' ');
                    text.push_str(&snippet);
                }
                None => q.body.push(Block::Text(snippet)),
            }
        });
        caret
    }

    // ---- Themes ----

    /// Adds a theme named after the next free "New theme N" and returns its id.
    pub fn add_theme(&mut self, base_title: &str) -> String {
        let title = free_theme_title(&self.project.paper, base_title);
        let mut id = String::new();
        self.gesture(Gesture::ThemeAdded, |s| {
            id = ops::add_theme(&mut s.project.paper, &title);
        });
        id
    }

    /// Creates a theme for a question, moves the question into it, and opens its name for
    /// editing in the list.
    pub fn new_theme_for(&mut self, question_id: &str, base_title: &str) {
        let title = free_theme_title(&self.project.paper, base_title);
        self.gesture(Gesture::ThemeAdded, |s| {
            let theme = ops::add_theme(&mut s.project.paper, &title);
            ops::set_question_theme(&mut s.project.paper, question_id, &theme);
            s.renaming_theme = Some(theme);
        });
    }

    pub fn remove_theme(&mut self, theme_id: &str) {
        let title = self
            .project
            .paper
            .theme(theme_id)
            .map(|t| t.title.clone())
            .unwrap_or_default();
        self.subject_gesture(Gesture::ThemeRemoved(title), Some(theme_id), |s| {
            ops::remove_theme(&mut s.project.paper, theme_id);
        });
    }

    pub fn move_theme(&mut self, theme_id: &str, up: bool) {
        self.gesture(Gesture::ThemeMoved, |s| {
            ops::move_theme(&mut s.project.paper, theme_id, up);
        });
    }

    /// Renames a theme as typed; its id stays, results and the file refer to it.
    pub fn rename_theme(&mut self, theme_id: &str, title: &str) {
        self.typed(Some(theme_id), Part::ThemeName, |paper| {
            if let Some(theme) = paper.themes.iter_mut().find(|t| t.id == theme_id) {
                theme.title = title.to_string();
            }
        });
    }

    fn refresh_media_urls(&mut self) {
        let media = &self.project.media;
        self.media_urls.retain(|path, _| media.contains_key(path));
        for (path, data) in media {
            self.media_urls
                .entry(path.clone())
                .or_insert_with(|| format!("data:{};base64,{}", mime(path), b64::encode(data)));
        }
    }

    pub fn media_urls(&self) -> &BTreeMap<String, String> {
        &self.media_urls
    }
}

/// The letter of an answer, as the editor shows it: A for the first.
pub fn letter(index: usize) -> char {
    char::from(b'A' + u8::try_from(index % 26).unwrap_or(0))
}

/// `base`, or `base 2`, `base 3`... the first title no theme of the paper has.
fn free_theme_title(paper: &Paper, base: &str) -> String {
    let taken = |title: &str| paper.themes.iter().any(|t| t.title.trim() == title);
    if !taken(base) {
        return base.to_string();
    }
    (2..)
        .map(|n| format!("{base} {n}"))
        .find(|title| !taken(title))
        .unwrap_or_else(|| base.to_string())
}

/// The byte position of a UTF-16 offset in `text`, clamped to its end.
pub fn byte_at_utf16(text: &str, units: usize) -> usize {
    let mut seen = 0;
    for (byte, c) in text.char_indices() {
        if seen >= units {
            return byte;
        }
        seen += c.len_utf16();
    }
    text.len()
}

/// The UTF-16 offset of a byte position of `text`.
pub fn utf16_at_byte(text: &str, byte: usize) -> usize {
    text[..byte.min(text.len())].encode_utf16().count()
}

/// `text` with `latex` put in place of the selection `start..end` (UTF-16 units), and the
/// caret after it. Inside a formula the LaTeX goes in as is, spaced from its neighbours; outside,
/// between dollars.
pub fn insert_formula(text: &str, start: usize, end: usize, latex: &str) -> (String, usize) {
    let from = byte_at_utf16(text, start.min(end));
    let to = byte_at_utf16(text, start.max(end));
    let inside = mcq_math::split(text).segments.iter().any(|segment| {
        let mcq_math::Segment::Math { latex: source, .. } = segment else {
            return false;
        };
        let begin = source.as_ptr() as usize - text.as_ptr() as usize;
        (begin..=begin + source.len()).contains(&from)
    });
    let snippet = if inside {
        format!(" {latex} ")
    } else {
        format!("${latex}$")
    };
    let mut out = String::with_capacity(text.len() + snippet.len());
    out.push_str(&text[..from]);
    out.push_str(&snippet);
    let caret = utf16_at_byte(&out, out.len());
    out.push_str(&text[to..]);
    (out, caret)
}

/// The issues about one question: by id, or by a source line inside it.
/// Nothing written in the question yet: an empty statement, empty answers.
pub fn is_untouched(question: &Question) -> bool {
    question
        .body
        .iter()
        .all(|b| matches!(b, Block::Text(text) if text.trim().is_empty()))
        && question.options.iter().all(|o| o.text.trim().is_empty())
}

pub fn issues_for<'a>(paper: &Paper, issues: &'a [Issue], question_id: &str) -> Vec<&'a Issue> {
    issues
        .iter()
        .filter(|issue| match &issue.location {
            Location::Question(id) => id == question_id,
            Location::Line(line) => question_at_line(paper, *line) == Some(question_id),
            _ => false,
        })
        .collect()
}

/// Advice to enrich the correction or balance the levels: worth following, but nothing a
/// candidate trips over during the exam. Publishing counts it apart, and the paper's findings
/// sum up the advice that repeats question after question.
pub const ADVICE: [&str; 7] = [
    "NO_EXPLANATION",
    "PARTIAL_EXPLANATION",
    "NO_RULE",
    "NO_COURSE_REF",
    "LEVEL_MISSING",
    "NOT_ENOUGH_APPLY",
    "TOO_MUCH_RECALL",
];

/// The advice given question by question, summed up for the whole paper.
pub const REPEATED_ADVICE: [&str; 4] = [
    "NO_EXPLANATION",
    "PARTIAL_EXPLANATION",
    "NO_RULE",
    "NO_COURSE_REF",
];

pub fn is_advice(issue: &Issue) -> bool {
    ADVICE.contains(&issue.code)
}

/// How a finding is shown: an error, a warning (a real risk), a piece of advice (what would
/// make the correction more useful) or a plain fact.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tone {
    Error,
    Warning,
    Advice,
    Info,
}

pub fn tone(issue: &Issue) -> Tone {
    match issue.severity {
        Severity::Error => Tone::Error,
        Severity::Warning => Tone::Warning,
        Severity::Info if is_advice(issue) => Tone::Advice,
        Severity::Info => Tone::Info,
    }
}

/// The question an issue is about, when it is about one.
fn question_of<'a>(paper: &'a Paper, issue: &'a Issue) -> Option<&'a str> {
    match &issue.location {
        Location::Question(id) => paper.question(id).map(|q| q.id.as_str()),
        Location::Line(line) => question_at_line(paper, *line),
        _ => None,
    }
}

/// How many questions each repeated advice concerns, in the order of `REPEATED_ADVICE`,
/// leaving out the advice no question has.
pub fn repeated_advice(paper: &Paper, issues: &[Issue]) -> Vec<(&'static str, usize)> {
    REPEATED_ADVICE
        .iter()
        .map(|code| {
            let questions: BTreeSet<&str> = issues
                .iter()
                .filter(|issue| issue.code == *code)
                .filter_map(|issue| question_of(paper, issue))
                .collect();
            (*code, questions.len())
        })
        .filter(|(_, n)| *n > 0)
        .collect()
}

/// How many questions have at least one piece of advice.
pub fn questions_with_advice(paper: &Paper, issues: &[Issue]) -> usize {
    issues
        .iter()
        .filter(|issue| is_advice(issue))
        .filter_map(|issue| question_of(paper, issue))
        .collect::<BTreeSet<_>>()
        .len()
}

/// The issues about the paper as a whole, its themes, or lines outside any question.
pub fn paper_issues<'a>(paper: &Paper, issues: &'a [Issue]) -> Vec<&'a Issue> {
    issues
        .iter()
        .filter(|issue| match &issue.location {
            Location::Question(id) => paper.question(id).is_none(),
            Location::Line(line) => question_at_line(paper, *line).is_none(),
            _ => true,
        })
        .collect()
}

/// The most serious finding of a question, informations aside.
pub fn worst(issues: &[&Issue]) -> Option<Severity> {
    issues
        .iter()
        .map(|i| i.severity)
        .filter(|s| *s != Severity::Info)
        .min()
}

/// The question whose header is the last one at or above a source line.
fn question_at_line(paper: &Paper, line: usize) -> Option<&str> {
    paper
        .questions
        .iter()
        .filter(|q| q.line > 0 && q.line <= line)
        .max_by_key(|q| q.line)
        .map(|q| q.id.as_str())
}

/// The first words of a statement, for the question list and the class analysis: the text as
/// read, formulas as plain text (`\frac{1}{2}` as `1/2`), without the marks of bold, italics or
/// code (`**`, `__`, backticks).
pub fn summary(question: &Question, max_chars: usize) -> String {
    let text = mcq_math::readable(&question.statement_text())
        .replace("**", "")
        .replace("__", "")
        .replace('`', "");
    let flat: String = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if flat.chars().count() <= max_chars {
        flat
    } else {
        let cut: String = flat.chars().take(max_chars).collect();
        format!("{}…", cut.trim_end())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = include_str!("../../../crates/mcq-format/tests/fixtures/sample.qcm.md");

    fn studio() -> Studio {
        let mut project = Project::default();
        let issues = project.set_source(SAMPLE);
        Studio::with_issues(project, issues)
    }

    #[test]
    fn a_visual_edit_reaches_the_exported_source() {
        let mut s = studio();
        let id = s.selected.clone().expect("selection");
        s.edit_question(&id, Part::Rule, |q| q.rule = "Read twice.".into());
        let source = s.project.source();
        assert!(source.contains("RULE: Read twice."), "{source}");
    }

    #[test]
    fn multiple_stays_chosen_before_the_second_tick() {
        let mut s = studio();
        let id = s.project.paper.questions[0].id.clone();
        s.set_kind(&id, Kind::Multiple);
        let q = s.project.paper.question(&id).expect("question").clone();
        assert_eq!(s.kind(&q), Kind::Multiple);
        s.toggle_correct(&id, 1);
        assert_eq!(
            s.project.paper.question(&id).map(Question::correct_count),
            Some(2)
        );
        s.set_kind(&id, Kind::Single);
        assert_eq!(
            s.project.paper.question(&id).map(Question::correct_count),
            Some(1)
        );
        s.toggle_correct(&id, 2);
        assert_eq!(
            s.project.paper.question(&id).map(Question::correct_count),
            Some(1)
        );
    }

    #[test]
    fn media_join_the_question_and_leave_with_it() {
        let mut s = studio();
        let id = s.project.paper.questions[0].id.clone();
        let blocks = s.project.paper.questions[0].body.len();
        let path = s
            .add_media(&id, "Pasted image.PNG", vec![1, 2, 3])
            .expect("media");
        assert_eq!(path, "media/pasted-image.png");
        assert_eq!(s.project.paper.questions[0].body.len(), blocks + 1);
        assert!(s.media_urls()[&path].starts_with("data:image/png;base64,"));
        assert!(s.issues().iter().any(|i| i.code == "MEDIA_WITHOUT_ALT"));
        assert_eq!(s.add_media(&id, "notes.txt", vec![1]), None);

        s.remove_block(&id, blocks);
        assert!(!s.project.media.contains_key(&path));
        assert!(!s.media_urls().contains_key(&path));
        // Undone, the block comes back with its file.
        assert!(s.undo());
        assert_eq!(s.project.media.get(&path), Some(&vec![1, 2, 3]));
        assert!(s.media_urls().contains_key(&path));
        // Done again, the file leaves again; undone once more, it is back.
        assert!(s.redo());
        assert!(!s.project.media.contains_key(&path));
        assert!(s.undo());
        assert!(s.project.media.contains_key(&path));
    }

    #[test]
    fn removing_selects_the_previous_question_of_the_theme_and_renaming_follows() {
        let mut s = studio();
        let first = s.project.paper.questions[0].id.clone();
        let second = s.project.paper.questions[1].id.clone();
        s.select(&first);
        s.remove_question(&first);
        assert_eq!(s.selected.as_deref(), Some(second.as_str()));
        assert!(s.rename_question(&second, "renamed").is_ok());
        assert_eq!(s.selected.as_deref(), Some("renamed"));
        assert!(s.rename_question("renamed", "has space").is_err());
    }

    #[test]
    fn after_a_removal_the_selection_stays_in_the_theme() {
        let mut s = studio();
        let theme = s.project.paper.questions[0].theme_id.clone();
        let a = s.project.paper.questions[0].id.clone();
        s.add_question(&theme);
        s.add_question(&theme);
        let ids: Vec<String> = s
            .project
            .paper
            .questions
            .iter()
            .filter(|q| q.theme_id == theme)
            .map(|q| q.id.clone())
            .collect();
        let (middle, last) = (ids[ids.len() - 2].clone(), ids[ids.len() - 1].clone());
        s.select(&last);
        s.remove_question(&last);
        assert_eq!(
            s.selected.as_deref(),
            Some(middle.as_str()),
            "the one before"
        );
        assert!(ids.contains(&a));
    }

    #[test]
    fn a_removed_question_comes_back_with_undo_and_goes_again_with_redo() {
        let mut s = studio();
        let before = s.project.paper.clone();
        let id = s.project.paper.questions[1].id.clone();
        s.select(&id);
        s.remove_question(&id);
        assert_eq!(
            s.announce.as_ref().map(|a| (&a.gesture, a.undone)),
            Some((&Gesture::QuestionRemoved(2), false))
        );
        assert!(s.project.paper.question(&id).is_none());
        assert!(s.undo());
        assert_eq!(s.project.paper, before);
        assert_eq!(s.selected.as_deref(), Some(id.as_str()));
        assert!(s.announce.as_ref().is_some_and(|a| a.undone));
        assert!(s.redo());
        assert!(s.project.paper.question(&id).is_none());
        assert!(!s.redo(), "nothing more to redo");
    }

    #[test]
    fn true_or_false_over_written_answers_is_announced_and_undone() {
        let mut s = studio();
        let id = s.project.paper.questions[0].id.clone();
        let options = s.project.paper.questions[0].options.clone();
        s.set_kind(&id, Kind::TrueFalse);
        assert_eq!(s.project.paper.questions[0].options.len(), 2);
        assert!(
            s.announce
                .as_ref()
                .is_some_and(|a| a.gesture.is_destructive())
        );
        assert!(s.undo());
        assert_eq!(s.project.paper.questions[0].options, options);
    }

    #[test]
    fn typing_is_one_step_and_a_gesture_after_it_another() {
        let mut s = studio();
        let id = s.project.paper.questions[0].id.clone();
        let original = s.project.paper.questions[0].rule.clone();
        for rule in ["R", "Ru", "Rul", "Rule"] {
            s.edit_question(&id, Part::Rule, |q| q.rule = rule.into());
        }
        assert_eq!(s.announce, None, "typing is not announced");
        s.add_option(&id);
        let count = s.project.paper.questions[0].options.len();
        assert!(s.undo());
        assert_eq!(s.project.paper.questions[0].options.len(), count - 1);
        assert_eq!(s.project.paper.questions[0].rule, "Rule");
        assert!(s.undo());
        assert_eq!(s.project.paper.questions[0].rule, original);
        // A gesture that changes nothing leaves no step.
        s.move_question(&s.project.paper.questions[0].id.clone(), true);
        assert!(!s.can_undo());
    }

    #[test]
    fn moves_duplicates_and_themes_are_undone() {
        let mut s = studio();
        let before = s.project.paper.clone();
        let id = s.project.paper.questions[0].id.clone();
        s.duplicate_question(&id);
        s.move_question(&id, false);
        let theme = s.add_theme("New theme");
        s.set_question_theme(&id, &theme);
        s.set_question_theme(&id, &before.questions[0].theme_id);
        s.remove_theme(&theme);
        while s.undo() {}
        assert_eq!(s.project.paper, before);
    }

    #[test]
    fn a_new_theme_from_the_editor_takes_the_question_and_opens_its_name() {
        let mut s = studio();
        let id = s.project.paper.questions[0].id.clone();
        s.new_theme_for(&id, "New theme");
        s.new_theme_for(&id, "New theme");
        let theme = s.renaming_theme.clone().expect("being renamed");
        assert_eq!(
            s.project.paper.theme(&theme).map(|t| t.title.as_str()),
            Some("New theme 2")
        );
        assert_eq!(
            s.project.paper.question(&id).map(|q| q.theme_id.as_str()),
            Some(theme.as_str())
        );
        s.rename_theme(&theme, "Equations");
        assert_eq!(
            s.project.paper.theme(&theme).map(|t| t.title.as_str()),
            Some("Equations")
        );
    }

    #[test]
    fn issues_land_on_their_question() {
        let mut s = studio();
        let id = s.project.paper.questions[0].id.clone();
        s.edit_question(&id, Part::Ticks, |q| {
            q.options.iter_mut().for_each(|o| o.is_correct = false)
        });
        let issues = s.issues();
        let mine = issues_for(&s.project.paper, &issues, &id);
        assert!(mine.iter().any(|i| i.code == "NO_CORRECT_OPTION"));
        assert_eq!(worst(&mine), Some(Severity::Error));
        assert!(
            paper_issues(&s.project.paper, &issues)
                .iter()
                .all(|i| i.code != "NO_CORRECT_OPTION")
        );
    }

    #[test]
    fn summaries_are_short_and_read_formulas() {
        let q = Question {
            body: vec![Block::Text("Which   of these\nis a fruit?".into())],
            ..Question::default()
        };
        assert_eq!(summary(&q, 100), "Which of these is a fruit?");
        assert_eq!(summary(&q, 8), "Which of…");
        let q = Question {
            body: vec![Block::Text(
                r"Combien vaut $\frac{1}{2} + \frac{1}{3}$ ?".into(),
            )],
            ..Question::default()
        };
        assert_eq!(summary(&q, 100), "Combien vaut 1/2 + 1/3 ?");
    }

    #[test]
    fn formulas_go_where_the_caret_was() {
        // Outside a formula: between dollars, the caret after it.
        let (text, caret) = insert_formula("Solve  now", 6, 6, r"\frac{1}{2}");
        assert_eq!(text, r"Solve $\frac{1}{2}$ now");
        assert_eq!(caret, 19);
        // Inside one: as is.
        let (text, _) = insert_formula("$x = 2$", 4, 4, r"\times");
        assert_eq!(text, r"$x = \times  2$");
        // A selection is replaced; UTF-16 offsets count "é" once.
        let (text, _) = insert_formula("é abc", 2, 5, r"\pi");
        assert_eq!(text, r"é $\pi$");
        assert_eq!(Field::parse("x-2"), Some(Field::Explanation(2)));
        assert_eq!(Field::parse(&Field::Block(3).name()), Some(Field::Block(3)));
        assert_eq!(Field::parse("q-1"), None);
    }

    #[test]
    fn the_palette_fills_the_last_paragraph_without_a_field() {
        let mut s = studio();
        let id = s.project.paper.questions[0].id.clone();
        s.add_text_block(&id);
        s.insert_formula(&id, None, r"\sqrt{2}");
        let last = s.project.paper.questions[0].body.last().cloned();
        assert_eq!(last, Some(Block::Text(r"$\sqrt{2}$".into())));
        let caret = s.insert_formula(&id, Some((Field::Rule, 0, 0)), r"\pi");
        assert_eq!(caret, Some(5));
        assert!(s.project.paper.questions[0].rule.starts_with(r"$\pi$"));
    }

    /// V1 R1: a type clicked on one question after typing in another is its own step; one
    /// Ctrl+Z gives back the type and leaves the other question's text alone.
    #[test]
    fn one_undo_takes_back_one_gesture_on_its_own_question() {
        let mut s = studio();
        let (q1, q2) = (
            s.project.paper.questions[0].id.clone(),
            s.project.paper.questions[1].id.clone(),
        );
        s.select(&q2);
        let written = s.project.paper.questions[1].options[1].explanation.clone();
        s.edit_question(&q2, Part::Answer('A'), |q| {
            q.options[0].text = "Typed".into()
        });
        s.edit_question(&q2, Part::Explanation('B'), |q| {
            q.options[1].explanation = "Because".into();
        });
        s.select(&q1);
        s.set_kind(&q1, Kind::Multiple);
        assert!(s.undo());
        assert_ne!(
            s.kind(s.project.paper.question(&q1).expect("q1")),
            Kind::Multiple
        );
        let typed = s.project.paper.question(&q2).expect("q2");
        assert_eq!(typed.options[0].text, "Typed");
        assert_eq!(typed.options[1].explanation, "Because");
        // The next undo takes back the explanation only, opens its question and names it.
        assert!(s.undo());
        let typed = s.project.paper.question(&q2).expect("q2");
        assert_eq!(typed.options[0].text, "Typed");
        assert_eq!(typed.options[1].explanation, written);
        assert_eq!(s.selected.as_deref(), Some(q2.as_str()));
        let said = crate::texts::FR.announce(s.announce.as_ref().expect("told"));
        assert_eq!(said, "Annulé : saisie de l'explication B, question 2.");
    }

    /// V1-04, V2: true or false sets the written answers aside; the earlier type brings them
    /// back, whatever was clicked in between.
    #[test]
    fn true_or_false_sets_the_answers_aside_and_the_earlier_type_brings_them_back() {
        let mut s = studio();
        let id = s.project.paper.questions[0].id.clone();
        let options = s.project.paper.questions[0].options.clone();
        s.set_kind(&id, Kind::TrueFalse);
        let told = s.announce.clone().expect("told");
        assert!(matches!(
            told.gesture,
            Gesture::KindChanged(1, Answers::SetAside(n)) if n == options.len()
        ));
        assert!(crate::texts::EN.announce(&told).contains("set aside"));
        s.edit_question(&id, Part::Explanation('A'), |q| {
            q.options[0].explanation = "True because".into();
        });
        s.set_kind(&id, Kind::Single);
        assert_eq!(s.project.paper.questions[0].options, options);
        assert!(matches!(
            s.announce.as_ref().map(|a| &a.gesture),
            Some(Gesture::KindChanged(1, Answers::Restored(_)))
        ));
        // And true or false again finds its own explanation.
        s.set_kind(&id, Kind::TrueFalse);
        assert_eq!(
            s.project.paper.questions[0].options[0].explanation,
            "True because"
        );
    }

    /// The banner stays through later steps, and its Undo gives back only what it took away.
    #[test]
    fn the_banner_takes_back_its_gesture_after_other_steps() {
        let mut s = studio();
        let removed = s.project.paper.questions[1].id.clone();
        let other = s.project.paper.questions[0].id.clone();
        s.remove_question(&removed);
        s.edit_question(&other, Part::Rule, |q| q.rule = "Kept".into());
        assert!(
            s.announce
                .as_ref()
                .is_some_and(|a| a.gesture == Gesture::QuestionRemoved(2) && !a.undone),
            "still told"
        );
        assert!(s.take_back());
        assert_eq!(s.project.paper.questions[1].id, removed);
        assert_eq!(
            s.project.paper.question(&other).map(|q| q.rule.as_str()),
            Some("Kept")
        );
        assert_eq!(
            crate::texts::EN.announce(s.announce.as_ref().expect("told")),
            "Question 2 restored."
        );
        // Ctrl+Z after it removes the question again, the rule stays.
        assert!(s.undo());
        assert!(s.project.paper.question(&removed).is_none());
        assert_eq!(
            s.project.paper.question(&other).map(|q| q.rule.as_str()),
            Some("Kept")
        );
    }
}
