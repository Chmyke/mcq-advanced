//! What to explain again tomorrow morning: the questions most of the class missed, each with what
//! those students believed and their names, the most widespread mistake first. A question whose key is in
//! doubt comes first, with the answer the best students prefer: the class may be right.

use mcq_model::{Paper, Question};

use crate::{Copy, Finding, TRAP_RATE};

/// A question missed by at least this share of the class is worth explaining again...
pub const EXPLAIN_SHARE: f64 = 1.0 / 3.0;
/// ...as is one belief only when this many students hold it.
pub const EXPLAIN_STUDENTS: usize = 2;
/// One answer is what the class believes when it gathers at least this share of the misses.
pub const BELIEF_SHARE: f64 = 0.4;
/// Points shown at once: what fits in the first minutes of a lesson.
pub const LESSON_POINTS: usize = 3;

/// A question to explain again. Names are in name order.
#[derive(Debug, Clone, PartialEq)]
pub struct Point {
    pub question: String,
    /// Copies that met the question.
    pub asked: usize,
    /// Who did not get it whole, blank copies included.
    pub missed: Vec<String>,
    /// Who left it blank.
    pub blank: usize,
    pub cause: Cause,
    /// The key is in doubt: the students who did best prefer this answer.
    pub rival: Option<String>,
}

impl Point {
    /// Those to talk to: who shares the mistake, otherwise everyone who missed the question.
    pub fn students(&self) -> &[String] {
        match &self.cause {
            Cause::Believed { students, .. } | Cause::Forgot { students, .. } => students,
            Cause::Scattered => &self.missed,
        }
    }
}

/// Why they missed it, as far as the copies say.
#[derive(Debug, Clone, PartialEq)]
pub enum Cause {
    /// They ticked this wrong answer.
    Believed {
        option: String,
        students: Vec<String>,
    },
    /// They left this right answer out, on a multiple-answer question.
    Forgot {
        option: String,
        students: Vec<String>,
    },
    /// Every kind of mistake: the notion itself is missing.
    Scattered,
}

/// Every point worth explaining: the doubtful keys, then the mistakes most students made. `credits`: per copy then per question of
/// the paper, 1 for a full success.
pub(crate) fn lesson(
    paper: &Paper,
    kept: &[&Copy],
    credits: &[Vec<f64>],
    graded: &[bool],
    findings: &[Finding],
) -> Vec<Point> {
    let rival = |id: &str| {
        findings.iter().find_map(|f| match f {
            Finding::KeyDoubt {
                question, rival, ..
            } if question == id => rival.clone(),
            _ => None,
        })
    };
    let mut points: Vec<Point> = paper
        .questions
        .iter()
        .enumerate()
        .filter(|(q, _)| graded[*q])
        .filter_map(|(q, question)| point(question, q, kept, credits, rival(&question.id)))
        .collect();
    // A stable sort: at equal numbers, the order of the paper.
    points.sort_by_key(|p| (p.rival.is_none(), std::cmp::Reverse(p.students().len())));
    points
}

fn point(
    question: &Question,
    q: usize,
    kept: &[&Copy],
    credits: &[Vec<f64>],
    rival: Option<String>,
) -> Option<Point> {
    // Each copy that met the question, with what it ticked and whether it got it whole.
    let met: Vec<(&str, &[String], bool)> = kept
        .iter()
        .zip(credits)
        .filter_map(|(copy, row)| {
            let answers = &copy.submission.answers;
            let answer = answers.iter().find(|a| a.question_id == question.id)?;
            let name = copy.submission.student_name.as_str();
            Some((name, answer.selected.as_slice(), row[q] >= 1.0))
        })
        .collect();
    let missed: Vec<&(&str, &[String], bool)> = met.iter().filter(|m| !m.2).collect();
    let widespread = missed.len() >= EXPLAIN_STUDENTS
        && crate::share(missed.len() as u32, met.len()) >= EXPLAIN_SHARE;
    if rival.is_none() && !widespread {
        return None;
    }
    let names = |test: &dyn Fn(&[String]) -> bool| -> Vec<String> {
        missed
            .iter()
            .filter(|m| !m.1.is_empty() && test(m.1))
            .map(|m| m.0.to_string())
            .collect()
    };
    let several = question.correct_count() > 1;
    let cause = question
        .options
        .iter()
        .filter(|o| !o.is_correct || several)
        .map(|o| {
            let id = &o.id;
            let students = if o.is_correct {
                names(&|ticked| !ticked.contains(id))
            } else {
                names(&|ticked| ticked.contains(id))
            };
            (o, students)
        })
        // The first of the most frequent, so the same copies always give the same point.
        .rev()
        .max_by_key(|(_, students)| students.len())
        .filter(|(_, students)| {
            let n = students.len() as u32;
            students.len() >= EXPLAIN_STUDENTS
                && crate::share(n, met.len()) >= TRAP_RATE
                && crate::share(n, missed.len()) >= BELIEF_SHARE
        })
        .map_or(Cause::Scattered, |(o, students)| {
            let option = o.id.clone();
            if o.is_correct {
                Cause::Forgot { option, students }
            } else {
                Cause::Believed { option, students }
            }
        });
    Some(Point {
        question: question.id.clone(),
        asked: met.len(),
        missed: missed.iter().map(|m| m.0.to_string()).collect(),
        blank: missed.iter().filter(|m| m.1.is_empty()).count(),
        cause,
        rival,
    })
}

/// What to say to the students of a point: why their answer is wrong, else the rule, else why the
/// right answer is right; `None` when the paper explains nothing.
pub fn to_say<'a>(question: &'a Question, cause: &Cause) -> Option<&'a str> {
    let believed = match cause {
        Cause::Believed { option, .. } | Cause::Forgot { option, .. } => question
            .options
            .iter()
            .find(|o| o.id == *option)
            .map(|o| o.explanation.as_str()),
        Cause::Scattered => None,
    };
    let right = question
        .options
        .iter()
        .find(|o| o.is_correct)
        .map(|o| o.explanation.as_str());
    [believed, Some(question.rule.as_str()), right]
        .into_iter()
        .flatten()
        .map(str::trim)
        .find(|text| !text.is_empty())
}

/// The themes the class holds: enough questions, few students to relearn it, and a mean success
/// that would be an acquired theme for one student.
pub fn acquired(report: &crate::Report) -> Vec<&crate::ThemeStats> {
    report
        .themes
        .iter()
        .filter(|t| {
            t.is_diagnostic()
                && !t.needs_reteaching()
                && t.mean_rate >= f64::from(mcq_grade::ACQUIRED_RATE)
        })
        .collect()
}

/// Where to revise a question: its own reference, otherwise its theme's; may be empty.
pub fn revise<'a>(paper: &'a Paper, question: &'a Question) -> &'a str {
    if !question.course_ref.trim().is_empty() {
        return &question.course_ref;
    }
    paper
        .theme(&question.theme_id)
        .map_or("", |t| t.course_ref.as_str())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{analyse, synth};
    use mcq_model::{Answer, AnswerOption, Submission};

    const PAPER: [u8; 16] = [7; 16];

    /// One question of four options, the listed ones right.
    fn paper(right: &[usize]) -> Paper {
        let options = (0..4)
            .map(|k| AnswerOption {
                id: format!("q-o{k}"),
                text: format!("option {k}"),
                is_correct: right.contains(&k),
                explanation: format!("why {k}"),
            })
            .collect();
        Paper {
            questions: vec![Question {
                id: "q".into(),
                options,
                ..Question::default()
            }],
            ..Paper::default()
        }
    }

    /// One copy per entry, ticking these options.
    fn class(ticks: &[&[usize]]) -> Vec<Copy> {
        ticks
            .iter()
            .enumerate()
            .map(|(n, ticked)| Copy {
                copy_id: format!("c{n}"),
                submission: Submission {
                    paper_id: PAPER,
                    student_name: format!("S{n}"),
                    answers: vec![Answer {
                        question_id: "q".into(),
                        selected: ticked.iter().map(|k| format!("q-o{k}")).collect(),
                        ..Answer::default()
                    }],
                    ..Submission::default()
                },
            })
            .collect()
    }

    fn lesson_of(right: &[usize], ticks: &[&[usize]]) -> Vec<Point> {
        analyse(&paper(right), PAPER, &class(ticks)).lesson
    }

    #[test]
    fn a_shared_wrong_answer_comes_with_who_gave_it() {
        let lesson = lesson_of(&[0], &[&[1], &[1], &[1], &[2], &[], &[0], &[0]]);
        assert_eq!(lesson.len(), 1);
        assert_eq!((lesson[0].asked, lesson[0].missed.len()), (7, 5));
        assert_eq!(lesson[0].blank, 1);
        let Cause::Believed { option, students } = &lesson[0].cause else {
            panic!("{:?}", lesson[0]);
        };
        assert_eq!((option.as_str(), students.len()), ("q-o1", 3));
        assert_eq!(students[0], "S0");
        let question = &paper(&[0]).questions[0];
        assert_eq!(to_say(question, &lesson[0].cause), Some("why 1"));
    }

    #[test]
    fn a_right_answer_left_out_is_a_forgotten_case() {
        let lesson = lesson_of(&[0, 1], &[&[0], &[0], &[0], &[0, 1]]);
        assert!(
            matches!(&lesson[0].cause, Cause::Forgot { option, students } if option == "q-o1" && students.len() == 3),
            "{lesson:?}"
        );
    }

    #[test]
    fn mistakes_that_go_everywhere_are_told_as_such() {
        let lesson = lesson_of(&[0], &[&[1], &[2], &[3], &[], &[0]]);
        assert_eq!(lesson[0].cause, Cause::Scattered);
        let question = &paper(&[0]).questions[0];
        assert_eq!(to_say(question, &Cause::Scattered), Some("why 0"));
    }

    #[test]
    fn a_question_most_of_the_class_got_is_not_explained_again() {
        assert!(lesson_of(&[0], &[&[0], &[0], &[0], &[1], &[0]]).is_empty());
        assert!(
            lesson_of(&[0], &[&[1]]).is_empty(),
            "one student is not a class"
        );
    }

    #[test]
    fn a_doubtful_key_comes_first_with_the_answer_the_best_prefer() {
        let (paper, submissions, _) = synth::cohort(2026, 40);
        let copies: Vec<Copy> = submissions
            .into_iter()
            .map(|submission| Copy {
                copy_id: submission.student_name.clone(),
                submission,
            })
            .collect();
        let report = analyse(&paper, synth::PAPER_ID, &copies);
        assert_eq!(report.lesson[0].question, "loops-3");
        assert_eq!(report.lesson[0].rival.as_deref(), Some("loops-3-o2"));
        let rest = &report.lesson[1..];
        assert!(rest.len() > 1 && rest.iter().all(|p| p.rival.is_none()));
        assert!(
            rest.windows(2)
                .all(|w| w[0].students().len() >= w[1].students().len())
        );
    }
}
