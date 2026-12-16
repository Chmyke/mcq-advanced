//! ROLE:    the one description of a paper's scoring, shared by every screen that explains it:
//!          the Studio's settings, the student's intro and the printed paper.
//! OWNER:   pure functions over a paper; the wording lives in `texts.rs`.
//! INVARIANTS: the numbers are those `grade` applies (penalties in question points, the mark
//!             out of 20); the advice on guessing is true of every question of the paper.

use mcq_model::{Paper, Question, Scoring};

use crate::texts::{self, Lang};

/// Below this, an expected value counts as zero: 1/3 with four options stays neutral.
const TOLERANCE: f32 = 0.002;

/// What a student should do when unsure, given the penalties and each question's options.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GuessAdvice {
    /// A wrong answer costs nothing: guessing never loses a point.
    GuessingIsFree,
    /// On every question a blind guess is worth more than a blank, on average.
    Better,
    /// A blind guess is never worth less than a blank, and sometimes more.
    NeverWorse,
    /// On every question a blind guess is worth exactly a blank, on average.
    Even,
    /// A blind guess is never worth more than a blank, and sometimes less.
    NeverBetter,
    /// On every question a blind guess is worth less than a blank, on average.
    Worse,
    /// Worth more on some questions, less on others.
    Depends,
}

/// The scoring of a paper in numbers, as the mark out of 20 reads it.
#[derive(Debug, Clone, PartialEq)]
pub struct Scheme {
    pub questions: usize,
    /// What one question weighs in the mark out of 20; 0 without questions.
    pub question_on_20: f32,
    /// Some question expects several boxes.
    pub multiple: bool,
    pub partial: bool,
    /// Taken off for a wrong question, in question points, and out of 20.
    pub wrong: f32,
    pub wrong_on_20: f32,
    /// Taken off for a blank question, in question points, and out of 20.
    pub blank: f32,
    pub blank_on_20: f32,
    pub guess: GuessAdvice,
}

/// The scoring of `paper`, as `grade` applies it.
pub fn scheme(paper: &Paper) -> Scheme {
    let questions = paper.questions.len();
    let scale = if questions == 0 {
        0.0
    } else {
        20.0 / questions as f32
    };
    Scheme {
        questions,
        question_on_20: scale,
        multiple: paper.questions.iter().any(Question::is_multiple),
        partial: paper.scoring == Scoring::Partial,
        wrong: paper.penalty,
        wrong_on_20: paper.penalty * scale,
        blank: paper.unanswered_penalty,
        blank_on_20: paper.unanswered_penalty * scale,
        guess: guess_advice(paper),
    }
}

/// The expected points of a blind guess on `question`, penalty included: the student ticks as
/// many boxes as the question has right answers, picked at random. `None` without a right answer.
/// It reads the number of boxes to tick, not the key: the students' paper has no key.
pub fn blind_guess(question: &Question, scoring: Scoring, wrong_penalty: f32) -> Option<f32> {
    let n = question.options.len();
    let c = question.answers_to_tick().min(n);
    if c == 0 || n == 0 {
        return None;
    }
    let draws = c;
    let all = choose(n, draws);
    let mut expected = 0.0_f64;
    // `right` of the `draws` boxes ticked are right ones: hypergeometric.
    for right in 0..=draws {
        let wrong = draws - right;
        if wrong > n - c {
            continue;
        }
        let p = choose(c, right) * choose(n - c, wrong) / all;
        let credit = match scoring {
            Scoring::AllOrNothing => {
                if right == c && wrong == 0 {
                    1.0
                } else {
                    0.0
                }
            }
            Scoring::Partial => (right as f64 - wrong as f64).max(0.0) / c as f64,
        };
        // A question that earns nothing counts as wrong, and pays the penalty.
        let value = if credit > 0.0 {
            credit
        } else {
            -f64::from(wrong_penalty)
        };
        expected += p * value;
    }
    Some(expected as f32)
}

fn choose(n: usize, k: usize) -> f64 {
    if k > n {
        return 0.0;
    }
    (0..k).fold(1.0, |acc, i| acc * (n - i) as f64 / (i + 1) as f64)
}

/// Compares a blind guess with a blank on every question of the paper.
pub fn guess_advice(paper: &Paper) -> GuessAdvice {
    if paper.penalty == 0.0 {
        return GuessAdvice::GuessingIsFree;
    }
    let (mut better, mut even, mut worse) = (false, false, false);
    for question in &paper.questions {
        let Some(guess) = blind_guess(question, paper.scoring, paper.penalty) else {
            continue;
        };
        let margin = guess + paper.unanswered_penalty;
        if margin > TOLERANCE {
            better = true;
        } else if margin < -TOLERANCE {
            worse = true;
        } else {
            even = true;
        }
    }
    match (better, even, worse) {
        (true, _, true) => GuessAdvice::Depends,
        (true, false, false) => GuessAdvice::Better,
        (true, true, false) => GuessAdvice::NeverWorse,
        (false, true, true) => GuessAdvice::NeverBetter,
        (false, false, true) => GuessAdvice::Worse,
        // Even everywhere, or no question to judge.
        (false, _, false) => GuessAdvice::Even,
    }
}

/// The scoring in sentences, in the order a student reads it: what a question is worth and
/// weighs out of 20, how several boxes count, what a wrong answer and a blank take off.
pub fn describe(scheme: &Scheme, lang: Lang) -> Vec<String> {
    let t = texts::of(lang);
    let mut parts = Vec::new();
    if scheme.questions > 0 {
        parts.push(
            t.value
                .replace("{v}", &decimal(scheme.question_on_20, lang)),
        );
    } else {
        parts.push(t.value_alone.to_string());
    }
    if scheme.multiple {
        parts.push(
            if scheme.partial {
                t.multiple_partial
            } else {
                t.multiple_all
            }
            .to_string(),
        );
    }
    if scheme.wrong > 0.0 {
        parts.push(cost(t.wrong, scheme.wrong, scheme.wrong_on_20, lang));
        if scheme.multiple && scheme.partial {
            parts.push(t.wrong_partial.to_string());
        }
    } else {
        parts.push(t.wrong_free.to_string());
    }
    if scheme.blank > 0.0 {
        parts.push(cost(t.blank, scheme.blank, scheme.blank_on_20, lang));
    } else {
        parts.push(t.blank_free.to_string());
    }
    parts
}

/// What to do when unsure, true to the scoring: one sentence.
pub fn advice(guess: GuessAdvice, lang: Lang) -> &'static str {
    let t = texts::of(lang);
    match guess {
        GuessAdvice::GuessingIsFree => t.advice_free,
        GuessAdvice::Better => t.advice_better,
        GuessAdvice::NeverWorse => t.advice_never_worse,
        GuessAdvice::Even => t.advice_even,
        GuessAdvice::NeverBetter => t.advice_never_better,
        GuessAdvice::Worse => t.advice_worse,
        GuessAdvice::Depends => t.advice_depends,
    }
}

/// "Takes off 0.25 point, that is 0.83 / 20."
pub fn cost(template: &str, points: f32, on_20: f32, lang: Lang) -> String {
    template
        .replace("{p}", &decimal(points, lang))
        .replace("{unit}", point_unit(points, lang))
        .replace("{p20}", &decimal(on_20, lang))
}

/// Up to two decimals, without trailing zeros, with the language's separator: `0,63` in French.
pub fn decimal(value: f32, lang: Lang) -> String {
    // Halves round up, as a teacher rounds: 0.625 is 0.63.
    let rounded = (f64::from(value) * 100.0 + 1e-6).round() / 100.0;
    let text = format!("{rounded:.2}");
    let text = text.trim_end_matches('0').trim_end_matches('.');
    let text = if text == "-0" { "0" } else { text };
    match lang {
        Lang::Fr => text.replace('.', ","),
        Lang::En => text.to_string(),
    }
}

/// "point" or "points": French keeps the singular below 2, English only for exactly 1.
pub fn point_unit(value: f32, lang: Lang) -> &'static str {
    let t = texts::of(lang);
    let size = value.abs();
    let singular = match lang {
        Lang::Fr => size < 2.0,
        Lang::En => (size - 1.0).abs() < f32::EPSILON,
    };
    if singular { t.point } else { t.points }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mcq_model::AnswerOption;

    fn question(options: usize, correct: usize) -> Question {
        Question {
            options: (0..options)
                .map(|k| AnswerOption {
                    id: format!("o{k}"),
                    is_correct: k < correct,
                    ..AnswerOption::default()
                })
                .collect(),
            ..Question::default()
        }
    }

    fn close(a: Option<f32>, b: f32) -> bool {
        a.is_some_and(|a| (a - b).abs() < 1e-5)
    }

    #[test]
    fn a_blind_guess_on_one_answer_weighs_the_options() {
        let q = question(4, 1);
        assert!(close(blind_guess(&q, Scoring::Partial, 0.0), 0.25));
        assert!(close(blind_guess(&q, Scoring::Partial, 1.0 / 3.0), 0.0));
        assert!(close(blind_guess(&q, Scoring::AllOrNothing, 0.25), 0.0625));
        let tf = question(2, 1);
        assert!(close(
            blind_guess(&tf, Scoring::Partial, 1.0 / 3.0),
            1.0 / 3.0
        ));
        assert!(close(blind_guess(&tf, Scoring::Partial, 1.0), 0.0));
        assert_eq!(blind_guess(&question(3, 0), Scoring::Partial, 1.0), None);
    }

    #[test]
    fn a_blind_guess_on_several_answers_counts_boxes() {
        // 2 right out of 4, two boxes ticked: both right 1/6, one each 4/6, both wrong 1/6.
        let q = question(4, 2);
        assert!(close(
            blind_guess(&q, Scoring::AllOrNothing, 0.0),
            1.0 / 6.0
        ));
        // Partial: one right one wrong earns 0, so only both right earns.
        assert!(close(
            blind_guess(&q, Scoring::Partial, 0.5),
            1.0 / 6.0 - 5.0 / 6.0 * 0.5
        ));
    }

    #[test]
    fn the_advice_holds_for_every_question() {
        let mut paper = Paper::new();
        paper.questions = vec![question(4, 1), question(2, 1)];
        assert_eq!(guess_advice(&paper), GuessAdvice::GuessingIsFree);
        paper.penalty = 0.25;
        assert_eq!(guess_advice(&paper), GuessAdvice::Better);
        // Even on four options, better on true or false: never worse, not "neither".
        paper.penalty = 1.0 / 3.0;
        assert_eq!(guess_advice(&paper), GuessAdvice::NeverWorse);
        paper.penalty = 0.5;
        assert_eq!(guess_advice(&paper), GuessAdvice::Depends);
        paper.penalty = 1.0;
        assert_eq!(guess_advice(&paper), GuessAdvice::NeverBetter);
        paper.penalty = 2.0;
        assert_eq!(guess_advice(&paper), GuessAdvice::Worse);
        paper.unanswered_penalty = 1.0;
        paper.penalty = 1.0;
        // A blank costing a full point: any guess is better.
        assert_eq!(guess_advice(&paper), GuessAdvice::Better);
        paper.questions = vec![question(4, 1)];
        paper.unanswered_penalty = 0.0;
        paper.penalty = 1.0 / 3.0;
        assert_eq!(guess_advice(&paper), GuessAdvice::Even);
    }

    #[test]
    fn the_scheme_reads_in_question_points_and_out_of_20() {
        let mut paper = Paper::new();
        paper.questions = vec![question(4, 1); 6];
        paper.penalty = 0.25;
        let s = scheme(&paper);
        assert!((s.question_on_20 - 20.0 / 6.0).abs() < 1e-5);
        assert!((s.wrong_on_20 - 0.25 * 20.0 / 6.0).abs() < 1e-5);
        let fr = describe(&s, Lang::Fr).join(" ");
        assert!(fr.contains("pèse 3,33 / 20"), "{fr}");
        assert!(
            fr.contains("Une réponse fausse retire 0,25 point, soit 0,83 / 20."),
            "{fr}"
        );
        assert!(fr.contains("Une question sans réponse vaut 0."), "{fr}");
        assert!(!fr.contains("plusieurs réponses"), "{fr}");
        assert_eq!(advice(s.guess, Lang::Fr), texts::of(Lang::Fr).advice_better);

        paper.questions.push(question(4, 2));
        paper.scoring = Scoring::Partial;
        paper.penalty = 0.0;
        paper.unanswered_penalty = 2.0;
        let s = scheme(&paper);
        let en = describe(&s, Lang::En).join(" ");
        assert!(
            en.contains("each wrong box ticked takes the same share off"),
            "{en}"
        );
        assert!(en.contains("A wrong answer is worth 0"), "{en}");
        assert!(
            en.contains("A question left blank takes off 2 points, that is 5.71 / 20."),
            "{en}"
        );
        // The neutral sentence is never said of a scoring that makes it false.
        assert_ne!(advice(s.guess, Lang::En), texts::of(Lang::En).advice_even);
    }

    #[test]
    fn decimals_follow_the_language() {
        assert_eq!(decimal(0.625, Lang::Fr), "0,63");
        assert_eq!(decimal(2.0, Lang::En), "2");
        assert_eq!(decimal(-0.001, Lang::En), "0");
        assert_eq!(point_unit(1.5, Lang::Fr), "point");
        assert_eq!(point_unit(1.5, Lang::En), "points");
    }
}
