//! The screens' content, as functions of plain data: no state, no platform, so tests render
//! them to HTML and check what a student would see.

use std::collections::BTreeMap;

use dioxus::prelude::*;
use mcq_crypto::{OpeningKind, PackageHeader};
use mcq_engine::{PaceGauge, Session, SessionItem, TickGap, TimeStatus, format_duration};
use mcq_model::{Block, CodeBlock, CodeTokens, MediaKind, Paper, Question, TimeExtension};

use mcq_format::binary::{CODE_TOKENS_FILE, decode_code_tokens};
use mcq_math::{FORMULAS_FILE, Formulas};

use crate::icon::{Glyph, Icon, IconButton};
use crate::texts::Texts;
use crate::{b64, markdown};

/// A paper opened with its code: the student copy, its media, its coloured code and formulas.
pub struct Opened {
    pub header: PackageHeader,
    pub paper: Paper,
    /// Media path to `data:` URL.
    pub media: BTreeMap<String, String>,
    pub tokens: Vec<CodeTokens>,
    pub formulas: Formulas,
}

impl Opened {
    /// Opens a package with the code or phrase the student typed.
    pub fn from_package(bytes: &[u8], secret: &str) -> Result<Self, mcq_crypto::Error> {
        let student = mcq_crypto::open(bytes, secret)?;
        let mut media = BTreeMap::new();
        let mut tokens = Vec::new();
        let mut formulas = Formulas::default();
        for entry in student.media {
            if entry.path == CODE_TOKENS_FILE {
                tokens = decode_code_tokens(&entry.data).unwrap_or_default();
            } else if entry.path == FORMULAS_FILE {
                formulas =
                    Formulas::from_package(mcq_math::decode(&entry.data).unwrap_or_default());
            } else {
                let url = format!(
                    "data:{};base64,{}",
                    mime(&entry.path),
                    b64::encode(&entry.data)
                );
                media.insert(entry.path, url);
            }
        }
        Ok(Opened {
            header: student.header,
            paper: student.paper,
            media,
            tokens,
            formulas,
        })
    }

    pub fn content(&self) -> Content<'_> {
        Content {
            paper: &self.paper,
            media: &self.media,
            tokens: &self.tokens,
            formulas: &self.formulas,
        }
    }
}

/// What the opening screen tells of a package before it is opened, so a student holding two
/// packages knows which one this is. The mode is always readable from the header; the title
/// only when the paper opens without a secret, or when this device noted it with a copy.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Cover {
    pub title: Option<String>,
    /// The paper's time limit in minutes (0: none), known with an open paper only.
    pub minutes: Option<u32>,
    /// The file the student chose, the one name left when the title is sealed.
    pub file: Option<String>,
}

impl Cover {
    /// WHY no title in the header: a sealed exam keeps everything but its mode until its code
    /// is given; the title noted with an unfinished copy on this device stands in for it.
    pub fn read(
        bytes: &[u8],
        header: &PackageHeader,
        noted_title: Option<String>,
        file: Option<String>,
    ) -> Cover {
        let paper = (header.opening == OpeningKind::Open)
            .then(|| mcq_crypto::open(bytes, "").ok())
            .flatten()
            .map(|p| p.paper);
        let title = paper
            .as_ref()
            .map(|p| p.title.clone())
            .or(noted_title)
            .filter(|t| !t.trim().is_empty());
        Cover {
            title,
            minutes: paper.map(|p| p.duration_minutes),
            file: file.filter(|f| !f.trim().is_empty()),
        }
    }
}

/// The mode of a package, the same pill wherever a package is named: a lock and "EXAM" in
/// amber, a book and "PRACTICE" in blue.
pub fn mode_badge(practice: bool, exam_word: &str, practice_word: &str) -> Element {
    let (class, icon, word) = if practice {
        ("mode-badge mode-practice", Icon::Book, practice_word)
    } else {
        ("mode-badge mode-exam", Icon::Lock, exam_word)
    };
    rsx! {
        span { class: "{class}", Glyph { icon } "{word}" }
    }
}

/// The head of the opening screen: the paper's title (or that it is sealed), its mode, its
/// duration when known and the file it came from.
pub fn package_cover(cover: &Cover, practice: bool, t: &'static Texts) -> Element {
    let duration = cover.minutes.map(|m| {
        let d = if m == 0 {
            t.no_limit.to_string()
        } else {
            format!("{m} {}", t.minutes)
        };
        crate::texts::fill(t.cover_duration, &[("duration", d)])
    });
    let file = cover
        .file
        .as_ref()
        .map(|f| crate::texts::fill(t.cover_file, &[("file", f.clone())]));
    rsx! {
        div { class: "cover",
            div { class: "cover-head",
                if let Some(title) = cover.title.as_ref() {
                    h1 { "{title}" }
                } else {
                    h1 { class: "sealed", Glyph { icon: Icon::Lock } " {t.cover_sealed}" }
                }
                {mode_badge(practice, t.mode_exam_short, t.mode_practice_short)}
            }
            if cover.title.is_none() { p { class: "muted", "{t.cover_sealed_hint}" } }
            if let Some(line) = duration { p { class: "muted cover-facts", "{line}" } }
            if let Some(line) = file { p { class: "muted cover-file", "{line}" } }
        }
    }
}

/// The formulas of the correction: the student's, and those of the answer key's files.
pub fn correction_formulas(opened: &Formulas, key_files: &[mcq_format::binary::Entry]) -> Formulas {
    let mut all = opened.clone();
    for entry in key_files.iter().filter(|e| e.path == FORMULAS_FILE) {
        all.add(mcq_math::decode(&entry.data).unwrap_or_default());
    }
    all
}

/// What the question views draw from: a paper, its media as `data:` URLs, its coloured code and
/// its formulas. The player takes it from an opened package; the Studio's preview from the paper
/// being edited.
#[derive(Clone, Copy)]
pub struct Content<'a> {
    pub paper: &'a Paper,
    pub media: &'a BTreeMap<String, String>,
    pub tokens: &'a [CodeTokens],
    pub formulas: &'a Formulas,
}

impl Content<'_> {
    fn tokens(&self, question_id: &str, block: usize) -> Option<&CodeTokens> {
        self.tokens
            .iter()
            .find(|t| t.question_id == question_id && t.block as usize == block)
    }
}

/// `image/png` and the like, from the file extension.
pub fn mime(path: &str) -> &'static str {
    let ext = path
        .rsplit_once('.')
        .map_or("", |(_, e)| e)
        .to_ascii_lowercase();
    match ext.as_str() {
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "gif" => "image/gif",
        "webp" => "image/webp",
        "svg" => "image/svg+xml",
        "avif" => "image/avif",
        "mp3" => "audio/mpeg",
        "ogg" | "oga" | "opus" => "audio/ogg",
        "wav" => "audio/wav",
        "m4a" => "audio/mp4",
        "flac" => "audio/flac",
        "weba" => "audio/webm",
        "mp4" => "video/mp4",
        "webm" => "video/webm",
        "ogv" => "video/ogg",
        "mov" => "video/quicktime",
        _ => "application/octet-stream",
    }
}

pub fn code_block(code: &CodeBlock, tokens: Option<&CodeTokens>) -> Element {
    let lines: Vec<Vec<(String, String)>> = match tokens {
        Some(t) => t
            .lines
            .iter()
            .map(|line| {
                line.iter()
                    .map(|r| (format!("tok-{}", r.kind.name()), r.text.clone()))
                    .collect()
            })
            .collect(),
        None => code
            .source
            .split('\n')
            .map(|l| vec![("tok-plain".to_string(), l.to_string())])
            .collect(),
    };
    // WHY: without a language the block is plain text (a DNA strand, a table of values): a "code"
    // caption and line numbers would only clutter it.
    let numbered = !code.language.is_empty();
    rsx! {
        figure { class: "code",
            if numbered { figcaption { class: "code-lang", "{code.language}" } }
            pre {
                code {
                    for (n, line) in lines.into_iter().enumerate() {
                        span {
                            key: "{n}",
                            class: if code.highlighted_lines.contains(&(n as u32 + 1)) { "line hl" } else { "line" },
                            if numbered { span { class: "ln", "aria-hidden": "true", "{n + 1}" } }
                            for (k, (class, text)) in line.into_iter().enumerate() {
                                span { key: "{k}", class: "{class}", "{text}" }
                            }
                            "\n"
                        }
                    }
                }
            }
        }
    }
}

pub fn body(question: &Question, content: Content<'_>) -> Element {
    let mut code_index = 0;
    let blocks: Vec<Element> = question
        .body
        .iter()
        .map(|block| match block {
            Block::Text(text) => {
                let html = markdown::block(text, content.formulas);
                rsx! { div { class: "prose", dangerous_inner_html: "{html}" } }
            }
            Block::Code(code) => {
                let element = code_block(code, content.tokens(&question.id, code_index));
                code_index += 1;
                element
            }
            Block::Media(media) => {
                let src = content.media.get(&media.path).cloned().unwrap_or_default();
                let alt = media.alt.clone();
                match media.kind {
                    MediaKind::Image => rsx! { img { class: "media", src: "{src}", alt: "{alt}" } },
                    MediaKind::Audio => rsx! {
                        figure { class: "media",
                            audio { controls: true, src: "{src}", "aria-label": "{alt}" }
                            if !alt.is_empty() { figcaption { "{alt}" } }
                        }
                    },
                    MediaKind::Video => rsx! {
                        figure { class: "media",
                            video { controls: true, src: "{src}", "aria-label": "{alt}" }
                            if !alt.is_empty() { figcaption { "{alt}" } }
                        }
                    },
                }
            }
        })
        .collect();
    rsx! {
        for (i, element) in blocks.into_iter().enumerate() {
            div { key: "{i}", {element} }
        }
    }
}

#[allow(clippy::too_many_arguments)] // WHY: a flat view of one question; grouping would only rename.
pub fn question_view(
    question: &Question,
    item: &SessionItem,
    index: usize,
    total: usize,
    content: Content<'_>,
    t: &'static Texts,
    on_toggle: EventHandler<String>,
    on_flag: EventHandler<()>,
    on_report: EventHandler<()>,
) -> Element {
    let multiple = question.is_multiple();
    let count = question.answers_to_tick();
    let badge = if multiple {
        if content.paper.show_answer_count {
            format!("{} · {count} {}", t.several_answers, t.tick)
        } else {
            t.several_answers.to_string()
        }
    } else {
        t.one_answer.to_string()
    };
    let theme = content
        .paper
        .theme(&question.theme_id)
        .map(|th| th.title.clone())
        .unwrap_or_default();
    // The count the student was told, against the boxes ticked, live; amber while they differ.
    let ticked = item.selected.len();
    let tick_count = (multiple && content.paper.show_answer_count).then(|| {
        let template = if ticked == 1 {
            t.ticked_one
        } else {
            t.ticked_many
        };
        let text = crate::texts::fill(
            template,
            &[("n", ticked.to_string()), ("total", count.to_string())],
        );
        let class = if ticked > 0 && ticked != count {
            "tick-count gap"
        } else {
            "tick-count"
        };
        (text, class)
    });
    // A single answer cannot be unticked by a second click: a way back to a blank.
    let clear = (!multiple)
        .then(|| item.selected.first().cloned())
        .flatten();
    let input_type = if multiple { "checkbox" } else { "radio" };
    let group = format!("q-{index}");
    let options: Vec<(usize, String, String, bool)> = item
        .option_order
        .iter()
        .enumerate()
        .filter_map(|(k, id)| {
            let option = question.option(id)?;
            Some((
                k,
                id.clone(),
                markdown::inline(&option.text, content.formulas),
                item.selected.contains(id),
            ))
        })
        .collect();
    rsx! {
        // Keyed by question: a new question gets a fresh element, so its entrance plays once.
        article { key: "{index}", class: "question", "aria-labelledby": "q-title",
            header { class: "question-head",
                h2 { id: "q-title", tabindex: "-1", "{t.question} {index + 1} {t.of} {total}" }
                if !theme.is_empty() { span { class: "theme", "{theme}" } }
                span { class: if multiple { "badge multi" } else { "badge" }, "{badge}" }
            }
            {body(question, content)}
            fieldset { class: "options",
                legend { class: "sr-only", "{badge}" }
                for (k, id, html, checked) in options {
                    label { key: "{id}", class: if checked { "option checked" } else { "option" },
                        input {
                            r#type: "{input_type}",
                            name: "{group}",
                            checked,
                            onchange: {
                                let id = id.clone();
                                move |_| on_toggle.call(id.clone())
                            },
                        }
                        span { class: "key", "aria-hidden": "true", "{option_key(k)}" }
                        span { class: "option-text", dangerous_inner_html: "{html}" }
                    }
                }
            }
            if tick_count.is_some() || clear.is_some() {
                div { class: "answer-tools",
                    if let Some((text, class)) = tick_count {
                        span { class: "{class}", role: "status", "{text}" }
                    }
                    if let Some(id) = clear {
                        button { class: "link clear-answer", onclick: move |_| on_toggle.call(id.clone()), "{t.clear_answer}" }
                    }
                }
            }
            div { class: "question-marks",
                // For the student alone: a question to come back to before handing in.
                IconButton {
                    class: if item.flagged { "flag on" } else { "flag" },
                    icon: Icon::Flag,
                    label: t.flag_short,
                    tip: t.flag,
                    shown: true,
                    aria_pressed: if item.flagged { "true" } else { "false" },
                    onclick: move |_| on_flag.call(()),
                }
                // For the teacher: outside the options' fieldset, it never answers nor moves.
                div { class: "report-box",
                    label { class: if item.reported { "report on" } else { "report" },
                        input {
                            r#type: "checkbox",
                            checked: item.reported,
                            "aria-describedby": "report-hint",
                            onchange: move |_| on_report.call(()),
                        }
                        Glyph { icon: Icon::Help }
                        span { "{t.report}" }
                    }
                    p { id: "report-hint", class: "muted report-hint", "{t.report_hint}" }
                }
            }
        }
    }
}

/// The letter of an option: A, B, C... as on paper; past Z, its number.
pub fn option_key(k: usize) -> String {
    u8::try_from(k)
        .ok()
        .filter(|k| *k < 26)
        .map_or_else(|| (k + 1).to_string(), |k| char::from(b'A' + k).to_string())
}

/// The current question keeps its colour state, so flagging it shows at once in the bar; a
/// question short of (or past) its announced count shows half filled.
fn cell_class(session: &Session, paper: &Paper, i: usize, item: &SessionItem) -> &'static str {
    let gap = session.tick_gap(paper, i).is_some();
    match (
        i == session.current,
        item.flagged,
        gap,
        !item.selected.is_empty(),
    ) {
        (true, true, _, _) => "current flagged",
        (true, false, true, _) => "current gap",
        (true, _, _, _) => "current",
        (_, true, _, _) => "flagged",
        (_, _, true, _) => "gap",
        (_, _, _, true) => "answered",
        _ => "",
    }
}

/// One segment per question, coloured by state, and a cursor where the time stands.
pub fn segments(
    session: &Session,
    paper: &Paper,
    time_fraction: Option<f64>,
    t: &'static Texts,
    on_go: EventHandler<usize>,
) -> Element {
    // A question is short of boxes only against a count the paper shows: a hidden count stays
    // hidden (`Session::tick_gap`).
    let parts: Vec<(usize, &'static str, bool, String)> = session
        .items
        .iter()
        .enumerate()
        .map(|(i, item)| {
            let answered = if item.selected.is_empty() {
                t.state_unanswered
            } else {
                t.state_answered
            };
            let mut name = format!("{} {}, {answered}", t.question, i + 1);
            match session.tick_gap(paper, i) {
                Some(TickGap::Fewer) => name = format!("{name}, {}", t.state_fewer),
                Some(TickGap::More) => name = format!("{name}, {}", t.state_more),
                None => {}
            }
            if item.flagged {
                name = format!("{name}, {}", t.state_flagged);
            }
            if item.reported {
                name = format!("{name}, {}", t.state_reported);
            }
            (i, cell_class(session, paper, i, item), item.reported, name)
        })
        .collect();
    let cursor = time_fraction.map(|f| format!("{:.2}", (f * 100.0).clamp(0.0, 100.0)));
    rsx! {
        nav { class: "segments exam-segments", "aria-label": "{t.overview}",
            for (i, class, reported, name) in parts {
                button {
                    key: "{i}",
                    class: "segment {class}",
                    "aria-current": if i == session.current { "step" } else { "false" },
                    "aria-label": "{name}",
                    title: "{name}",
                    onclick: move |_| on_go.call(i),
                    // A glyph, not a colour: it shows over any state, flag included.
                    if reported { span { class: "segment-report", "aria-hidden": "true", "?" } }
                }
            }
            if let Some(left) = cursor { span { class: "time-cursor", "aria-hidden": "true", style: "left: {left}%" } }
        }
    }
}

/// What the hand-in question says before the copy goes: that it is final, the time left or
/// exceeded, then only the lists that are not empty (unanswered, short of boxes, past the count,
/// flagged, reported), each question a way back to it. An exam adds what comes next: the file
/// still has to reach the teacher.
pub fn hand_in_summary(
    session: &Session,
    paper: &Paper,
    status: &TimeStatus,
    exam: bool,
    t: &'static Texts,
    on_go: EventHandler<usize>,
) -> Element {
    let time = if status.overtime_seconds > 0 {
        Some(crate::texts::fill(
            t.confirm_overtime,
            &[("d", format_duration(status.overtime_seconds))],
        ))
    } else if status.limit_seconds > 0 {
        Some(crate::texts::fill(
            t.confirm_time_left,
            &[("d", format_duration(status.remaining_seconds))],
        ))
    } else {
        None
    };
    let lists = [
        (
            "unanswered-links",
            t.unanswered_which,
            positions(session, |i| i.selected.is_empty()),
        ),
        (
            "fewer-links",
            t.fewer_which,
            session.tick_gaps(paper, TickGap::Fewer),
        ),
        (
            "more-links",
            t.more_which,
            session.tick_gaps(paper, TickGap::More),
        ),
        (
            "flagged-links",
            t.flagged_which,
            positions(session, |i| i.flagged),
        ),
        (
            "reported-links",
            t.reported_which,
            positions(session, |i| i.reported),
        ),
    ];
    let all_answered = lists[..3].iter().all(|(_, _, list)| list.is_empty());
    rsx! {
        p { class: "confirm-final",
            "{t.confirm_final}"
            if let Some(time) = time { " {time}" }
        }
        if all_answered { p { "{t.confirm_nothing_left}" } }
        for (class, which, list) in lists {
            if !list.is_empty() {
                p { key: "{class}", class: "{class} links",
                    "{which} "
                    for i in list {
                        button { key: "{i}", class: "link chip", onclick: move |_| on_go.call(i),
                            "{t.question} {i + 1}"
                        }
                        " "
                    }
                }
            }
        }
        if exam { p { class: "muted", "{t.confirm_send_after}" } }
    }
}

/// The session's positions, from 0, of the questions that match.
fn positions(session: &Session, matches: impl Fn(&SessionItem) -> bool) -> Vec<usize> {
    session
        .items
        .iter()
        .enumerate()
        .filter(|(_, item)| matches(item))
        .map(|(i, _)| i)
        .collect()
}

/// What the bottom bar of the exam does.
#[derive(Clone, Copy, PartialEq)]
pub struct ExamNav {
    pub previous: EventHandler<()>,
    pub next_flagged: EventHandler<()>,
    pub finish: EventHandler<()>,
    pub next: EventHandler<()>,
}

/// The bar fixed to the bottom of the window, so the buttons never move with the question's
/// length: previous, the next flagged question when there is one, hand in, next. Each button is
/// an icon with its name; the stylesheet drops the words on the narrowest screens, except
/// "Hand in": an icon alone there was taken for "send a message".
pub fn exam_nav(
    current: usize,
    total: usize,
    flagged: usize,
    t: &'static Texts,
    on: ExamNav,
) -> Element {
    let last = current + 1 == total;
    rsx! {
        div { class: "exam-nav",
            div { class: "exam-nav-inner",
                IconButton { disabled: current == 0, icon: Icon::ArrowLeft, label: t.previous, tip: t.previous_tip, shown: true,
                    onclick: move |_| on.previous.call(()) }
                div { class: "exam-nav-middle",
                    if flagged > 0 {
                        // A flag and an arrow: going to the flagged questions, never flagging one.
                        button { class: "jump", "data-icon": "shown", "aria-label": "{t.next_flagged}",
                            onclick: move |_| on.next_flagged.call(()),
                            span { class: "glyphs", Glyph { icon: Icon::Flag } Glyph { icon: Icon::ArrowRight } }
                            span { class: "label", "{t.flagged_short}" }
                            span { class: "tip", "aria-hidden": "true", "{t.next_flagged}" }
                        }
                    }
                    IconButton { id: "finish", class: if last { "end primary" } else { "end" }, icon: Icon::Correct, label: t.finish_short, tip: t.finish, shown: true,
                        onclick: move |_| on.finish.call(()) }
                }
                IconButton { class: "primary next", disabled: last, icon: Icon::ArrowRight, label: t.next, tip: t.next_tip, shown: true,
                    onclick: move |_| on.next.call(()) }
            }
        }
    }
}

/// On the identification screen, when copies of this paper are unfinished on this device: one
/// button per copy, named after its student, that fills in the name. `on_pick` receives the
/// copy's position in `names`.
/// WHY the names: a name retyped with a slip silently started a blank copy (and gave the time
/// back); choosing it is safer than retyping it.
pub fn resume_notice(
    opening: OpeningKind,
    names: &[String],
    t: &'static Texts,
    on_pick: EventHandler<usize>,
) -> Element {
    let text = if opening == OpeningKind::Open {
        t.resume_here
    } else {
        t.resume_here_code
    };
    let buttons: Vec<(usize, String)> = names
        .iter()
        .enumerate()
        .map(|(i, name)| {
            (
                i,
                crate::texts::fill(t.resume_copy_of, &[("name", name.clone())]),
            )
        })
        .collect();
    rsx! {
        div { class: "notice resume", role: "status",
            p { "{text}" }
            div { class: "resume-names",
                for (i, label) in buttons {
                    button { key: "{i}", r#type: "button", class: "resume-name", onclick: move |_| on_pick.call(i), "{label}" }
                }
            }
        }
    }
}

/// The name typed is close to an unfinished copy's (`similar_names`): resume that copy, or start
/// a new one under the name typed, knowing the time already spent still counts.
pub fn similar_copy_question(
    found: &str,
    typed: &str,
    t: &'static Texts,
    on_resume: EventHandler<()>,
    on_new: EventHandler<()>,
) -> Element {
    let names = [("found", found.to_string()), ("typed", typed.to_string())];
    let question = crate::texts::fill(t.similar_found, &names);
    let resume = crate::texts::fill(t.resume_copy_of, &[("name", found.to_string())]);
    let fresh = crate::texts::fill(t.start_new_copy, &names);
    rsx! {
        div { class: "notice warn similar-copy", role: "alertdialog", "aria-labelledby": "similar-title",
            p { id: "similar-title", strong { "{question}" } }
            div { class: "choice-buttons",
                button { r#type: "button", class: "primary", autofocus: true, onclick: move |_| on_resume.call(()), "{resume}" }
                button { r#type: "button", onclick: move |_| on_new.call(()), "{fresh}" }
            }
            p { class: "muted", "{t.new_copy_time}" }
        }
    }
}

/// A paper with unfinished copies on this device, for the welcome screen.
#[derive(Debug, Clone, PartialEq)]
pub struct UnfinishedPaper {
    pub title: String,
    /// The paper itself is kept on this device: it reopens without its file.
    pub kept: bool,
    /// The students of its unfinished copies, as they typed their names.
    pub names: Vec<String>,
}

/// On the welcome screen, one line per unfinished copy, until it is handed in, and the way back
/// to it when its paper is kept here; `on_resume` receives the paper's position and the copy's.
pub fn unfinished_papers(
    papers: &[UnfinishedPaper],
    t: &'static Texts,
    on_resume: EventHandler<(usize, usize)>,
) -> Element {
    if papers.is_empty() {
        return rsx! {};
    }
    // Key, notice, and the resume button (paper, copy, label) when the paper is kept here.
    type Line = (String, String, Option<(usize, usize, String)>);
    let mut lines: Vec<Line> = Vec::new();
    for (i, p) in papers.iter().enumerate() {
        for (k, name) in p.names.iter().enumerate() {
            let values = [("title", p.title.clone()), ("name", name.clone())];
            lines.push((
                format!("{i}-{k}"),
                crate::texts::fill(t.in_progress_named, &values),
                p.kept
                    .then(|| (i, k, crate::texts::fill(t.resume_copy_of, &values))),
            ));
        }
    }
    rsx! {
        div { class: "resume-papers", role: "status",
            for (key, notice, button) in lines {
                div { key: "{key}", class: "notice in-progress",
                    p { "{notice}" }
                    if let Some((i, k, label)) = button {
                        button { class: "resume-paper primary", onclick: move |_| on_resume.call((i, k)), "{label}" }
                    }
                }
            }
        }
    }
}

/// What the status says when a key ticks nothing: the question has fewer answers. Letters name
/// them as printed when `key` is a letter, by number when it is a digit; `None` for a question
/// without answers.
pub fn missing_answer(key: &str, count: usize, t: &Texts) -> Option<String> {
    let digits = key.bytes().all(|b| b.is_ascii_digit());
    let name = |k: usize| {
        if digits {
            (k + 1).to_string()
        } else {
            option_key(k)
        }
    };
    let (first, last) = (name(0), name(count.checked_sub(1)?));
    Some(match count {
        1 => crate::texts::fill(t.only_answer, &[("first", first)]),
        2 => crate::texts::fill(
            t.only_answers,
            &[(
                "range",
                crate::texts::fill(t.answers_two, &[("first", first), ("last", last)]),
            )],
        ),
        _ => crate::texts::fill(
            t.only_answers,
            &[(
                "range",
                crate::texts::fill(t.answers_range, &[("first", first), ("last", last)]),
            )],
        ),
    })
}

/// The pace, calmly: a gauge for the question on screen (its figures on hover and for screen
/// readers) and one line, the lead or lag. No red, no green: time informs, it never judges.
pub fn pace_view(gauge: &PaceGauge, t: &'static Texts) -> Element {
    let fill = |template: &str, values: &[(&str, String)]| crate::texts::fill(template, values);
    let used = if gauge.share_seconds == 0 {
        0.0
    } else {
        f64::from(gauge.current_seconds) / f64::from(gauge.share_seconds) * 100.0
    };
    let width = format!("{:.0}", used.min(100.0));
    let question = fill(
        t.pace_question,
        &[
            ("spent", format_duration(gauge.current_seconds)),
            ("budget", format_duration(gauge.share_seconds)),
        ],
    );
    let lead = gauge.lead_seconds;
    let half = i64::from(gauge.share_seconds / 2);
    let overall = if lead.abs() < half.max(1) {
        t.pace_even.to_string()
    } else if lead > 0 {
        // WHY no figure: the lead grows with every quick answer up to the whole time left, a
        // number students read as a countdown they did not understand.
        t.pace_ahead.to_string()
    } else {
        fill(
            t.pace_behind,
            &[("d", format_duration(lead.unsigned_abs() as u32))],
        )
    };
    rsx! {
        div { class: "pace", role: "status", "aria-live": "off",
            span { class: if used > 100.0 { "pace-gauge over" } else { "pace-gauge" },
                role: "img", "aria-label": "{question}", title: "{question}",
                span { class: "pace-fill", style: "width: {width}%" }
            }
            span { class: "pace-text", title: "{t.pace_hint}", "{overall}" }
        }
    }
}

pub fn clock(status: &TimeStatus, elapsed: u32, t: &'static Texts) -> Element {
    let (label, value, class) = if status.limit_seconds == 0 {
        (t.elapsed, format_duration(elapsed), "clock")
    } else if status.overtime_seconds > 0 {
        (
            t.overtime,
            format_duration(status.overtime_seconds),
            "clock over",
        )
    } else if status.final_warning {
        (
            t.time_left,
            format_duration(status.remaining_seconds),
            "clock warn",
        )
    } else {
        (
            t.time_left,
            format_duration(status.remaining_seconds),
            "clock",
        )
    };
    rsx! {
        div { class: "{class}", role: "timer", "aria-live": "off",
            span { class: "clock-label", "{label}" }
            span { class: "clock-value", "{value}" }
        }
    }
}

/// The hand-in screen's steps, in order: save the copy (where it goes, by its file name), send
/// it, keep it. After each save or share, `message` says what happened.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct HandedIn {
    /// The copy went to a file (or a share) at least once.
    pub saved: bool,
    /// The copy's file name, as saved.
    pub file: String,
    /// The desktop program, which asks where to save: no Downloads folder to name, no share.
    pub desktop: bool,
    pub message: Option<String>,
}

pub fn handed_in_steps(
    h: &HandedIn,
    t: &'static Texts,
    on_save: EventHandler<()>,
    on_share: EventHandler<()>,
    on_copy_text: EventHandler<()>,
) -> Element {
    let file = [("file", h.file.clone())];
    let first = if !h.saved {
        crate::texts::fill(t.step_save, &file)
    } else if h.desktop {
        crate::texts::fill(t.step_saved_desktop, &file)
    } else {
        crate::texts::fill(t.step_saved, &file)
    };
    let save_label = if h.saved { t.save_again } else { t.save_copy };
    rsx! {
        ol { class: "steps",
            li { class: if h.saved { "step done" } else { "step" },
                p { "{first}" }
                div { class: "step-buttons",
                    IconButton { class: if h.saved { "save-copy" } else { "save-copy primary" }, icon: Icon::Download,
                        label: save_label, shown: true, onclick: move |_| on_save.call(()) }
                    if !h.desktop {
                        IconButton { class: "share-copy", icon: Icon::Share, label: t.share_copy, shown: true,
                            onclick: move |_| on_share.call(()) }
                    }
                    IconButton { class: "copy-as-text", icon: Icon::Copy, label: t.copy_as_text, tip: t.copy_as_text_tip, shown: true,
                        onclick: move |_| on_copy_text.call(()) }
                }
                if let Some(message) = h.message.clone() {
                    p { class: "notice saved-message", role: "status", Glyph { icon: Icon::Check } " {message}" }
                }
            }
            li { class: "step", p { "{t.step_send}" } }
            li { class: "step", p { "{t.step_keep}" } }
        }
    }
}

/// Where a copy handed in stands in an exam room: on its way, on the teacher's computer, or
/// still here, with what the student has to do about it. `over`: the teacher ended the exam.
pub fn delivery(delivery: crate::room::Delivery, over: bool, t: &'static Texts) -> Element {
    use crate::room::Delivery;
    rsx! {
        div { role: "status", class: if matches!(delivery, Delivery::Sending | Delivery::Offline) { "delivery room-sending" } else { "delivery" },
            match delivery {
                Delivery::Sending => rsx! { p { class: "notice", "{t.room_sending}" } },
                Delivery::Received => rsx! {
                    p { class: "notice received", Glyph { icon: Icon::Check } strong { " {t.room_received}" } }
                    p { "{t.room_done}" }
                },
                Delivery::Offline => rsx! { p { class: "notice warn", Glyph { icon: Icon::Warning } " {t.room_offline}" } },
                Delivery::Refused => rsx! { p { class: "notice warn", Glyph { icon: Icon::Warning } " {t.room_refused}" } },
            }
            if over { p { class: "muted", "{t.room_over}" } }
        }
    }
}

/// "Erase my answers from this device": a red secondary button apart from the rest, then a
/// question naming what goes (the correction here) and what stays (the saved file).
pub fn erase_control(
    confirming: bool,
    t: &'static Texts,
    on_ask: EventHandler<()>,
    on_yes: EventHandler<()>,
    on_no: EventHandler<()>,
) -> Element {
    rsx! {
        div { class: "erase",
            if confirming {
                div { class: "notice danger erase-confirm", role: "alertdialog", "aria-labelledby": "erase-question",
                    p { id: "erase-question", "{t.erase_confirm}" }
                    div { class: "choice-buttons",
                        IconButton { class: "danger", icon: Icon::Trash, label: t.erase_yes, shown: true,
                            onclick: move |_| on_yes.call(()) }
                        button { onclick: move |_| on_no.call(()), "{t.cancel}" }
                    }
                }
            } else {
                IconButton { class: "danger", icon: Icon::Trash, label: t.erase_copy, shown: true,
                    onclick: move |_| on_ask.call(()) }
                p { class: "muted", "{t.erase_hint}" }
            }
        }
    }
}

/// The way from a finished paper to its source in the Studio, when the link gave one.
pub fn editor_link(source: &str, t: &'static Texts) -> Element {
    let Some(href) = crate::link::editor_href(source) else {
        return rsx! {};
    };
    rsx! {
        div { class: "editor-link card",
            a { class: "button", href: "{href}", target: "_blank", rel: "noopener",
                "{t.open_in_editor}"
            }
            p { class: "muted", "{t.open_in_editor_hint}" }
        }
    }
}

/// The theme switch: one button that goes to the other theme, named after it. `labels` are the
/// short names of dark and light, `tips` what going to each does (each tip contains its label);
/// `on_pick` receives true for dark.
/// WHY one button: two side by side did not fit a phone's header next to the paper's title.
pub fn theme_switch(
    dark: bool,
    labels: [&str; 2],
    tips: [&str; 2],
    on_pick: EventHandler<bool>,
) -> Element {
    let [dark_label, light_label] = labels.map(str::to_string);
    let [dark_tip, light_tip] = tips.map(str::to_string);
    let (icon, label, tip) = if dark {
        (Icon::Sun, light_label, light_tip)
    } else {
        (Icon::Moon, dark_label, dark_tip)
    };
    rsx! {
        IconButton { class: "theme-switch", icon, label, tip, onclick: move |_| on_pick.call(!dark) }
    }
}

/// Up to two decimals, without trailing zeros, with the language's decimal separator and a true
/// minus sign: 0,25, 1, \u{2212}0,5.
pub fn points(value: f32, t: &Texts) -> String {
    let text = format!("{:.2}", value.abs());
    let text = text.trim_end_matches('0').trim_end_matches('.');
    let sign = if value < 0.0 && text != "0" {
        "\u{2212}"
    } else {
        ""
    };
    format!("{sign}{}", text.replace('.', t.decimal))
}

/// "point" or "points" after a number of points, as the language agrees it: French keeps the
/// singular below 2, English only for exactly 1.
pub fn point_unit(value: f32, t: &Texts) -> &'static str {
    let size = value.abs();
    let singular = if t.decimal == "," {
        size < 2.0
    } else {
        (size - 1.0).abs() < f32::EPSILON
    };
    if singular { t.point_one } else { t.point_many }
}

/// The extra time a student declared, for the exam's status bar: "Extra time: +1/3, 13 min 20 s";
/// nothing without one.
pub fn extension_line(extension: TimeExtension, limit: u32, t: &Texts) -> Option<String> {
    let index = TimeExtension::ALL.iter().position(|e| *e == extension)?;
    if extension == TimeExtension::None {
        return None;
    }
    let limit = if limit == 0 {
        t.no_limit.to_string()
    } else {
        format_duration(limit)
    };
    Some(crate::texts::fill(
        t.extension_line,
        &[
            ("ext", t.extension_short[index].to_string()),
            ("limit", limit),
        ],
    ))
}

/// The scoring, one sentence a rule, as the Studio and the printed paper say it: what a question
/// is worth and weighs out of 20, what several boxes earn, what a wrong answer and a blank take off.
pub fn scoring_text(paper: &Paper, t: &Texts) -> String {
    mcq_grade::scheme::describe(&mcq_grade::scheme::scheme(paper), t.rules).join(" ")
}

/// What to do when unsure, true to the scoring on every question: a blind guess against a blank.
pub fn guess_text(paper: &Paper, t: &Texts) -> &'static str {
    mcq_grade::scheme::advice(mcq_grade::guess_advice(paper), t.rules)
}

/// The student's declared extra time on the intro screen.
#[derive(Clone, Copy, PartialEq)]
pub struct ExtraTime {
    pub chosen: TimeExtension,
    /// The exam has started: the choice is shown, no longer offered.
    pub locked: bool,
    pub on_change: EventHandler<TimeExtension>,
}

pub fn intro(
    paper: &Paper,
    formulas: &Formulas,
    header: &PackageHeader,
    t: &'static Texts,
    on_start: EventHandler<()>,
    resumed: bool,
    extra: ExtraTime,
) -> Element {
    let n = paper.questions.len();
    let limit = extra
        .chosen
        .apply(paper.duration_minutes.saturating_mul(60));
    let duration = if limit == 0 {
        t.no_limit.to_string()
    } else if extra.chosen == TimeExtension::None {
        format!("{} {}", paper.duration_minutes, t.minutes)
    } else {
        // Shown to the second, as the clock counts it.
        format!(
            "{} · {}",
            format_duration(limit),
            extension_choice(extra.chosen, t)
        )
    };
    let scoring = scoring_text(paper, t);
    let advice = guess_text(paper, t);
    // One sentence, never a count: the student knows whether to look for several answers.
    let kinds = if paper.questions.iter().any(Question::is_multiple) {
        t.some_multiple
    } else {
        t.all_single
    };
    let description = markdown::block(&paper.description, formulas);
    rsx! {
        section { class: "intro card",
            h1 { "{paper.title}" }
            div { class: "prose", dangerous_inner_html: "{description}" }
            if header.practice { p { class: "notice", "{t.practice_notice}" } }
            if resumed { p { class: "notice", "{t.resumed}" } }
            dl { class: "facts",
                dt { "{t.questions}" } dd { "{n}" }
                dt { "{t.duration}" } dd { "{duration}" }
                dt { "{t.scoring}" } dd { "{scoring}" }
            }
            p { "{kinds}" }
            p { "{advice}" }
            if paper.duration_minutes > 0 && paper.allow_extra_time {
                fieldset { class: "extra-time",
                    legend { "{t.extra_time}" }
                    for extension in TimeExtension::ALL {
                        label { class: "choice",
                            input {
                                r#type: "radio",
                                name: "extra-time",
                                checked: extension == extra.chosen,
                                disabled: extra.locked,
                                onchange: move |_| extra.on_change.call(extension),
                            }
                            "{extension_choice(extension, t)}"
                        }
                    }
                    p { class: "muted",
                        if extra.locked { "{t.extra_time_locked}" } else { "{t.extra_time_hint}" }
                    }
                }
            }
            p { class: "muted", "{t.time_never_blocks}" }
            // Practice at home is not watched: leaving the window to fetch a notebook is fine.
            if !header.practice { p { class: "muted", "{t.focus_notice}" } }
            p { class: "muted keyboard-hint", "{t.keyboard_hint}" }
            button { class: "primary", autofocus: true, onclick: move |_| on_start.call(()),
                if resumed { "{t.resume}" } else { "{t.start}" }
            }
        }
    }
}

fn extension_choice(extension: TimeExtension, t: &Texts) -> &'static str {
    let index = TimeExtension::ALL
        .iter()
        .position(|e| *e == extension)
        .unwrap_or(0);
    t.extra_time_choices[index]
}
