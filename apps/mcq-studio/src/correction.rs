//! The Correct space's state, without any screen: the package and its answer key, the copies
//! opened with the teacher's identity, files waiting for that identity, and files refused.
//!
//! The sealed files are kept as they came, so the session can stay in the browser and come back
//! after a reload: a sealed copy or package still opens with the teacher's identity only, so
//! keeping it on the device exposes nothing. Several versions of a paper can be in at once (a
//! paper published again after a correction): the copies are marked with the one they answer.

use std::borrow::Cow;
use std::collections::BTreeMap;
use std::rc::Rc;

use mcq_analysis::sheet::{RevisionSheet, revision_sheet};
use mcq_analysis::timeline::{Timeline, timeline_with};
use mcq_analysis::{Adjustment, Copy, Decision, Report, analyse_with};
use mcq_crypto::{Error, Identity, KeyUnlock};
use mcq_edit::qcmz;
use mcq_model::Paper;
use mcq_player::{b64, sealed_text};

use crate::host::Collected;

/// What a decision on a question changed: the class mean before it, and the marks it moved.
#[derive(Debug, Clone, PartialEq)]
pub struct Effect {
    pub question: String,
    pub mean: f64,
    pub changes: Vec<mcq_analysis::MarkChange>,
}

/// A published package with its answer key, opened by its teacher.
#[derive(Debug, Clone, PartialEq)]
pub struct Package {
    pub file_name: String,
    pub paper_id: [u8; 16],
    pub key: Paper,
    /// The package itself, shared: its mode and end code are read from it on demand.
    pub bytes: Rc<[u8]>,
}

/// The last package published from this browser, kept so that Correct opens on it without asking
/// for the file again. The package is the published file itself: its answer key still opens with
/// the teacher's identity only.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeptPaper {
    pub file_name: String,
    pub title: String,
    pub package: Vec<u8>,
}

impl KeptPaper {
    /// One line per field, each in base 64: a title may hold any character.
    pub fn encode(&self) -> String {
        [
            self.file_name.as_bytes(),
            self.title.as_bytes(),
            self.package.as_slice(),
        ]
        .map(b64::encode)
        .join("\n")
    }

    /// What `encode` gave; `None` for anything else, so a damaged record is simply ignored.
    pub fn decode(text: &str) -> Option<Self> {
        let mut fields = text.split('\n').map(b64::decode);
        let file_name = String::from_utf8(fields.next()??).ok()?;
        let title = String::from_utf8(fields.next()??).ok()?;
        let package = fields.next()??;
        (fields.next().is_none() && is_package(&package)).then_some(Self {
            file_name,
            title,
            package,
        })
    }
}

/// Why a file was not taken.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refusal {
    /// Neither a package nor a copy.
    Unknown,
    /// A package or a copy for another teacher's identity.
    NotYours,
    /// The same copy, already in.
    AlreadyIn,
    /// A damaged or forged file.
    Damaged,
    /// An archive or a text that holds no copy.
    NoCopy,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Correction {
    /// The package the copies are marked with: of all the packages in, the one most copies
    /// answer (the latest loaded on a tie).
    pub package: Option<Package>,
    /// The other packages in, kept aside: another publication of the paper, or another paper.
    pub others: Vec<Package>,
    pub copies: Vec<Copy>,
    /// Each opened copy's sealed file, by copy id, for the session kept in the browser.
    sealed: Vec<(String, String, Rc<[u8]>)>,
    /// Files received before the identity was unlocked, opened as soon as it is.
    pending: Vec<(String, Vec<u8>)>,
    /// The copy each attempt of the exam room gave, by the attempt's name there.
    desks: BTreeMap<String, String>,
    /// Files that were waiting and that the key unlocked since does not open: another teacher's
    /// work on a shared computer. Kept with the session, never refused, and tried again with the
    /// next key unlocked.
    foreign: Vec<(String, Vec<u8>)>,
    pub refused: Vec<(String, Refusal)>,
    /// The teacher's decisions on questions, applied at once to every mark.
    pub adjustments: Vec<Adjustment>,
    /// The sample class: opened with the public sample identity, never kept in the browser, and
    /// no identity card to show.
    pub sample: bool,
    /// The paper of the exam room: the analysis is about it alone, whatever other copies are in,
    /// until a file is added by hand.
    focus: Option<[u8; 16]>,
    /// The session kept in the browser was read back (or there was none): from then on, every
    /// change is kept.
    pub restored: bool,
}

/// First line of a session kept in the browser, with its format version.
const SESSION_HEADER: &str = "mcq-correction 1";

impl Correction {
    pub fn pending(&self) -> usize {
        self.pending.len()
    }

    /// The copies among the files waiting for the identity.
    pub fn pending_copies(&self) -> usize {
        self.pending.iter().filter(|(_, b)| is_copy(b)).count()
    }

    /// The files kept for another teacher's key (see `foreign`).
    pub fn foreign(&self) -> usize {
        self.foreign.len()
    }

    /// True while something is open with the identity: a package, a copy, or files set aside
    /// for another key.
    pub fn is_open(&self) -> bool {
        self.package.is_some()
            || !self.others.is_empty()
            || !self.copies.is_empty()
            || !self.foreign.is_empty()
    }

    /// The key is locked again: everything opened goes back to its sealed file, waiting for the
    /// next key unlocked, the decisions kept. The session kept in the browser holds the same
    /// files, so nothing is lost and nothing readable stays on screen.
    pub fn lock(&mut self) {
        if self.sample {
            return;
        }
        let mut sealed: Vec<(String, Vec<u8>)> = Vec::new();
        for p in self.others.drain(..).chain(self.package.take()) {
            sealed.push((p.file_name, p.bytes.to_vec()));
        }
        for (_, name, bytes) in self.sealed.drain(..) {
            sealed.push((name, bytes.to_vec()));
        }
        sealed.append(&mut self.pending);
        sealed.append(&mut self.foreign);
        self.pending = sealed;
        self.copies.clear();
        self.refused.clear();
    }

    /// The paper the analysis is about from now on.
    pub fn focus(&mut self, paper_id: [u8; 16]) {
        self.focus = Some(paper_id);
        self.settle();
    }

    /// A copy the exam room received: one already in is nothing to tell. The room knows whose
    /// attempt it is, so two students of one name stay two.
    pub fn collect(&mut self, copy: Collected, identity: Option<&Identity>) {
        match identity {
            Some(identity) => {
                self.open(&copy.file_name, copy.sealed, Some(&copy.desk), identity);
            }
            None => self.pending.push((copy.file_name, copy.sealed)),
        }
    }

    /// Takes a dropped or chosen file: a package (`.mcqpack`), a copy (`.mcqres`), or copies
    /// together: a `.zip` as school platforms make them, or text pasted from messages.
    pub fn add_file(&mut self, name: &str, bytes: Vec<u8>, identity: Option<&Identity>) {
        if let Some(files) = unpack(name, &bytes) {
            if files.is_empty() {
                self.refused.push((name.to_string(), Refusal::NoCopy));
            }
            for (name, bytes) in files {
                self.add_file(&name, bytes, identity);
            }
            return;
        }
        if is_copy(&bytes) {
            self.focus = None;
        }
        match identity {
            Some(identity) => {
                if let Some((refusal, _)) = self.open(name, bytes, None, identity) {
                    self.refused.push((name.to_string(), refusal));
                }
            }
            None if is_package(&bytes) || is_copy(&bytes) => {
                self.pending.push((name.to_string(), bytes));
            }
            None => self.refused.push((name.to_string(), Refusal::Unknown)),
        }
    }

    /// A package waits for the identity.
    pub fn package_pending(&self) -> bool {
        self.pending.iter().any(|(_, bytes)| is_package(bytes))
    }

    /// Takes the last published paper by default: only when no package is in or on its way, and
    /// not again once it was refused (another teacher's identity), so nothing piles up.
    pub fn take_kept(&mut self, kept: &KeptPaper, identity: Option<&Identity>) {
        let refused = self.refused.iter().any(|(name, _)| *name == kept.file_name);
        if self.package.is_none() && !self.package_pending() && !refused {
            self.add_file(&kept.file_name, kept.package.clone(), identity);
        }
    }

    /// True when the kept paper is among the files waiting for the identity: its title can be
    /// said before the key opens it. Another package waiting is not the kept one.
    pub fn waits_for(&self, kept: &KeptPaper) -> bool {
        let Ok(paper_id) = mcq_crypto::inspect(&kept.package).map(|h| h.paper_id) else {
            return false;
        };
        self.pending.iter().any(|(_, bytes)| {
            is_package(bytes) && mcq_crypto::inspect(bytes).is_ok_and(|h| h.paper_id == paper_id)
        })
    }

    /// True when the paper in use is the kept one (same published paper).
    pub fn holds(&self, kept: &KeptPaper) -> bool {
        let paper_id = mcq_crypto::inspect(&kept.package).map(|h| h.paper_id);
        self.package
            .as_ref()
            .is_some_and(|p| paper_id.is_ok_and(|id| id == p.paper_id))
    }

    /// True when the kept paper is in, in use or kept aside.
    pub fn knows(&self, kept: &KeptPaper) -> bool {
        let Ok(paper_id) = mcq_crypto::inspect(&kept.package).map(|h| h.paper_id) else {
            return false;
        };
        self.package
            .iter()
            .chain(&self.others)
            .any(|p| p.paper_id == paper_id)
    }

    /// Opens the files that were waiting for the identity, and those set aside for another key;
    /// what this key does not open is set aside again, not refused.
    pub fn open_pending(&mut self, identity: &Identity) {
        let mut waiting = std::mem::take(&mut self.pending);
        waiting.append(&mut self.foreign);
        for (name, bytes) in waiting {
            self.take_back(name, bytes, identity);
        }
    }

    /// A file of the session, opened with `identity`: another teacher's is set aside, not
    /// refused, so locking and changing keys on a shared computer loses nobody's work.
    fn take_back(&mut self, name: String, bytes: Vec<u8>, identity: &Identity) {
        match self.open(&name, bytes, None, identity) {
            Some((Refusal::NotYours, bytes)) => self.foreign.push((name, bytes)),
            Some((refusal, _)) => self.refused.push((name, refusal)),
            None => {}
        }
    }

    /// Opens one file with the identity; the reason and the file back when it is not taken.
    fn open(
        &mut self,
        name: &str,
        bytes: Vec<u8>,
        desk: Option<&str>,
        identity: &Identity,
    ) -> Option<(Refusal, Vec<u8>)> {
        let refusal = |e: Error| match e {
            Error::WrongSecret => Refusal::NotYours,
            Error::WrongKind => Refusal::Unknown,
            _ => Refusal::Damaged,
        };
        if is_package(&bytes) {
            let opened = mcq_crypto::inspect(&bytes).and_then(|header| {
                mcq_crypto::open_answer_key(&bytes, KeyUnlock::Teacher(identity))
                    .map(|key| (header, key))
            });
            match opened {
                Ok((header, key)) => {
                    self.take_package(Package {
                        file_name: name.to_string(),
                        paper_id: header.paper_id,
                        key,
                        bytes: Rc::from(bytes),
                    });
                    None
                }
                Err(e) => Some((refusal(e), bytes)),
            }
        } else if is_copy(&bytes) {
            match mcq_crypto::open_result(&bytes, identity) {
                Ok((_, copy_id)) if self.copies.iter().any(|c| c.copy_id == copy_id) => {
                    if let Some(desk) = desk {
                        self.desks.insert(desk.to_string(), copy_id);
                    }
                    Some((Refusal::AlreadyIn, bytes))
                }
                Ok((submission, copy_id)) => {
                    // One attempt received twice (a room's draft then the copy, a file saved
                    // again) stays one student: the version that goes furthest is kept.
                    let known = desk.and_then(|d| self.desks.get(d)).cloned();
                    let twin = self.copies.iter().position(|c| match (&known, desk) {
                        (Some(id), _) => c.copy_id == *id,
                        // Another student's of the room, whatever the name on it.
                        (None, Some(_)) if self.desks.values().any(|id| *id == c.copy_id) => false,
                        _ => mcq_analysis::same_attempt(&c.submission, &submission),
                    });
                    if let Some(k) = twin {
                        let old = &self.copies[k];
                        if old.submission.log.len() >= submission.log.len() {
                            return Some((Refusal::AlreadyIn, bytes));
                        }
                        let old_id = old.copy_id.clone();
                        for id in self.desks.values_mut().filter(|id| **id == old_id) {
                            id.clone_from(&copy_id);
                        }
                        self.sealed.retain(|(id, _, _)| *id != old_id);
                        self.copies.remove(k);
                    }
                    if let Some(desk) = desk {
                        self.desks.insert(desk.to_string(), copy_id.clone());
                    }
                    self.sealed
                        .push((copy_id.clone(), name.to_string(), Rc::from(bytes)));
                    self.copies.push(Copy {
                        submission,
                        copy_id,
                    });
                    self.settle();
                    None
                }
                Err(e) => Some((refusal(e), bytes)),
            }
        } else {
            Some((Refusal::Unknown, bytes))
        }
    }

    /// A new package is the one in use, the previous one kept aside; the same publication loaded
    /// again replaces itself. Then the copies decide.
    fn take_package(&mut self, package: Package) {
        self.others.retain(|p| p.paper_id != package.paper_id);
        match self.package.take() {
            Some(old) if old.paper_id != package.paper_id => self.others.push(old),
            _ => {}
        }
        self.package = Some(package);
        self.settle();
    }

    /// Copies that answer the package with this id.
    pub fn copies_for(&self, paper_id: [u8; 16]) -> usize {
        self.copies
            .iter()
            .filter(|c| c.submission.paper_id == paper_id)
            .count()
    }

    /// The package in use is the one most copies answer: a paper published again after the
    /// copies were handed in never takes their place.
    fn settle(&mut self) {
        let Some(current) = self.package.as_ref() else {
            return;
        };
        if let Some(paper_id) = self.focus {
            if current.paper_id != paper_id
                && let Some(k) = self.others.iter().position(|p| p.paper_id == paper_id)
            {
                let chosen = self.others.remove(k);
                self.others.extend(self.package.replace(chosen));
            }
            return;
        }
        let mut best = self.copies_for(current.paper_id);
        let mut pick = None;
        for (k, other) in self.others.iter().enumerate() {
            let count = self.copies_for(other.paper_id);
            if count > best {
                best = count;
                pick = Some(k);
            }
        }
        if let Some(k) = pick {
            let chosen = self.others.remove(k);
            if let Some(old) = self.package.replace(chosen) {
                self.others.push(old);
            }
        }
    }

    /// Removes a package kept aside.
    pub fn drop_other(&mut self, paper_id: [u8; 16]) {
        self.others.retain(|p| p.paper_id != paper_id);
    }

    /// Removes the copies, the files waiting and refused, and the decisions; the packages stay.
    pub fn clear_copies(&mut self) {
        self.copies.clear();
        self.sealed.clear();
        self.pending.retain(|(_, bytes)| is_package(bytes));
        self.refused.clear();
        self.adjustments.clear();
    }

    /// The analysis, once a package and at least one copy are in.
    pub fn report(&self) -> Option<Report> {
        let package = self.package.as_ref()?;
        let copies = self.counted();
        (!copies.is_empty())
            .then(|| analyse_with(&package.key, package.paper_id, &copies, &self.adjustments))
    }

    /// The copies the analysis reads: all of them, or the room's alone.
    fn counted(&self) -> Cow<'_, [Copy]> {
        match self.focus {
            Some(paper_id) => self
                .copies
                .iter()
                .filter(|c| c.submission.paper_id == paper_id)
                .cloned()
                .collect(),
            None => Cow::Borrowed(&self.copies),
        }
    }

    /// Records a decision about a question, replacing any earlier one on it.
    pub fn decide(&mut self, adjustment: Adjustment) {
        self.undo(&adjustment.question);
        self.adjustments.push(adjustment);
    }

    /// Drops the decision about a question: it is graded with its key again.
    pub fn undo(&mut self, question: &str) {
        self.adjustments.retain(|a| a.question != question);
    }

    /// The class mean as it was before the decision on `question`, every other decision kept:
    /// what the decision changed.
    pub fn mean_without(&self, question: &str) -> Option<f64> {
        self.report_without(question)?.mean_mark
    }

    /// The report as it was before the decision on `question`, every other decision kept.
    pub fn report_without(&self, question: &str) -> Option<Report> {
        let package = self.package.as_ref()?;
        let others: Vec<Adjustment> = self
            .adjustments
            .iter()
            .filter(|a| a.question != question)
            .cloned()
            .collect();
        Some(analyse_with(
            &package.key,
            package.paper_id,
            &self.counted(),
            &others,
        ))
    }

    /// What each decision in force changed: the class mean before it, and the marks it moved.
    pub fn effects(&self) -> Vec<Effect> {
        let Some(now) = self.report() else {
            return Vec::new();
        };
        self.adjustments
            .iter()
            .filter_map(|a| {
                let was = self.report_without(&a.question)?;
                Some(Effect {
                    question: a.question.clone(),
                    mean: was.mean_mark?,
                    changes: mcq_analysis::mark_changes(&was, &now),
                })
            })
            .collect()
    }

    /// The revision sheet of the student whose copy has this id.
    pub fn sheet(&self, report: &Report, copy_id: &str) -> Option<RevisionSheet> {
        let package = self.package.as_ref()?;
        let student = report.students.iter().find(|s| s.copy_id == copy_id)?;
        let copy = self.copies.iter().find(|c| c.copy_id == copy_id)?;
        Some(revision_sheet(&package.key, report, student, copy))
    }

    /// The revision sheets to print for the class, in the order of the marks: a copy with
    /// nothing to review needs no page.
    pub fn sheets(&self, report: &Report) -> Vec<RevisionSheet> {
        report
            .students
            .iter()
            .filter_map(|s| self.sheet(report, &s.copy_id))
            .filter(|sheet| !sheet.mistakes.is_empty())
            .collect()
    }

    /// The timeline of the copy with this copy_id, judged with the key in force.
    pub fn timeline(&self, report: &Report, copy_id: &str) -> Option<(String, Timeline)> {
        let package = self.package.as_ref()?;
        let copy = self.copies.iter().find(|c| c.copy_id == copy_id)?;
        let (key, applied) = mcq_analysis::decision::apply(&package.key, &report.adjustments);
        Some((
            copy.submission.student_name.clone(),
            timeline_with(&key, &applied, &copy.submission),
        ))
    }

    /// The session to keep in the browser: every sealed file in (packages, copies, files waiting
    /// for the identity or set aside for another key) and the decisions. Empty when there is nothing to keep.
    pub fn session(&self) -> String {
        let mut lines = Vec::new();
        let file = |name: &str, bytes: &[u8]| {
            format!(
                "F\t{}\t{}",
                b64::encode(name.as_bytes()),
                b64::encode(bytes)
            )
        };
        for p in self.others.iter().chain(&self.package) {
            lines.push(file(&p.file_name, &p.bytes));
        }
        for (_, name, bytes) in &self.sealed {
            lines.push(file(name, bytes));
        }
        for (name, bytes) in self.pending.iter().chain(&self.foreign) {
            lines.push(file(name, bytes));
        }
        for a in &self.adjustments {
            let (kind, options) = match &a.decision {
                Decision::Neutralize => ("N", &[][..]),
                Decision::Rekey(options) => ("R", options.as_slice()),
                Decision::AcceptAlso(options) => ("A", options.as_slice()),
            };
            let options: Vec<String> = options.iter().map(|o| b64::encode(o.as_bytes())).collect();
            lines.push(format!(
                "D\t{kind}\t{}\t{}",
                b64::encode(a.question.as_bytes()),
                options.join(",")
            ));
        }
        if lines.is_empty() {
            return String::new();
        }
        if let Some(paper_id) = self.focus {
            lines.push(format!("P\t{}", b64::encode(&paper_id)));
        }
        lines.insert(0, SESSION_HEADER.to_string());
        lines.join("\n")
    }

    /// Takes back a session kept by `session`, on top of what is already in: its files go
    /// through the usual door (waiting for the identity if need be), a copy already in is not
    /// reported again, and its decisions apply when none was taken since. A damaged record is
    /// ignored line by line. Marks the session as restored either way.
    pub fn restore(&mut self, text: &str, identity: Option<&Identity>) {
        self.restored = true;
        let mut lines = text.split('\n');
        if lines.next() != Some(SESSION_HEADER) {
            return;
        }
        let before = self.refused.len();
        let mut decisions = Vec::new();
        // A room opened since then has the last word.
        let mut focus = self.focus;
        let text = |field: &str| b64::decode(field).and_then(|b| String::from_utf8(b).ok());
        for line in lines {
            let fields: Vec<&str> = line.split('\t').collect();
            match fields.as_slice() {
                ["F", name, bytes] => {
                    if let (Some(name), Some(bytes)) = (text(name), b64::decode(bytes)) {
                        match identity {
                            Some(identity) => self.take_back(name, bytes, identity),
                            None => self.add_file(&name, bytes, None),
                        }
                    }
                }
                ["P", paper] => {
                    focus = b64::decode(paper).and_then(|id| id.try_into().ok());
                }
                ["D", kind, question, options] => {
                    let Some(question) = text(question) else {
                        continue;
                    };
                    let options: Option<Vec<String>> = options
                        .split(',')
                        .filter(|o| !o.is_empty())
                        .map(text)
                        .collect();
                    let decision = match (*kind, options) {
                        ("N", _) => Decision::Neutralize,
                        ("R", Some(options)) => Decision::Rekey(options),
                        ("A", Some(options)) => Decision::AcceptAlso(options),
                        _ => continue,
                    };
                    decisions.push(Adjustment { question, decision });
                }
                _ => {}
            }
        }
        self.focus = self.focus.or(focus);
        self.settle();
        // A copy already in came back with the session: nothing to tell.
        let mut k = before;
        while k < self.refused.len() {
            if self.refused[k].1 == Refusal::AlreadyIn {
                self.refused.remove(k);
            } else {
                k += 1;
            }
        }
        if self.adjustments.is_empty() {
            self.adjustments = decisions;
        }
    }
}

fn is_package(bytes: &[u8]) -> bool {
    bytes.starts_with(b"MCQP")
}

fn is_copy(bytes: &[u8]) -> bool {
    bytes.starts_with(b"MCQR")
}

/// True for the files the Correct space takes.
pub fn is_correction_file(name: &str, bytes: &[u8]) -> bool {
    let name = name.to_ascii_lowercase();
    // An archive or a text is one when it holds a copy: a paper's folder comes as a zip too.
    name.ends_with(".mcqpack")
        || name.ends_with(".mcqres")
        || unpack(&name, bytes).is_some_and(|files| !files.is_empty())
}

/// The copies held together by one file, or `None` for a file that is itself a package or a copy
/// (or neither, which its name then tells).
fn unpack(name: &str, bytes: &[u8]) -> Option<Vec<(String, Vec<u8>)>> {
    if bytes.starts_with(b"PK\x03\x04") {
        return Some(
            qcmz::unzip(bytes)
                .unwrap_or_default()
                .into_iter()
                .filter(|(_, bytes)| is_package(bytes) || is_copy(bytes))
                .collect(),
        );
    }
    let text = std::str::from_utf8(bytes).ok()?;
    if !sealed_text::holds(text) {
        return None;
    }
    // One cut short goes on as a damaged copy, so the teacher is told.
    let copies = sealed_text::find(text).into_iter().enumerate();
    Some(
        copies
            .map(|(k, bytes)| {
                (
                    format!("{name} ({})", k + 1),
                    bytes.unwrap_or_else(|| b"MCQR".to_vec()),
                )
            })
            .collect(),
    )
}
