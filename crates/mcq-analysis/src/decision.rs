//! The teacher's verdict on a question, applied before grading, on any question (a doubtful key,
//! a question students reported, or one the teacher simply rereads): the question leaves the
//! grading (every copy is marked on the others), its key is replaced, or an option is accepted
//! as well as the key. Decisions are data: undoing one is dropping it.

use mcq_model::{Paper, Question};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Decision {
    /// Out of the grading: a paper of N questions is marked on N-1.
    Neutralize,
    /// These options are the right ones, in place of the key.
    Rekey(Vec<String>),
    /// These options are accepted as well as the key: ticking one is never a mistake. On a
    /// single-answer question, a copy that ticked one of them alone is right; on a multiple-answer
    /// one, they count neither for nor against the copy.
    AcceptAlso(Vec<String>),
}

/// A decision about one question.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Adjustment {
    pub question: String,
    pub decision: Decision,
}

impl Adjustment {
    pub fn neutralize(question: &str) -> Self {
        Self {
            question: question.to_string(),
            decision: Decision::Neutralize,
        }
    }

    pub fn rekey(question: &str, correct: &[&str]) -> Self {
        Self {
            question: question.to_string(),
            decision: Decision::Rekey(correct.iter().map(|id| id.to_string()).collect()),
        }
    }

    pub fn accept_also(question: &str, options: &[&str]) -> Self {
        Self {
            question: question.to_string(),
            decision: Decision::AcceptAlso(options.iter().map(|id| id.to_string()).collect()),
        }
    }
}

/// The decision that accepts `option` too, on top of the options already accepted on the
/// question: accepting a second answer keeps the first.
pub fn also(adjustments: &[Adjustment], question: &str, option: &str) -> Adjustment {
    let mut options: Vec<String> = adjustments
        .iter()
        .rev()
        .find(|a| a.question == question)
        .and_then(|a| match &a.decision {
            Decision::AcceptAlso(options) => Some(options.clone()),
            _ => None,
        })
        .unwrap_or_default();
    if !options.iter().any(|o| o == option) {
        options.push(option.to_string());
    }
    Adjustment {
        question: question.to_string(),
        decision: Decision::AcceptAlso(options),
    }
}

/// The options accepted as well as the key of `question`, if any.
pub fn accepted<'a>(adjustments: &'a [Adjustment], question: &str) -> &'a [String] {
    adjustments
        .iter()
        .find(|a| a.question == question)
        .and_then(|a| match &a.decision {
            Decision::AcceptAlso(options) => Some(options.as_slice()),
            _ => None,
        })
        .unwrap_or_default()
}

/// The ticks a copy is graded on once the decisions apply, `question` being the key in force:
/// an accepted option is left out, and on a single-answer question an accepted option ticked
/// alone stands for the key.
pub fn graded_ticks(
    question: &Question,
    adjustments: &[Adjustment],
    selected: &[String],
) -> Vec<String> {
    let accepted = accepted(adjustments, &question.id);
    if accepted.is_empty() {
        return selected.to_vec();
    }
    let single = question.correct_count() == 1;
    if single && selected.len() == 1 && accepted.contains(&selected[0]) {
        return question
            .options
            .iter()
            .filter(|o| o.is_correct)
            .map(|o| o.id.clone())
            .collect();
    }
    selected
        .iter()
        .filter(|id| !accepted.contains(id))
        .cloned()
        .collect()
}

/// The answer key once the decisions are applied, with the decisions that took effect. A
/// decision is dropped when its question is unknown, when a later one decides the same question,
/// or when a new key is empty, names an unknown option, or equals the current key.
pub fn apply(paper: &Paper, adjustments: &[Adjustment]) -> (Paper, Vec<Adjustment>) {
    let mut key = paper.clone();
    let mut applied: Vec<Adjustment> = Vec::new();
    for (i, adjustment) in adjustments.iter().enumerate() {
        if adjustments[i + 1..]
            .iter()
            .any(|later| later.question == adjustment.question)
        {
            continue;
        }
        let Some(question) = key
            .questions
            .iter_mut()
            .find(|q| q.id == adjustment.question)
        else {
            continue;
        };
        match &adjustment.decision {
            Decision::Neutralize => {}
            Decision::AcceptAlso(options) => {
                // Only wrong options can be accepted as well: a right one already is.
                let wrong = options
                    .iter()
                    .all(|id| question.option(id).is_some_and(|o| !o.is_correct));
                if options.is_empty() || !wrong {
                    continue;
                }
            }
            Decision::Rekey(correct) => {
                let known = correct.iter().all(|id| question.option(id).is_some());
                let same = question
                    .options
                    .iter()
                    .all(|o| o.is_correct == correct.contains(&o.id));
                if correct.is_empty() || !known || same {
                    continue;
                }
                for option in &mut question.options {
                    option.is_correct = correct.contains(&option.id);
                }
            }
        }
        applied.push(adjustment.clone());
    }
    (key, applied)
}

/// True when the question is out of the grading.
pub fn is_neutralized(adjustments: &[Adjustment], question: &str) -> bool {
    adjustments
        .iter()
        .any(|a| a.question == question && a.decision == Decision::Neutralize)
}

#[cfg(test)]
mod tests {
    use super::*;
    use mcq_model::{AnswerOption, Question};

    fn paper() -> Paper {
        let mut paper = Paper::new();
        paper.questions.push(Question {
            id: "q1".into(),
            options: ["a", "b", "c"]
                .iter()
                .map(|id| AnswerOption {
                    id: (*id).into(),
                    is_correct: *id == "a",
                    ..AnswerOption::default()
                })
                .collect(),
            ..Question::default()
        });
        paper
    }

    fn correct(paper: &Paper) -> Vec<String> {
        paper.questions[0]
            .options
            .iter()
            .filter(|o| o.is_correct)
            .map(|o| o.id.clone())
            .collect()
    }

    #[test]
    fn a_new_key_replaces_the_old_one() {
        let (key, applied) = apply(&paper(), &[Adjustment::rekey("q1", &["b"])]);
        assert_eq!(correct(&key), vec!["b"]);
        assert_eq!(applied.len(), 1);
    }

    #[test]
    fn the_last_decision_on_a_question_wins() {
        let decisions = [
            Adjustment::rekey("q1", &["b"]),
            Adjustment::neutralize("q1"),
        ];
        let (key, applied) = apply(&paper(), &decisions);
        assert_eq!(correct(&key), vec!["a"]);
        assert_eq!(applied, vec![Adjustment::neutralize("q1")]);
    }

    #[test]
    fn an_option_accepted_as_well_keeps_the_key() {
        let p = paper();
        let decisions = [Adjustment::accept_also("q1", &["b"])];
        let (key, applied) = apply(&p, &decisions);
        assert_eq!(correct(&key), vec!["a"], "the key stays");
        assert_eq!(applied.len(), 1);
        let q = &key.questions[0];
        let ticks = |s: &[&str]| {
            let s: Vec<String> = s.iter().map(|x| x.to_string()).collect();
            graded_ticks(q, &applied, &s)
        };
        assert_eq!(ticks(&["b"]), vec!["a"], "b alone counts as the key");
        assert_eq!(ticks(&["a"]), vec!["a"]);
        assert_eq!(ticks(&["c"]), vec!["c"]);
        // A second option accepted keeps the first.
        let both = also(&applied, "q1", "c");
        assert_eq!(both, Adjustment::accept_also("q1", &["b", "c"]));
        assert_eq!(
            also(std::slice::from_ref(&both), "q1", "c"),
            both,
            "no double"
        );
    }

    #[test]
    fn on_a_multiple_answer_question_an_accepted_option_counts_neither_way() {
        let mut p = paper();
        p.questions[0].options[1].is_correct = true;
        let applied = [Adjustment::accept_also("q1", &["c"])];
        let q = &p.questions[0];
        let s: Vec<String> = ["a", "b", "c"].iter().map(|x| x.to_string()).collect();
        assert_eq!(graded_ticks(q, &applied, &s), vec!["a", "b"]);
        // Accepting a right option says nothing new: dropped.
        let (_, applied) = apply(&p, &[Adjustment::accept_also("q1", &["a"])]);
        assert!(applied.is_empty());
    }

    #[test]
    fn decisions_that_change_nothing_are_dropped() {
        for useless in [
            Adjustment::neutralize("q9"),
            Adjustment::rekey("q1", &[]),
            Adjustment::rekey("q1", &["z"]),
            Adjustment::rekey("q1", &["a"]),
            Adjustment::accept_also("q1", &[]),
            Adjustment::accept_also("q1", &["z"]),
        ] {
            let (key, applied) = apply(&paper(), std::slice::from_ref(&useless));
            assert_eq!(key, paper(), "{useless:?}");
            assert!(applied.is_empty(), "{useless:?}");
        }
    }
}
