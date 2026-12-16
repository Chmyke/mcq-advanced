//! The scoring's wording, in English and French: the same sentences on the Studio's settings,
//! the student's intro and the printed paper.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lang {
    Fr,
    En,
}

impl Lang {
    /// French for a tag starting with `fr`, English otherwise.
    pub fn of_tag(tag: &str) -> Lang {
        if tag.starts_with("fr") {
            Lang::Fr
        } else {
            Lang::En
        }
    }
}

pub struct Texts {
    pub value: &'static str,
    pub value_alone: &'static str,
    pub multiple_partial: &'static str,
    pub multiple_all: &'static str,
    pub wrong: &'static str,
    pub wrong_partial: &'static str,
    pub wrong_free: &'static str,
    pub blank: &'static str,
    pub blank_free: &'static str,
    pub point: &'static str,
    pub points: &'static str,
    pub advice_free: &'static str,
    pub advice_better: &'static str,
    pub advice_never_worse: &'static str,
    pub advice_even: &'static str,
    pub advice_never_better: &'static str,
    pub advice_worse: &'static str,
    pub advice_depends: &'static str,
}

pub fn of(lang: Lang) -> &'static Texts {
    match lang {
        Lang::Fr => &FR,
        Lang::En => &EN,
    }
}

pub static EN: Texts = Texts {
    value: "Each question is worth 1 point; your total is converted to a mark out of 20, where one question weighs {v} / 20.",
    value_alone: "Each question is worth 1 point; your total is converted to a mark out of 20.",
    multiple_partial: "Questions with several answers: each right box ticked earns its share of the point, each wrong box ticked takes the same share off, never below 0 for the question.",
    multiple_all: "Questions with several answers: the point is earned only when all the right boxes, and only those, are ticked.",
    wrong: "A wrong answer takes off {p} {unit}, that is {p20} / 20.",
    wrong_partial: "A question with several answers counts as wrong only when it earns nothing.",
    wrong_free: "A wrong answer is worth 0: nothing more is taken off.",
    blank: "A question left blank takes off {p} {unit}, that is {p20} / 20.",
    blank_free: "A question left blank is worth 0.",
    point: "point",
    points: "points",
    advice_free: "A wrong answer costs nothing: answer every question.",
    advice_better: "Even at random, answering earns more on average than leaving a question blank: answer everything.",
    advice_never_worse: "At random, answering never earns less on average than leaving a question blank: answer everything.",
    advice_even: "At random, answering earns on average neither more nor less than leaving a question blank: answer when you have an idea.",
    advice_never_better: "At random, answering never earns more on average than leaving a question blank: answer only when you have an idea.",
    advice_worse: "At random, answering costs more on average than leaving a question blank: answer only when you have an idea.",
    advice_depends: "Depending on the question, a blind guess earns or costs points on average: answer when you have an idea.",
};

pub static FR: Texts = Texts {
    value: "Chaque question vaut 1\u{a0}point\u{202f}; le total est ramené à une note sur 20, où une question pèse {v} / 20.",
    value_alone: "Chaque question vaut 1\u{a0}point\u{202f}; le total est ramené à une note sur 20.",
    multiple_partial: "Questions à plusieurs réponses\u{a0}: chaque bonne case cochée rapporte sa part du point, chaque case cochée à tort en retire autant, sans descendre sous 0 pour la question.",
    multiple_all: "Questions à plusieurs réponses\u{a0}: le point n'est gagné que si toutes les bonnes cases, et elles seules, sont cochées.",
    wrong: "Une réponse fausse retire {p} {unit}, soit {p20} / 20.",
    wrong_partial: "Une question à plusieurs réponses ne compte comme fausse que si elle ne rapporte rien.",
    wrong_free: "Une réponse fausse vaut 0\u{a0}: rien n'est retiré en plus.",
    blank: "Une question sans réponse retire {p} {unit}, soit {p20} / 20.",
    blank_free: "Une question sans réponse vaut 0.",
    point: "point",
    points: "points",
    advice_free: "Une réponse fausse ne coûte rien\u{a0}: répondez à toutes les questions.",
    advice_better: "Même au hasard, répondre rapporte en moyenne plus que laisser vide\u{a0}: répondez à tout.",
    advice_never_worse: "Au hasard, répondre ne rapporte jamais moins en moyenne que laisser vide\u{a0}: répondez à tout.",
    advice_even: "Au hasard, répondre ne rapporte en moyenne ni plus ni moins que laisser vide\u{a0}: répondez quand vous avez une idée.",
    advice_never_better: "Au hasard, répondre ne rapporte jamais plus en moyenne que laisser vide\u{a0}: ne répondez que si vous avez une idée.",
    advice_worse: "Au hasard, répondre coûte en moyenne plus que laisser vide\u{a0}: ne répondez que si vous avez une idée.",
    advice_depends: "Selon la question, un hasard rapporte ou coûte des points en moyenne\u{a0}: répondez quand vous avez une idée.",
};
