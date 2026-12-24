//! Interface texts of the Studio, in English and French. The paper's own text is never translated;
//! the validator's messages come from the core crates in both languages, shown in the interface
//! language with a link to the rules guide.

use mcq_model::{Issue, Location, Paper, Severity};
pub use mcq_player::texts::Lang;

#[derive(PartialEq)]
pub struct Texts {
    pub brand: &'static str,
    pub space_write: &'static str,
    pub space_settings: &'static str,
    pub space_publish: &'static str,
    pub new_paper: &'static str,
    pub new_paper_title: &'static str,
    pub confirm_replace: &'static str,
    pub import: &'static str,
    pub paste: &'static str,
    pub tip_paste: &'static str,
    /// The browser kept the clipboard to itself.
    pub paste_refused: &'static str,
    pub paste_not_paper: &'static str,
    /// Pasted text in a known format that cannot be read; the reason follows.
    pub paste_failed: &'static str,
    /// The title of a paper pasted without one, and of the theme of its questions without a
    /// category.
    pub pasted_title: &'static str,
    /// The help menu: the website's tutorial, its writing guide, and the AI prompt.
    pub help: &'static str,
    pub tip_help: &'static str,
    pub help_tutorial: &'static str,
    pub help_guide: &'static str,
    /// Help menu: the keys of the Studio, told in the status line.
    pub help_shortcuts: &'static str,
    pub shortcuts: &'static str,
    /// Help menu: how the mark is worked out, in the students' sentences.
    pub help_scoring: &'static str,
    /// Importing over a paper that has questions: `{mine}` and `{theirs}` count them.
    pub import_choice: &'static str,
    /// The same question when the questions come from pasted text.
    pub import_choice_pasted: &'static str,
    pub import_add: &'static str,
    pub import_replace: &'static str,
    pub cancel: &'static str,
    /// After an import added to the paper; `{n}`.
    pub imported_added: &'static str,
    /// The themes a bank's questions went to, to rename if needed; `{themes}`.
    pub imported_themes: &'static str,
    /// The link from a validator message to its explanation; the code is its tip.
    pub why: &'static str,
    pub welcome_title: &'static str,
    pub welcome_text: &'static str,
    pub welcome_write: &'static str,
    pub welcome_write_hint: &'static str,
    pub welcome_import_hint: &'static str,
    pub copy_prompt: &'static str,
    pub welcome_ai_hint: &'static str,
    pub welcome_demo: &'static str,
    pub welcome_demo_hint: &'static str,
    pub prompt_copied: &'static str,
    pub prompt_saved: &'static str,
    pub prompt_file: &'static str,
    /// In place of the validator's list while the question is still empty.
    pub untouched_hint: &'static str,
    pub export_qcmz: &'static str,
    pub export_source: &'static str,
    pub export_student: &'static str,
    pub export_moodle: &'static str,
    /// One line under each export, saying what the file is for.
    pub export_qcmz_help: &'static str,
    pub export_source_help: &'static str,
    pub export_student_help: &'static str,
    pub export_moodle_help: &'static str,
    /// Under the exports that carry the answers.
    pub export_has_answers: &'static str,
    /// `{file}`: after every export or download.
    pub file_downloaded: &'static str,
    /// `{file}`, `{n}` questions.
    pub moodle_downloaded: &'static str,
    pub theme_light: &'static str,
    pub theme_dark: &'static str,
    pub restored: &'static str,
    pub imported: &'static str,
    pub link_failed: &'static str,
    pub not_a_paper: &'static str,
    /// Why a file is not a paper: not text, or text in no known format.
    pub not_text: &'static str,
    pub unknown_format: &'static str,
    /// A student package or copy picked in Import, opened in Correct instead.
    pub opened_in_correct: &'static str,
    /// The teacher key picked in Import.
    pub file_is_key: &'static str,
    pub not_a_media: &'static str,
    pub no_question_for_media: &'static str,
    pub mic_unavailable: &'static str,
    pub saved_locally: &'static str,
    pub close: &'static str,
    pub tip_new: &'static str,
    pub tip_import: &'static str,
    pub export: &'static str,
    pub tip_export: &'static str,
    pub tip_theme_light: &'static str,
    pub tip_theme_dark: &'static str,
    pub tip_space_write: &'static str,
    pub tip_space_settings: &'static str,
    pub tip_space_publish: &'static str,
    pub tip_space_correct: &'static str,
    pub tip_add_question: &'static str,
    pub tip_add_answer: &'static str,
    pub tip_add_theme: &'static str,
    pub tip_add_text: &'static str,
    pub tip_add_code: &'static str,
    pub tip_add_formula: &'static str,
    pub tip_add_media: &'static str,
    pub tip_record: &'static str,
    pub tip_question_up: &'static str,
    pub tip_question_down: &'static str,
    pub tip_duplicate: &'static str,
    pub tip_delete: &'static str,
    pub tip_answer_up: &'static str,
    pub tip_answer_down: &'static str,
    pub remove: &'static str,
    pub stop: &'static str,
    pub tip_theme_up: &'static str,
    pub tip_theme_down: &'static str,
    pub tip_preview_computer: &'static str,
    pub tip_preview_phone: &'static str,
    pub tip_preview_light: &'static str,
    pub tip_preview_dark: &'static str,
    pub print: &'static str,
    pub download: &'static str,
    pub tip_download_again: &'static str,
    /// The way back from a gesture, in the status line; Ctrl+Z and Ctrl+Y do the same.
    pub undo: &'static str,
    pub redo: &'static str,
    pub tip_undo: &'static str,
    pub tip_redo: &'static str,
    /// Before the gesture just undone: "Undone: question 4 deleted."
    pub undone: &'static str,
    /// Each gesture of the history, in the order of `state::Gesture`; `{n}` is a question's
    /// number, `{letter}` an answer's, `{title}` a theme's name.
    pub gestures: [&'static str; 15],
    /// A change of type and its answers, in the order of `state::Answers`: `{n}` the question,
    /// `{c}` how many answers.
    pub kind_changes: [&'static str; 4],
    /// What a typing run changed, in the order of `state::Part`; `{letter}` an answer's.
    pub parts: [&'static str; 13],
    /// After a part of a question: `{n}` its number.
    pub of_question: &'static str,
    /// A removed question given back: `{n}` its number.
    pub question_restored: &'static str,

    pub questions: &'static str,
    pub add_question: &'static str,
    pub drag_question: &'static str,
    pub no_statement: &'static str,
    pub state_error: &'static str,
    pub state_warning: &'static str,
    pub state_ok: &'static str,
    /// The name of the legend of the dots, under the list.
    pub list_legend: &'static str,
    pub rename_theme: &'static str,
    pub tip_rename_theme: &'static str,
    /// The last entry of a question's theme menu: creates a theme and moves the question there.
    pub new_theme_option: &'static str,
    pub kind_label: &'static str,
    pub empty_paper: &'static str,

    pub question: &'static str,
    pub id: &'static str,
    pub id_empty: &'static str,
    pub id_bad: &'static str,
    pub id_taken: &'static str,
    pub theme: &'static str,
    pub level: &'static str,
    /// What the levels mean (Bloom's), in one sentence: the tip of the level menu.
    pub level_hint: &'static str,
    pub level_short: &'static str,
    pub levels: [&'static str; 6],
    pub seconds: &'static str,
    /// Under an empty time: `{s}`, the seconds the level gives.
    pub seconds_auto: &'static str,
    /// Next to a field never shown to students.
    pub private: &'static str,
    pub kind_single: &'static str,
    pub kind_multiple: &'static str,
    pub kind_true_false: &'static str,
    pub move_up: &'static str,
    pub move_down: &'static str,
    pub duplicate: &'static str,
    pub delete: &'static str,

    pub statement: &'static str,
    pub add_text: &'static str,
    pub add_code: &'static str,
    pub add_formula: &'static str,
    /// The formula menu's entries, in the order of `state::FORMULA_PALETTE`.
    pub palette: [&'static str; 9],
    /// The formula menu's last entry: an example formula on its own line.
    pub formula_line: &'static str,
    pub formula_hint: &'static str,
    pub add_media: &'static str,
    pub record: &'static str,
    pub stop_recording: &'static str,
    /// In the empty statement.
    pub statement_placeholder: &'static str,
    pub text_block: &'static str,
    pub code_block: &'static str,
    pub language: &'static str,
    pub highlighted_lines: &'static str,
    pub alt_text: &'static str,
    pub alt_hint: &'static str,
    pub block_up: &'static str,
    pub block_down: &'static str,
    pub block_remove: &'static str,

    pub answers: &'static str,
    /// Above the answers of a multiple-answer question.
    pub answers_hint: &'static str,
    /// Above the answers of a single-answer or true-or-false question.
    pub answers_hint_single: &'static str,
    pub answer_placeholder: &'static str,
    pub explanation: &'static str,
    /// Next to the fields the student reads in the correction.
    pub student_sees: &'static str,
    /// In the empty explanation of an answer.
    pub explanation_why: &'static str,
    pub correct: &'static str,
    pub add_answer: &'static str,
    pub remove_answer: &'static str,
    pub rule: &'static str,
    pub rule_placeholder: &'static str,
    pub review: &'static str,
    pub review_placeholder: &'static str,

    pub validator: &'static str,
    pub class_results: &'static str,
    /// `{percent}`, `{asked}`, `{blank}`, `{seconds}`.
    pub class_summary: &'static str,
    pub class_small: &'static str,
    /// `{percent}`, `{picked}`.
    pub class_answer: &'static str,
    /// Shown beside the right answer's bar, with a tick.
    pub class_correct: &'static str,
    /// The row of the copies that left the question blank.
    pub class_blank_row: &'static str,
    pub class_unmatched: &'static str,
    pub no_issue: &'static str,
    pub severity_error: &'static str,
    pub severity_warning: &'static str,
    pub severity_info: &'static str,
    /// Under the advice about several right answers: the setting that announces their number.
    pub answer_count_link: &'static str,
    /// Names of the places an issue points to: the paper, a line, a question, a theme.
    pub at_paper: &'static str,
    pub at_line: &'static str,
    pub at_question: &'static str,
    pub at_theme: &'static str,
    pub rules_guide: &'static str,

    pub preview: &'static str,
    pub preview_computer: &'static str,
    pub preview_phone: &'static str,
    /// The preview's theme button, named after the theme it shows.
    pub preview_dark: &'static str,
    pub preview_light: &'static str,
    pub preview_tabs: &'static str,
    pub preview_question: &'static str,
    pub preview_correction: &'static str,
    pub preview_question_hint: &'static str,
    pub preview_correction_hint: &'static str,

    pub settings_paper: &'static str,
    pub title: &'static str,
    pub description: &'static str,
    pub paper_lang: &'static str,
    pub paper_languages: &'static str,
    pub paper_languages_hint: &'static str,
    pub notes: &'static str,
    pub settings_time: &'static str,
    pub duration: &'static str,
    pub estimated: &'static str,
    /// How the estimate is made, and how to correct it.
    pub estimated_hint: &'static str,
    /// The time limit never closes a copy: said to the teacher as to the students.
    pub duration_soft: &'static str,
    /// The paper's language when none is written.
    pub lang_unset: &'static str,
    pub minutes: &'static str,
    pub settings_scoring: &'static str,
    pub scoring_all_or_nothing: &'static str,
    pub scoring_partial: &'static str,
    pub penalty: &'static str,
    pub unanswered_penalty: &'static str,
    /// Before the scoring's sentences, the same the students read.
    pub scoring_students_read: &'static str,
    pub settings_exam: &'static str,
    pub shuffle_questions: &'static str,
    pub shuffle_options: &'static str,
    pub show_answer_count: &'static str,
    pub allow_extra_time: &'static str,
    /// The fold of what most questions leave as it is.
    pub more: &'static str,
    pub themes: &'static str,
    pub theme_title: &'static str,
    pub course_ref: &'static str,
    pub add_theme: &'static str,
    pub new_theme: &'static str,
    pub remove_theme: &'static str,
    pub paper_findings: &'static str,

    pub publish_blocked: &'static str,
    pub identity: &'static str,
    pub load_identity: &'static str,
    pub key_have_one: &'static str,
    pub key_only_here: &'static str,
    pub key_saved: &'static str,
    pub key_needed: &'static str,
    pub key_save: &'static str,
    pub key_save_why: &'static str,
    pub key_load_other: &'static str,
    pub key_confirm_forget: &'static str,
    pub way_room: &'static str,
    pub way_room_help: &'static str,
    pub way_room_elsewhere: &'static str,
    pub way_file: &'static str,
    pub way_file_help: &'static str,
    pub open_room: &'static str,
    pub reopen_room: &'static str,
    pub reopen_room_help: &'static str,
    pub link_help: &'static str,
    pub copy_link: &'static str,
    pub link_copied: &'static str,
    pub room_title: &'static str,
    pub room_qr: &'static str,
    pub room_scan: &'static str,
    pub room_same_wifi: &'static str,
    pub room_full_screen: &'static str,
    pub room_full_screen_tip: &'static str,
    pub room_help: &'static str,
    pub room_no_network: &'static str,
    pub room_other_address: &'static str,
    pub room_handed_in: &'static str,
    pub room_writing: &'static str,
    pub room_collected: &'static str,
    pub room_empty: &'static str,
    pub room_row_in: &'static str,
    pub room_row_silent: &'static str,
    pub room_end: &'static str,
    pub room_confirm_end: &'static str,
    pub room_confirm_end_writing: &'static str,
    pub room_safe: &'static str,
    pub room_see_results: &'static str,
    pub room_show_correction: &'static str,
    pub room_correction_shown: &'static str,
    pub room_close: &'static str,
    pub room_confirm_close: &'static str,
    pub room_folder: &'static str,
    pub room_not_here: &'static str,
    pub room_no_port: &'static str,
    pub room_no_folder: &'static str,
    pub room_bad_package: &'static str,
    pub room_help_lines: [&'static str; 3],
    pub passphrase: &'static str,
    pub unlock: &'static str,
    pub new_passphrase: &'static str,
    pub confirm_passphrase: &'static str,
    pub identity_kept: &'static str,
    pub identity_forget: &'static str,
    /// Once unlocked: lock the key again, or change it for another teacher's (shared computer).
    pub identity_lock: &'static str,
    pub identity_lock_tip: &'static str,
    /// The identity file the Studio downloads, in the interface language.
    pub identity_file: &'static str,
    pub show_passphrase: &'static str,
    pub hide_passphrase: &'static str,
    /// `{n}` characters typed so far, `{min}` needed.
    pub passphrase_count: &'static str,
    /// Under the Publish button while no identity is unlocked.
    pub publish_needs_identity: &'static str,
    /// `{n}`: warnings left when publishing is allowed.
    pub publish_warnings: &'static str,
    pub publish_advice: &'static str,
    pub severity_advice: &'static str,
    /// The repeated advice summed up for the paper, in the order of `state::REPEATED_ADVICE`.
    pub advice_summaries: [&'static str; 4],
    pub distribute_title: &'static str,
    /// `{file}` is the package's name.
    pub distribute_steps: [&'static str; 4],
    pub wrong_passphrase: &'static str,
    pub passphrases_differ: &'static str,
    pub passphrase_too_short: &'static str,
    pub mode: &'static str,
    pub mode_practice: &'static str,
    /// Checkbox, then what the code is for, under it.
    pub with_opening_code: &'static str,
    pub opening_code_help: &'static str,
    pub with_end_code: &'static str,
    pub end_code_help: &'static str,
    pub publish: &'static str,
    pub working: &'static str,
    pub published: &'static str,
    pub download_again: &'static str,
    pub opening_code: &'static str,
    pub end_code: &'static str,
    pub end_code_hint: &'static str,
    pub print_sheet: &'static str,
    pub sheet_questions: &'static str,
    pub sheet_duration: &'static str,
    pub no_limit: &'static str,
    pub sheet_steps: [&'static str; 3],
    /// Replaces the third step when the paper opens without a code.
    pub sheet_name_only: &'static str,
    pub sheet_correction_later: &'static str,
    pub sheet_practice: &'static str,
    /// `{title}`, then the mode in capitals.
    pub sheet_title: &'static str,
    /// On the room sheet of a paper with an opening code.
    pub sheet_has_code: &'static str,
    /// The mode pills: exam, practice.
    pub mode_exam_short: &'static str,
    pub mode_practice_short: &'static str,
    /// Words of the package file names: `[exam, practice]`, ASCII only.
    pub package_words: [&'static str; 2],
    /// Under the code checkboxes.
    pub code_on_publish: &'static str,
    /// `{n}`: the warnings listed above the Publish button.
    pub publish_findings: &'static str,
    /// `{n}`: a question's number.
    pub go_to_question: &'static str,
    pub go_to_settings: &'static str,
    /// The result no longer matches the choices, or the paper changed since.
    pub stale_choices: &'static str,
    pub stale_paper: &'static str,
    pub print_teacher_sheet: &'static str,
    /// `{title}`.
    pub teacher_sheet_title: &'static str,
    pub teacher_sheet_keep: &'static str,
    pub teacher_sheet_package: &'static str,
    pub teacher_sheet_opening_when: &'static str,
    pub teacher_sheet_end_when: &'static str,
    pub teacher_sheet_none: &'static str,
    /// In Correct, for an exam with an end code.
    pub end_code_line: &'static str,
    /// In place of the end code while no key is unlocked.
    pub end_code_needs_key: &'static str,
    /// Publish after a reload: the last publication kept in this browser.
    pub earlier_title: &'static str,
    pub earlier_hint: &'static str,
    pub finding_end_code: &'static str,
    pub end_code_unknown: &'static str,
    /// The printed paper and its answer key.
    pub paper_title: &'static str,
    pub paper_help_shuffled: &'static str,
    pub paper_help_in_order: &'static str,
    pub show_paper: &'static str,
    pub hide_paper: &'static str,
    pub print_paper: &'static str,
    pub print_paper_key: &'static str,
    /// The line where the student writes their name, in the paper's language.
    pub paper_name_line: &'static str,
    /// `{title}`.
    pub paper_key_title: &'static str,
    pub paper_key_keep: &'static str,
    pub paper_key_answer: &'static str,
    pub space_correct: &'static str,
    pub correction: &'static CorrectTexts,
    pub demo: &'static DemoTexts,
    /// Picks the language of the validator's messages.
    pub lang: Lang,
}

impl Texts {
    /// A validator message in the interface language.
    /// A message of the core as a teacher reads it: names written as code (`Q7`) are quoted
    /// instead, as in the rest of the interface.
    pub fn issue(&self, issue: &Issue) -> String {
        self.quoted(issue.message_in(self.lang == Lang::Fr))
    }

    /// `text` between the language's quotation marks.
    pub fn quote(&self, text: &str) -> String {
        match self.lang {
            Lang::Fr => format!("« {text} »"),
            Lang::En => format!("“{text}”"),
        }
    }

    /// Every `code` span of `text` between the language's quotation marks.
    pub fn quoted(&self, text: &str) -> String {
        text.split('`')
            .enumerate()
            .map(|(k, part)| {
                if k % 2 == 1 {
                    self.quote(part)
                } else {
                    part.to_string()
                }
            })
            .collect()
    }

    /// A validator message as the editor shows it: where the core names the file's syntax
    /// (`RULE:`, `[x]`...), the editor names the field to fill instead.
    pub fn form_issue(&self, issue: &Issue) -> String {
        let fields: [(&str, String); 5] = match self.lang {
            Lang::Fr => [
                (
                    "marquez la bonne avec `[x]`",
                    "cochez le rond ou la case de la bonne réponse".to_string(),
                ),
                ("ajoutez `RULE:`", format!("remplissez « {} »", self.rule)),
                (
                    "ajoutez `COURSE:` au thème ou `REVIEW:` à la question",
                    format!(
                        "remplissez « {} » sous la question, ou celui du thème dans {}",
                        self.review, self.space_settings
                    ),
                ),
                (
                    "ajoutez de `level 1` à `level 5`",
                    format!("choisissez-le dans « {} »", self.level),
                ),
                (
                    "ajoutez `title:` dans l'en-tête",
                    format!("remplissez « {} » dans {}", self.title, self.space_settings),
                ),
            ],
            Lang::En => [
                (
                    "mark it with `[x]`",
                    "tick the circle or box beside the right answer".to_string(),
                ),
                ("add `RULE:`", format!("fill in “{}”", self.rule)),
                (
                    "add `COURSE:` to the theme or `REVIEW:` to the question",
                    format!(
                        "fill in “{}” under the question, or the theme's in {}",
                        self.review, self.space_settings
                    ),
                ),
                (
                    "add `level 1` to `level 5`",
                    format!("choose one in “{}”", self.level),
                ),
                (
                    "add `title:` to the header",
                    format!("fill in “{}” in {}", self.title, self.space_settings),
                ),
            ],
        };
        let mut text = issue.message_in(self.lang == Lang::Fr).to_string();
        for (syntax, field) in &fields {
            text = text.replace(syntax, field);
        }
        self.quoted(&text)
    }

    /// How many errors and warnings the validator reports, as a screen reader announces it.
    pub fn issue_count(&self, issues: &[&Issue]) -> String {
        let count = |severity| issues.iter().filter(|i| i.severity == severity).count();
        let (errors, warnings) = (count(Severity::Error), count(Severity::Warning));
        let words = match self.lang {
            Lang::Fr => [
                ("aucune erreur", "erreur", "erreurs"),
                ("aucun avertissement", "avertissement", "avertissements"),
            ],
            Lang::En => [
                ("no error", "error", "errors"),
                ("no warning", "warning", "warnings"),
            ],
        };
        let say = |n: usize, (none, one, many): (&str, &str, &str)| match n {
            0 => none.to_string(),
            1 => format!("1 {one}"),
            n => format!("{n} {many}"),
        };
        let text = format!("{}, {}", say(errors, words[0]), say(warnings, words[1]));
        // A sentence starts with a capital.
        let mut chars = text.chars();
        chars.next().map_or(text.clone(), |first| {
            first.to_uppercase().chain(chars).collect()
        })
    }

    /// The banner's sentence for a gesture done, or just undone: "Undone: typing in
    /// explanation B, question 6."
    pub fn announce(&self, announce: &crate::state::Announce) -> String {
        use crate::state::Gesture;
        match &announce.gesture {
            // Taken back from the banner: told as an undo; undone in turn, as done again.
            Gesture::TakenBack(inner) => self.announce(&crate::state::Announce {
                gesture: (**inner).clone(),
                undone: !announce.undone,
                step: announce.step,
            }),
            Gesture::QuestionRemoved(n) if announce.undone => {
                fill(self.question_restored, &[("n", n.to_string())])
            }
            gesture => {
                let sentence = self.gesture_sentence(gesture);
                if !announce.undone {
                    return sentence;
                }
                // "Undone: question 4 deleted.": the sentence goes on after the colon.
                let mut chars = sentence.chars();
                let rest: String = chars
                    .next()
                    .map(|first| first.to_lowercase().chain(chars).collect())
                    .unwrap_or_default();
                format!("{} {rest}", self.undone)
            }
        }
    }

    fn gesture_sentence(&self, gesture: &crate::state::Gesture) -> String {
        use crate::state::{Answers, Gesture, Part};
        let (k, values): (usize, Vec<(&str, String)>) = match gesture {
            Gesture::Typing(n, part) => {
                let (index, letter) = match part {
                    Part::Statement => (0, ' '),
                    Part::Answer(l) => (1, *l),
                    Part::Explanation(l) => (2, *l),
                    Part::Rule => (3, ' '),
                    Part::Revise => (4, ' '),
                    Part::Level => (5, ' '),
                    Part::Time => (6, ' '),
                    Part::Code => (7, ' '),
                    Part::Caption => (8, ' '),
                    Part::Ticks => (9, ' '),
                    Part::Id => (10, ' '),
                    Part::Settings => (11, ' '),
                    Part::ThemeName => (12, ' '),
                };
                let mut text = fill(self.parts[index], &[("letter", letter.to_string())]);
                if *n > 0 {
                    text.push_str(&fill(self.of_question, &[("n", n.to_string())]));
                }
                text.push('.');
                let mut chars = text.chars();
                return chars
                    .next()
                    .map(|first| first.to_uppercase().chain(chars).collect())
                    .unwrap_or_default();
            }
            Gesture::KindChanged(n, answers) => {
                let (index, c) = match answers {
                    Answers::Kept => (0, 0),
                    Answers::SetAside(c) => (1, *c),
                    Answers::Unticked => (2, 0),
                    Answers::Restored(c) => (3, *c),
                };
                return fill(
                    self.kind_changes[index],
                    &[("n", n.to_string()), ("c", c.to_string())],
                );
            }
            Gesture::TakenBack(inner) => return self.gesture_sentence(inner),
            Gesture::QuestionAdded => (1, vec![]),
            Gesture::QuestionRemoved(n) => (2, vec![("n", n.to_string())]),
            Gesture::QuestionDuplicated => (3, vec![]),
            Gesture::QuestionMoved => (4, vec![]),
            Gesture::AnswerAdded => (6, vec![]),
            Gesture::AnswerRemoved(_, letter) => (7, vec![("letter", letter.to_string())]),
            Gesture::AnswerMoved => (8, vec![]),
            Gesture::BlockAdded => (9, vec![]),
            Gesture::BlockRemoved(_) => (10, vec![]),
            Gesture::BlockMoved => (11, vec![]),
            Gesture::ThemeAdded => (12, vec![]),
            Gesture::ThemeRemoved(title) => (13, vec![("title", title.clone())]),
            Gesture::ThemeMoved => (14, vec![]),
        };
        fill(self.gestures[k], &values)
    }

    /// The sentence that sums up a repeated advice for the whole paper.
    pub fn advice_summary(&self, code: &str) -> &'static str {
        crate::state::REPEATED_ADVICE
            .iter()
            .position(|c| *c == code)
            .map_or("", |k| self.advice_summaries[k])
    }

    /// Where an issue was found, in the interface language, as the prefix of its message.
    /// A theme is named by its title, as the teacher wrote it, not by its id in the file.
    pub fn place(&self, location: &Location, paper: &Paper) -> String {
        let place = match location {
            Location::Paper => self.at_paper.to_string(),
            Location::Line(n) => format!("{} {n}", self.at_line),
            Location::Question(id) => format!("{} {id}", self.at_question),
            Location::Theme(id) => {
                let title = paper
                    .themes
                    .iter()
                    .find(|theme| &theme.id == id && !theme.title.trim().is_empty())
                    .map_or(id.as_str(), |theme| theme.title.as_str());
                match self.lang {
                    Lang::Fr => format!("{} « {title} »", self.at_theme),
                    Lang::En => format!("{} “{title}”", self.at_theme),
                }
            }
        };
        // French puts a space before the colon.
        let colon = if self.lang == Lang::Fr { " :" } else { ":" };
        format!("{place}{colon} ")
    }
}

/// The desktop window keeps the draft in its own web view's storage, on this computer: no browser
/// for the teacher to think of.
const ON_DESKTOP: bool = cfg!(feature = "desktop");

/// The Studio's texts in the interface language.
pub fn texts(lang: Lang) -> &'static Texts {
    match lang {
        Lang::En => &EN,
        Lang::Fr => &FR,
    }
}

pub static EN: Texts = Texts {
    brand: "MCQ Advanced Studio",
    space_write: "Write",
    space_settings: "Settings",
    space_publish: "Publish",
    new_paper: "New",
    new_paper_title: "New paper",
    confirm_replace: "Replace the current paper? Export it first to keep it.",
    import: "Import",
    paste: "Paste a paper",
    tip_paste: "Paste a paper copied from an AI's answer or a text editor",
    paste_refused: "The browser did not give access to the clipboard: click an empty part of the page and press Ctrl+V.",
    paste_not_paper: "The clipboard holds no paper the Studio can read. Pasted as text, it reads: the whole answer of an AI given the Studio's prompt (Help menu), a .qcm.md paper, and Moodle XML, GIFT, Aiken or CSV banks (CSV with its header row). For a file, use Import.",
    paste_failed: "The pasted text could not be read",
    pasted_title: "Imported questions",
    help: "Help",
    tip_help: "Help: getting started, writing guide, AI prompt",
    help_tutorial: "Getting started (website)",
    help_guide: "Writing a good quiz (website)",
    help_shortcuts: "Keyboard shortcuts",
    shortcuts: "Ctrl+Z: undo the last gesture, named in this bar (outside a text field; inside one, it undoes your typing). Ctrl+Y: redo it. Changing a question to true or false sets its answers aside: choose its earlier type again to get them back.",
    help_scoring: "How the mark is worked out",
    import_choice: "Your paper has {mine} {mine:question|questions}; the file brings {theirs}. Add them after yours, or replace your paper?",
    import_choice_pasted: "Your paper has {mine} {mine:question|questions}; the pasted text brings {theirs}. Add them after yours, or replace your paper?",
    import_add: "Add to my paper",
    import_replace: "Replace my paper",
    cancel: "Cancel",
    imported_added: "{n} {n:question added|questions added} at the end of your paper.",
    imported_themes: "{count:Theme|Themes} of the imported questions: {themes}. Rename in Settings if needed.",
    why: "Why?",
    welcome_title: "Write a quiz",
    welcome_text: "Four ways to start. Whatever you pick, everything stays in this browser: no account, no server.",
    welcome_write: "Write a question",
    welcome_write_hint: "Type it here: the validator comments as you write and the student preview follows below.",
    welcome_import_hint: "A paper (.qcmz, .qcm.md) or a Moodle XML, GIFT, Aiken or CSV bank.",
    copy_prompt: "Copy the AI prompt",
    welcome_ai_hint: "Paste it into your AI with your course at the end, copy its whole answer, then press Paste a paper.",
    welcome_demo: "See a sample class",
    welcome_demo_hint: "A fictional paper and 32 copies already corrected, with a short tour.",
    prompt_copied: "Prompt copied: paste it into your AI, add your course at the end, then press Paste a paper here with its answer.",
    prompt_saved: "The browser kept the clipboard to itself: the prompt was saved as a text file to open and copy.",
    prompt_file: "mcq-advanced-ai-prompt.txt",
    untouched_hint: "The validator comments on the question as soon as you write it.",
    export_qcmz: "Save the full MCQ (.qcmz)",
    export_source: "Editable text version (.qcm.md)",
    export_student: "Paper to print (without answers)",
    export_moodle: "Moodle question bank (XML)",
    export_qcmz_help: "To open again here: questions, settings and images.",
    export_source_help: "The MCQ as text, to edit in any editor or give to an AI.",
    export_student_help: "A page to print or save as PDF, with its answer key apart.",
    export_moodle_help: "To import into the question bank of Moodle.",
    export_has_answers: "Holds the answers: never give it to students.",
    file_downloaded: if ON_DESKTOP {
        "File offered for saving: {file}"
    } else {
        "File downloaded: {file}"
    },
    moodle_downloaded: if ON_DESKTOP {
        "Moodle bank offered for saving: {file} ({n} {n:question|questions})."
    } else {
        "Moodle bank downloaded: {file} ({n} {n:question|questions})."
    },
    theme_light: "Light",
    theme_dark: "Dark",
    restored: if ON_DESKTOP {
        "Your draft was restored from this computer."
    } else {
        "Your draft was restored from this browser."
    },
    imported: "Paper imported.",
    link_failed: "The paper named by the link could not be loaded.",
    not_a_paper: "This file is neither a paper (.qcmz, .qcm.md) nor a bank (GIFT, Moodle XML, Aiken, CSV)",
    not_text: "it is not a text file",
    unknown_format: "its format is not one of these",
    opened_in_correct: "This file is a student package or a copy: it opens in Correct, not in the editor. Here it is.",
    file_is_key: "This file is your teacher key: load it in Publish or Correct, not in the editor.",
    not_a_media: "Only images, sounds and videos can be added to a statement.",
    no_question_for_media: "Select a question before adding media.",
    mic_unavailable: "The microphone is not available (refused or missing).",
    saved_locally: if ON_DESKTOP {
        "Saved on this computer"
    } else {
        "Saved in this browser"
    },
    close: "Close",
    tip_new: "Start a new, empty paper",
    tip_import: "Import a paper (.qcmz, .qcm.md, Moodle XML, GIFT, Aiken, CSV)",
    export: "Export",
    tip_export: "Export your paper to a file",
    tip_theme_light: "Switch to the light theme",
    tip_theme_dark: "Switch to the dark theme",
    tip_space_write: "Write and edit your questions",
    tip_space_settings: "Settings of the paper: title, time, scoring, themes",
    tip_space_publish: "Publish your paper for your students",
    tip_space_correct: "Correct your students' copies",
    tip_add_question: "Add a question to this theme",
    tip_add_answer: "Add an answer",
    tip_add_theme: "Add a theme",
    tip_add_text: "Add a text paragraph",
    tip_add_code: "Add a code block",
    tip_add_formula: "Add a formula",
    tip_add_media: "Image or sound: add an image, a sound or a video",
    tip_record: "Record a sound with the microphone",
    tip_question_up: "Move this question up",
    tip_question_down: "Move this question down",
    tip_duplicate: "Duplicate this question",
    tip_delete: "Delete this question",
    tip_answer_up: "Move this answer up",
    tip_answer_down: "Move this answer down",
    remove: "Remove",
    stop: "Stop",
    tip_theme_up: "Move this theme up",
    tip_theme_down: "Move this theme down",
    tip_preview_computer: "Preview on a computer",
    tip_preview_phone: "Preview on a phone",
    tip_preview_light: "Preview: dark. Show the preview in the light theme",
    tip_preview_dark: "Preview: light. Show the preview in the dark theme",
    print: "Print",
    download: "Download",
    tip_download_again: "Download the package again",
    undo: "Undo",
    redo: "Redo",
    tip_undo: "Undo this (Ctrl+Z)",
    tip_redo: "Redo this (Ctrl+Y)",
    undone: "Undone:",
    gestures: [
        "Text typed.",
        "Question added.",
        "Question {n} deleted.",
        "Question duplicated.",
        "Question moved.",
        "Type of question {n} changed.",
        "Answer added.",
        "Answer {letter} removed.",
        "Answer moved.",
        "Block added.",
        "Block removed.",
        "Block moved.",
        "Theme added.",
        "Theme “{title}” deleted.",
        "Theme moved.",
    ],
    kind_changes: [
        "Type of question {n} changed.",
        "Question {n} is now true or false: its {c} written {c:answer is|answers are} set aside. Choose its earlier type again to get {c:it|them} back.",
        "Question {n} now has one answer: the other right answers were unticked.",
        "Question {n}: its {c} written {c:answer is|answers are} back.",
    ],
    parts: [
        "typing in the statement",
        "typing in answer {letter}",
        "typing in explanation {letter}",
        "typing in the rule to remember",
        "typing in “where to revise”",
        "level chosen",
        "time typed",
        "typing in the code",
        "typing in the caption",
        "right answers ticked",
        "question id changed",
        "settings changed",
        "theme renamed",
    ],
    of_question: ", question {n}",
    question_restored: "Question {n} restored.",

    questions: "Questions",
    add_question: "Question",
    drag_question: "Drag onto another theme to move it there.",
    no_statement: "(no statement yet)",
    state_error: "error",
    state_warning: "to check",
    state_ok: "ready",
    list_legend: "State of the questions",
    rename_theme: "Rename",
    tip_rename_theme: "Rename this theme",
    new_theme_option: "+ New theme…",
    kind_label: "Question type",
    empty_paper: "No question yet: add one from the list.",

    question: "Question",
    id: "Question reference",
    id_empty: "A reference cannot be empty.",
    id_bad: "No space and no | in a reference.",
    id_taken: "Another question already has this reference.",
    theme: "Theme",
    level: "Level",
    level_short: "What the question asks: from 1 (remember a fact) to 5 (judge). Also used to estimate the time.",
    level_hint: "Bloom's levels: what the question asks of the student, from 1 (remember a fact) to 5 (evaluate, judge); it also sets the estimated time.",
    levels: [
        "Not set",
        "1 Remember",
        "2 Understand",
        "3 Apply",
        "4 Analyse",
        "5 Evaluate",
    ],
    seconds: "Time (s)",
    seconds_auto: "Empty: {s} s from the level.",
    private: "Private, never shown to students",
    kind_single: "One answer",
    kind_multiple: "Several answers",
    kind_true_false: "True or false",
    move_up: "Up",
    move_down: "Down",
    duplicate: "Duplicate",
    delete: "Delete",

    statement: "Statement",
    add_text: "Text",
    add_code: "Code",
    add_formula: "Formula",
    palette: [
        "Fraction",
        "Square root",
        "Power",
        "Index",
        "Times ×",
        "Divided by ÷",
        "At most ≤",
        "At least ≥",
        "Pi π",
    ],
    formula_line: "Formula on its own line",
    formula_hint: "Fraction: $\\frac{1}{2}$ · Root: $\\sqrt{2}$ · Power: $x^2$. Between $…$ inside a sentence, $$…$$ on its own line, \\$ for a dollar sign.",
    add_media: "Image or sound",
    record: "Record a sound",
    stop_recording: "Stop recording",
    statement_placeholder: "Your question. An image, a sound or a video can be dropped or pasted here.",
    text_block: "Text",
    code_block: "Code",
    language: "Language (optional, colours computer code)",
    highlighted_lines: "Lines to highlight (optional)",
    alt_text: "Text alternative",
    alt_hint: "What a student who cannot see or hear it should know.",
    block_up: "Move this block up",
    block_down: "Move this block down",
    block_remove: "Remove this block",

    answers: "Answers",
    answers_hint: "Tick the correct answers.",
    answers_hint_single: "Tick the correct answer.",
    answer_placeholder: "Answer",
    explanation: "Explanation",
    student_sees: "shown to the student in the correction",
    explanation_why: "Why is it right or wrong? (shown in the correction)",
    correct: "Correct answer",
    add_answer: "Answer",
    remove_answer: "Remove this answer",
    rule: "Rule to remember",
    rule_placeholder: "E.g. what is done to one side of an equation is done to the other",
    review: "Where to revise",
    review_placeholder: "E.g. textbook p. 84, chapter 4",

    validator: "Validator",
    class_results: "The class's results",
    class_summary: "Got right by {percent} % of {asked} copies · {blank} blank · {seconds} s on average · shares out of every copy",
    class_small: "Small class: a tendency to confirm.",
    class_answer: "{percent} % ({picked})",
    class_correct: "right answer",
    class_blank_row: "No answer",
    class_unmatched: "new answer, no figure",
    no_issue: "Nothing to fix.",
    severity_error: "Error",
    severity_warning: "Warning",
    severity_info: "Info",
    answer_count_link: "Open the “Tell how many answers to tick” setting",
    at_paper: "paper",
    at_line: "line",
    at_question: "question",
    at_theme: "theme",
    rules_guide: "Rules guide",

    preview: "Student preview",
    preview_computer: "Computer",
    preview_phone: "Phone",
    preview_dark: "Preview: dark",
    preview_light: "Preview: light",
    preview_tabs: "What the student sees",
    preview_question: "Question",
    preview_correction: "Correction",
    preview_question_hint: "Tick an answer here to see its correction in the Correction tab.",
    preview_correction_hint: "The correction as the student reads it, with the answers ticked in the Question tab (a wrong one until then).",

    settings_paper: "Paper",
    title: "Title of the paper",
    description: "Introduction shown to students",
    paper_lang: "Language of the paper",
    paper_languages: "Language of the player's buttons: the student can choose among",
    paper_languages_hint: "Your questions are not translated, only the buttons and messages of the player. None ticked: no choice, the player speaks the paper's language.",
    notes: "Author notes",
    settings_time: "Time",
    duration: "Duration in minutes (0: no limit)",
    estimated: "Estimated answering time: at least",
    estimated_hint: "From each question's level, plus a fifth for margin; the length of a statement, a calculation or code is not counted. A question that takes longer gets its own time, next to its level.",
    duration_soft: "The time never closes a copy: going over is only noted on it, the mark does not change.",
    lang_unset: "Not set",
    minutes: "min",
    settings_scoring: "Scoring",
    scoring_all_or_nothing: "All or nothing",
    scoring_partial: "Partial credit",
    penalty: "Penalty per wrong question, in question points (0.25 = a quarter of a question)",
    unanswered_penalty: "Penalty per blank question, in question points",
    scoring_students_read: "What the students read:",
    settings_exam: "Exam",
    shuffle_questions: "Shuffle the questions",
    shuffle_options: "Shuffle the answers",
    show_answer_count: "Tell how many answers to tick",
    allow_extra_time: "Let students declare extra time (+1/3, +50 %, double time, untimed); their copy shows it",
    more: "Rule to remember, where to revise, level, time",
    themes: "Themes",
    theme_title: "Name of the theme",
    course_ref: "Where to revise",
    add_theme: "Theme",
    new_theme: "New theme",
    remove_theme: "Delete this empty theme",
    paper_findings: "About the whole paper",

    publish_blocked: "Fix the errors shown in Write before publishing.",
    identity: "Your teacher key",
    load_identity: "Load my key (.mcqid)",
    key_have_one: "I already have a teacher key (.mcqid)",
    key_only_here: "Your students' copies are sealed: only this computer can open them. To open them elsewhere, or if this computer breaks down, save your key in a file.",
    key_saved: "Your key is saved. With its file and its passphrase, your copies open on any computer.",
    key_needed: "These files are sealed with a key this computer does not have.",
    key_save: "Save my key",
    key_save_why: "The passphrase protects the file if someone else finds it. This computer will not ask for it.",
    key_load_other: "Load another key (.mcqid)",
    key_confirm_forget: "Forget this key? Without its file and its passphrase, the copies sealed with it can never be opened again.",
    way_room: "In class, live",
    way_room_help: "Students scan a code with their phone or type an address. Their copies arrive here by themselves, even the unfinished ones.",
    way_room_elsewhere: "With the installed program: students scan a code, their copies arrive by themselves. A web page cannot do it.",
    way_file: "At a distance, by link or file",
    way_file_help: "You send the paper; each student sends you their copy back.",
    open_room: "Open the room",
    reopen_room: "Open its room again",
    reopen_room_help: "The copies already received are still there, and students can go on.",
    link_help: "The simplest: send this link. The whole paper is inside it, and it opens in any browser.",
    copy_link: "Copy the link",
    link_copied: "Copied.",
    room_title: "The room is open",
    room_qr: "Code to scan, for the address",
    room_scan: "Scan this code, or type:",
    room_same_wifi: "On the same network (Wi-Fi) as this computer.",
    room_full_screen: "Show it to the class",
    room_full_screen_tip: "The code alone on the whole screen, without the names (Escape to come back)",
    room_help: "Does it not open on the phones?",
    room_no_network: "This computer is on no network: connect it to the Wi-Fi the students use. The address appears by itself.",
    room_other_address: "This computer has several addresses. Try another one:",
    room_handed_in: "{n} {n:copy|copies} handed in",
    room_writing: "{n} still writing",
    room_collected: "{n} collected as they were",
    room_empty: "Nobody yet. Each student appears here from their first answer.",
    room_row_in: "handed in",
    room_row_silent: "no news, answers safe",
    room_end: "End and collect the copies",
    room_confirm_end: "End the exam? No answer can be changed after that.",
    room_confirm_end_writing: "{n} {n:student is|students are} still writing: their copies will be collected as they are. End the exam?",
    room_safe: "Every answer is saved here as it is given: a student who leaves, or a flat battery, loses nothing.",
    room_see_results: "See what the class understood",
    room_show_correction: "Show the correction to the students",
    room_correction_shown: "The correction is open on the students' pages.",
    room_close: "Close the room",
    room_confirm_close: "Students are still writing. Close the room anyway? You can open it again with their answers.",
    room_folder: "Copies kept in {folder}",
    room_not_here: "This version of the program cannot open a room. Use the link or the file.",
    room_no_port: "The room could not open: another program holds its door. Restart the computer, or use the link or the file.",
    room_no_folder: "The copies could not be written in your documents ({why}).",
    room_bad_package: "This paper was published with another key: publish it again.",
    room_help_lines: [
        "If Windows asks whether to let MCQ Advanced use the network, allow it, public networks included.",
        "The phones must be on the same Wi-Fi as this computer, not on mobile data.",
        "Some school networks keep devices apart. Then share this computer's connection (Windows settings, Mobile hotspot) and let the students join it, or go through the link or the file.",
    ],
    passphrase: "Passphrase",
    unlock: "Unlock",
    new_passphrase: "New passphrase (12 characters or more)",
    confirm_passphrase: "Same passphrase again",
    identity_kept: "Your key is kept here: type its passphrase to unlock it.",
    identity_forget: "Forget this key",
    identity_lock: "Lock",
    identity_lock_tip: "Lock my key: its passphrase will be asked again before publishing or correcting",
    identity_file: "teacher-key.mcqid",
    show_passphrase: "Show",
    hide_passphrase: "Hide",
    passphrase_count: "{n} / {min} characters",
    publish_needs_identity: "Unlock your teacher key below to publish.",
    publish_warnings: "The validator still has {n} {n:warning|warnings}: you can publish, but read them in Write first.",
    publish_advice: "{n} {n:question|questions} could get a fuller correction (explanations, rule to remember, where to revise): optional, it helps students learn from their mistakes.",
    severity_advice: "Advice",
    advice_summaries: [
        "{n} {n:question explains|questions explain} none of the answers.",
        "{n} {n:question has|questions have} answers without an explanation.",
        "{n} {n:question has|questions have} no rule to remember.",
        "{n} {n:question says|questions say} nowhere where to revise.",
    ],
    distribute_title: "How students take it",
    distribute_steps: [
        "Send {file} to your students (school platform, email, USB key) or put it online.",
        "They open it in the player, in any browser, nothing to install: https://mickaelmancini.com/mcq-advanced/player/",
        "When the exam starts, give the opening code: it is on the room sheet below.",
        "At the end, each student sends you their copy, as a file (.mcqres) or as text: drop them all in Correct, a zip works too.",
    ],
    wrong_passphrase: "Wrong passphrase, or not a key file.",
    passphrases_differ: "The two passphrases differ.",
    passphrase_too_short: "12 characters or more.",
    mode: "How students take it",
    mode_practice: "Practice: each student reads the correction as soon as they finish",
    with_opening_code: "Opening code",
    opening_code_help: "The paper stays unreadable until you give this code, on the board when the exam starts. Useful when the file reaches students beforehand, or when another class takes the same paper later.",
    with_end_code: "End code",
    end_code_help: "Once every copy is in, you reveal this code and each student reads their detailed correction. Without it, students only hand in and never see the correction.",
    publish: "Create the paper to send",
    working: "Encrypting...",
    published: "Package downloaded:",
    download_again: "Download the student package again",
    opening_code: "Opening code",
    end_code: "End code",
    end_code_hint: "Keep it secret until every copy is in. Note it or print the teacher sheet; Correct also shows it again with your key.",
    print_sheet: "Print the room sheet",
    sheet_questions: "Questions",
    sheet_duration: "Duration",
    no_limit: "no limit",
    sheet_steps: [
        "Open the paper in the player: https://mickaelmancini.com/mcq-advanced/player/",
        "Type your name, then the opening code.",
        "When done, hand in, save your copy and send the file to your teacher.",
    ],
    sheet_name_only: "Type your name.",
    sheet_correction_later: "The correction opens with a code given after the exam.",
    sheet_practice: "Practice paper: no code, the correction shows at the end.",
    sheet_title: "Room sheet: {title}",
    sheet_has_code: "Holds the opening code: show it when the exam starts, not before.",
    mode_exam_short: "EXAM",
    mode_practice_short: "PRACTICE",
    package_words: ["exam", "practice"],
    code_on_publish: "The code is created when you publish.",
    publish_findings: "{n} {n:warning|warnings} to read first (you can still publish):",
    go_to_question: "Go to question {n}",
    go_to_settings: "See in Settings",
    stale_choices: "These settings changed: publish again. What follows is the previous publication.",
    stale_paper: "The MCQ changed since this publication: publish again so students get the latest version.",
    print_teacher_sheet: "Print the teacher sheet",
    teacher_sheet_title: "Teacher sheet: {title}",
    teacher_sheet_keep: "Keep it to yourself: never hand it out or show it.",
    teacher_sheet_package: "Package",
    teacher_sheet_opening_when: "show it when the exam starts",
    teacher_sheet_end_when: "give it once every copy is in",
    teacher_sheet_none: "none",
    end_code_line: "End code to give once every copy is in:",
    end_code_needs_key: "unlock your key to see it.",
    earlier_title: "Last publication from this browser",
    earlier_hint: "Its opening code is on the room sheet you printed. Publishing again makes a new package with new codes: copies of the earlier one are still marked with it in Correct.",
    finding_end_code: "Finding the code...",
    end_code_unknown: "This package was published before version 0.5: its end code is only on your note or teacher sheet.",
    paper_title: "Paper to print",
    paper_help_shuffled: "A page to print or save as PDF, without the answers: formulas, code and images as on screen. Options are shuffled once and for all, and the answer key follows the same order.",
    paper_help_in_order: "A page to print or save as PDF, without the answers: formulas, code and images as on screen. Options keep the written order (shuffling is off in Settings).",
    show_paper: "Show the paper to print",
    hide_paper: "Hide the paper to print",
    print_paper: "Print the paper",
    print_paper_key: "Print the answer key",
    paper_name_line: "Name:",
    paper_key_title: "Answer key: {title}",
    paper_key_keep: "For the teacher: do not hand out before the end of the exam.",
    paper_key_answer: "Answer",
    space_correct: "Correct",
    correction: &CORRECT_EN,
    demo: &DEMO_EN,
    lang: Lang::En,
};

pub static FR: Texts = Texts {
    brand: "MCQ Advanced Studio",
    space_write: "Écrire",
    space_settings: "Réglages",
    space_publish: "Publier",
    new_paper: "Nouveau",
    new_paper_title: "Nouveau sujet",
    confirm_replace: "Remplacer le sujet en cours ? Exportez-le d'abord pour le garder.",
    import: "Importer",
    paste: "Coller un QCM",
    tip_paste: "Coller un QCM copié depuis la réponse d'une IA ou un éditeur de texte",
    paste_refused: "Le navigateur n'a pas donné accès au presse-papiers : cliquez sur une zone vide de la page et appuyez sur Ctrl+V.",
    paste_not_paper: "Le presse-papiers ne contient pas de QCM lisible. Collé en texte, le Studio lit : la réponse entière d'une IA à qui l'on a donné son prompt (menu Aide), un sujet .qcm.md, et les banques Moodle XML, GIFT, Aiken ou CSV (le CSV avec sa ligne d'en-tête). Pour un fichier, utilisez Importer.",
    paste_failed: "Le texte collé n'a pas pu être lu",
    pasted_title: "Questions importées",
    help: "Aide",
    tip_help: "Aide : prise en main, guide d'écriture, prompt pour l'IA",
    help_tutorial: "Prise en main (site)",
    help_guide: "Écrire un bon QCM (site)",
    help_shortcuts: "Raccourcis clavier",
    shortcuts: "Ctrl+Z\u{a0}: annuler le dernier geste, nommé dans cette barre (hors d'un champ de texte\u{a0}; dans un champ, il annule votre frappe). Ctrl+Y\u{a0}: le rétablir. Passer une question en Vrai ou faux met ses réponses de côté\u{a0}: rechoisissez son type précédent pour les retrouver.",
    help_scoring: "Comment la note est calculée",
    import_choice: "Votre sujet compte {mine} {mine:question|question|questions} ; le fichier en apporte {theirs}. Les ajouter après les vôtres, ou remplacer votre sujet ?",
    import_choice_pasted: "Votre sujet compte {mine} {mine:question|question|questions} ; le texte collé en apporte {theirs}. Les ajouter après les vôtres, ou remplacer votre sujet ?",
    import_add: "Ajouter à mon sujet",
    import_replace: "Remplacer mon sujet",
    cancel: "Annuler",
    imported_added: "{n} {n:question ajoutée|questions ajoutées} à la fin de votre sujet.",
    imported_themes: "{count:Thème|Thèmes} des questions importées : {themes}. Renommez dans Réglages si besoin.",
    why: "Pourquoi ?",
    welcome_title: "Écrire un QCM",
    welcome_text: "Quatre façons de commencer. Quel que soit votre choix, tout reste dans ce navigateur : ni compte, ni serveur.",
    welcome_write: "Écrire une question",
    welcome_write_hint: "Tapez-la ici : le validateur la commente au fil de l'écriture et l'aperçu candidat suit en dessous.",
    welcome_import_hint: "Un sujet (.qcmz, .qcm.md) ou une banque Moodle XML, GIFT, Aiken ou CSV.",
    copy_prompt: "Copier le prompt pour l'IA",
    welcome_ai_hint: "Collez-le dans votre IA avec votre cours à la fin, copiez toute sa réponse, puis appuyez sur Coller un QCM.",
    welcome_demo: "Voir une classe d'exemple",
    welcome_demo_hint: "Un sujet fictif et 32 copies déjà corrigées, avec une courte visite.",
    prompt_copied: "Prompt copié : collez-le dans votre IA, ajoutez votre cours à la fin, puis appuyez ici sur Coller un QCM avec sa réponse.",
    prompt_saved: "Le navigateur a gardé le presse-papiers pour lui : le prompt est enregistré dans un fichier texte à ouvrir et copier.",
    prompt_file: "mcq-advanced-prompt-ia.txt",
    untouched_hint: "Le validateur commente la question dès que vous l'écrivez.",
    export_qcmz: "Sauvegarder le QCM complet (.qcmz)",
    export_source: "Version texte modifiable (.qcm.md)",
    export_student: "Sujet papier à imprimer (sans réponses)",
    export_moodle: "Banque Moodle / Éléa (XML)",
    export_qcmz_help: "À rouvrir ici : questions, réglages et images.",
    export_source_help: "Le QCM en texte, à modifier dans un éditeur ou à donner à une IA.",
    export_student_help: "Une page à imprimer ou à enregistrer en PDF, avec son corrigé à part.",
    export_moodle_help: "À importer dans la banque de questions de Moodle ou d'Éléa.",
    export_has_answers: "Contient les réponses : ne pas donner aux candidats.",
    file_downloaded: if ON_DESKTOP {
        "Fichier proposé à l'enregistrement : {file}"
    } else {
        "Fichier téléchargé : {file}"
    },
    moodle_downloaded: if ON_DESKTOP {
        "Banque Moodle proposée à l'enregistrement : {file} ({n} {n:question|questions})."
    } else {
        "Banque Moodle téléchargée : {file} ({n} {n:question|questions})."
    },
    theme_light: "Clair",
    theme_dark: "Sombre",
    restored: if ON_DESKTOP {
        "Votre brouillon a été restauré depuis cet ordinateur."
    } else {
        "Votre brouillon a été restauré depuis ce navigateur."
    },
    imported: "Sujet importé.",
    link_failed: "Le sujet indiqué par le lien n'a pas pu être chargé.",
    not_a_paper: "Ce fichier n'est ni un sujet (.qcmz, .qcm.md) ni une banque (GIFT, Moodle XML, Aiken, CSV)",
    not_text: "ce n'est pas un fichier texte",
    unknown_format: "son format n'est aucun de ceux-là",
    opened_in_correct: "Ce fichier est un paquet candidat ou une copie : il s'ouvre dans Corriger, pas dans l'éditeur. Le voici.",
    file_is_key: "Ce fichier est votre clé de professeur : chargez-la dans Publier ou Corriger, pas dans l'éditeur.",
    not_a_media: "Seuls les images, sons et vidéos s'ajoutent à un énoncé.",
    no_question_for_media: "Choisissez une question avant d'ajouter un média.",
    mic_unavailable: "Le micro n'est pas disponible (refusé ou absent).",
    saved_locally: if ON_DESKTOP {
        "Enregistré sur cet ordinateur"
    } else {
        "Enregistré dans ce navigateur"
    },
    close: "Fermer",
    tip_new: "Commencer un nouveau QCM vide",
    tip_import: "Importer un QCM (.qcmz, .qcm.md, Moodle XML, GIFT, Aiken, CSV)",
    export: "Exporter",
    tip_export: "Exporter votre QCM dans un fichier",
    tip_theme_light: "Passer en thème clair",
    tip_theme_dark: "Passer en thème sombre",
    tip_space_write: "Écrire et modifier vos questions",
    tip_space_settings: "Réglages du QCM : titre, durée, barème, thèmes",
    tip_space_publish: "Publier votre QCM pour vos candidats",
    tip_space_correct: "Corriger les copies de vos candidats",
    tip_add_question: "Ajouter une question à ce thème",
    tip_add_answer: "Ajouter une réponse",
    tip_add_theme: "Ajouter un thème",
    tip_add_text: "Ajouter un paragraphe de texte",
    tip_add_code: "Ajouter un bloc de code",
    tip_add_formula: "Ajouter une formule",
    tip_add_media: "Image ou son : ajouter une image, un son ou une vidéo",
    tip_record: "Enregistrer un son au micro",
    tip_question_up: "Monter cette question",
    tip_question_down: "Descendre cette question",
    tip_duplicate: "Dupliquer cette question",
    tip_delete: "Supprimer cette question",
    tip_answer_up: "Monter cette réponse",
    tip_answer_down: "Descendre cette réponse",
    remove: "Retirer",
    stop: "Arrêter",
    tip_theme_up: "Monter ce thème",
    tip_theme_down: "Descendre ce thème",
    tip_preview_computer: "Aperçu sur ordinateur",
    tip_preview_phone: "Aperçu sur téléphone",
    tip_preview_light: "Aperçu : sombre. Afficher l'aperçu en thème clair",
    tip_preview_dark: "Aperçu : clair. Afficher l'aperçu en thème sombre",
    print: "Imprimer",
    download: "Télécharger",
    tip_download_again: "Télécharger à nouveau le paquet",
    undo: "Annuler",
    redo: "Rétablir",
    tip_undo: "Annuler ce geste (Ctrl+Z)",
    tip_redo: "Rétablir ce geste (Ctrl+Y)",
    undone: "Annulé :",
    gestures: [
        "Saisie.",
        "Question ajoutée.",
        "Question {n} supprimée.",
        "Question dupliquée.",
        "Question déplacée.",
        "Type de la question {n} changé.",
        "Réponse ajoutée.",
        "Réponse {letter} retirée.",
        "Réponse déplacée.",
        "Bloc ajouté.",
        "Bloc retiré.",
        "Bloc déplacé.",
        "Thème ajouté.",
        "Thème « {title} » supprimé.",
        "Thème déplacé.",
    ],
    kind_changes: [
        "Type de la question {n} changé.",
        "Question {n} passée en Vrai ou faux\u{a0}: {c:sa réponse rédigée est mise|ses {c} réponses rédigées sont mises} de côté. Rechoisissez son type précédent pour {c:la|les} retrouver.",
        "Question {n} passée à une seule réponse\u{a0}: les autres bonnes réponses ont été décochées.",
        "Question {n}\u{a0}: {c:sa réponse rédigée est revenue|ses {c} réponses rédigées sont revenues}.",
    ],
    parts: [
        "saisie de l'énoncé",
        "saisie de la réponse {letter}",
        "saisie de l'explication {letter}",
        "saisie de la règle à retenir",
        "saisie de « où réviser »",
        "choix du niveau",
        "saisie du temps",
        "saisie du code",
        "saisie de la légende",
        "choix des bonnes réponses",
        "changement d'identifiant",
        "modification des réglages",
        "changement de nom du thème",
    ],
    of_question: ", question {n}",
    question_restored: "Question {n} rétablie.",

    questions: "Questions",
    add_question: "Question",
    drag_question: "Glissez sur un autre thème pour l'y déplacer.",
    no_statement: "(pas encore d'énoncé)",
    state_error: "erreur",
    state_warning: "à vérifier",
    state_ok: "prête",
    list_legend: "État des questions",
    rename_theme: "Renommer",
    tip_rename_theme: "Renommer ce thème",
    new_theme_option: "+ Nouveau thème…",
    kind_label: "Type de question",
    empty_paper: "Aucune question : ajoutez-en une depuis la liste.",

    question: "Question",
    id: "Référence de la question",
    id_empty: "Une référence ne peut pas être vide.",
    id_bad: "Ni espace ni | dans une référence.",
    id_taken: "Une autre question porte déjà cette référence.",
    theme: "Thème",
    level: "Niveau",
    level_short: "Ce que la question demande : de 1 (se souvenir d'un fait) à 5 (juger). Sert aussi à estimer le temps.",
    level_hint: "Niveaux de Bloom : ce que la question demande au candidat, de 1 (se souvenir d'un fait) à 5 (évaluer, juger) ; ils fixent aussi le temps estimé.",
    levels: [
        "Non précisé",
        "1 Se souvenir",
        "2 Comprendre",
        "3 Appliquer",
        "4 Analyser",
        "5 Évaluer",
    ],
    seconds: "Temps (s)",
    seconds_auto: "Vide : {s} s d'après le niveau.",
    private: "Privé, jamais montré aux candidats",
    kind_single: "Une seule réponse",
    kind_multiple: "Plusieurs réponses",
    kind_true_false: "Vrai ou faux",
    move_up: "Monter",
    move_down: "Descendre",
    duplicate: "Dupliquer",
    delete: "Supprimer",

    statement: "Énoncé",
    add_text: "Texte",
    add_code: "Code",
    add_formula: "Formule",
    palette: [
        "Fraction",
        "Racine carrée",
        "Puissance",
        "Indice",
        "Multiplié ×",
        "Divisé ÷",
        "Inférieur ou égal ≤",
        "Supérieur ou égal ≥",
        "Pi π",
    ],
    formula_line: "Formule sur sa propre ligne",
    formula_hint: "Fraction : $\\frac{1}{2}$ · Racine : $\\sqrt{2}$ · Puissance : $x^2$. Entre $…$ dans une phrase, $$…$$ sur sa propre ligne, \\$ pour un signe dollar.",
    add_media: "Image ou son",
    record: "Enregistrer un son",
    stop_recording: "Arrêter l'enregistrement",
    statement_placeholder: "Votre question. Une image, un son ou une vidéo se glisse ou se colle ici.",
    text_block: "Texte",
    code_block: "Code",
    language: "Langage (facultatif, pour colorer du code informatique)",
    highlighted_lines: "Lignes à surligner (facultatif)",
    alt_text: "Texte alternatif",
    alt_hint: "Ce que doit savoir un candidat qui ne peut ni le voir ni l'entendre.",
    block_up: "Monter ce bloc",
    block_down: "Descendre ce bloc",
    block_remove: "Retirer ce bloc",

    answers: "Réponses",
    answers_hint: "Cochez les bonnes réponses.",
    answers_hint_single: "Cochez la bonne réponse.",
    answer_placeholder: "Réponse",
    explanation: "Explication",
    student_sees: "visible par le candidat à la correction",
    explanation_why: "Pourquoi est-ce juste ou faux ? (montré à la correction)",
    correct: "Bonne réponse",
    add_answer: "Réponse",
    remove_answer: "Retirer cette réponse",
    rule: "Règle à retenir",
    rule_placeholder: "Ex. : ce qu'on fait d'un côté d'une équation, on le fait de l'autre",
    review: "Où réviser",
    review_placeholder: "Ex. : manuel p. 84, chapitre 4",

    validator: "Validateur",
    class_results: "Résultats de la classe",
    class_summary: "Réussie par {percent} % de {asked} copies · {blank} sans réponse · {seconds} s en moyenne · parts calculées sur toutes les copies",
    class_small: "Petite classe : tendance à confirmer.",
    class_answer: "{percent} % ({picked})",
    class_correct: "bonne réponse",
    class_blank_row: "Sans réponse",
    class_unmatched: "réponse nouvelle, sans chiffre",
    no_issue: "Rien à corriger.",
    severity_error: "Erreur",
    severity_warning: "Avertissement",
    severity_info: "Info",
    answer_count_link: "Ouvrir le réglage « Annoncer le nombre de réponses »",
    at_paper: "sujet",
    at_line: "ligne",
    at_question: "question",
    at_theme: "thème",
    rules_guide: "Guide des règles",

    preview: "Aperçu candidat",
    preview_computer: "Ordinateur",
    preview_phone: "Téléphone",
    preview_dark: "Aperçu : sombre",
    preview_light: "Aperçu : clair",
    preview_tabs: "Ce que voit le candidat",
    preview_question: "Question",
    preview_correction: "Correction",
    preview_question_hint: "Cochez une réponse ici pour voir sa correction dans l'onglet Correction.",
    preview_correction_hint: "La correction telle que le candidat la lit, avec les réponses cochées dans l'onglet Question (une réponse fausse d'ici là).",

    settings_paper: "Sujet",
    title: "Titre du sujet",
    description: "Introduction montrée aux candidats",
    paper_lang: "Langue du sujet",
    paper_languages: "Langue des boutons du lecteur : le candidat peut choisir parmi",
    paper_languages_hint: "Vos questions ne sont pas traduites, seulement les boutons et messages du lecteur. Aucune cochée : pas de choix, le lecteur parle la langue du sujet.",
    notes: "Notes d'auteur",
    settings_time: "Temps",
    duration: "Durée en minutes (0 : sans limite)",
    estimated: "Temps de réponse estimé : au moins",
    estimated_hint: "D'après le niveau de chaque question, plus un cinquième de marge ; la longueur d'un énoncé, un calcul ou du code ne sont pas comptés. Une question plus longue reçoit son propre temps, à côté de son niveau.",
    duration_soft: "Le temps ne ferme jamais une copie : un dépassement est seulement noté dessus, la note ne change pas.",
    lang_unset: "Non précisée",
    minutes: "min",
    settings_scoring: "Barème",
    scoring_all_or_nothing: "Tout ou rien",
    scoring_partial: "Crédit partiel",
    penalty: "Pénalité par question fausse, en points de question (0,25 = un quart de question)",
    unanswered_penalty: "Pénalité par question sans réponse, en points de question",
    scoring_students_read: "Ce que lisent les candidats\u{a0}:",
    settings_exam: "Passation",
    shuffle_questions: "Mélanger les questions",
    shuffle_options: "Mélanger les réponses",
    show_answer_count: "Annoncer le nombre de réponses à cocher",
    allow_extra_time: "Laisser les candidats déclarer un temps majoré (+1/3 tiers-temps, +50 %, temps double, sans limite) ; leur copie l'indique",
    more: "Règle à retenir, où réviser, niveau, temps",
    themes: "Thèmes",
    theme_title: "Nom du thème",
    course_ref: "Où réviser",
    add_theme: "Thème",
    new_theme: "Nouveau thème",
    remove_theme: "Supprimer ce thème vide",
    paper_findings: "Sur l'ensemble du sujet",

    publish_blocked: "Corrigez les erreurs signalées dans Écrire avant de publier.",
    identity: "Votre clé de professeur",
    load_identity: "Charger ma clé (.mcqid)",
    key_have_one: "J'ai déjà une clé de professeur (.mcqid)",
    key_only_here: "Les copies de vos candidats sont scellées\u{a0}: seul cet ordinateur peut les ouvrir. Pour les ouvrir ailleurs, ou si cet ordinateur tombe en panne, sauvegardez votre clé dans un fichier.",
    key_saved: "Votre clé est sauvegardée. Avec son fichier et sa phrase de passe, vos copies s'ouvrent sur n'importe quel ordinateur.",
    key_needed: "Ces fichiers sont scellés avec une clé que cet ordinateur n'a pas.",
    key_save: "Sauvegarder ma clé",
    key_save_why: "La phrase de passe protège le fichier si quelqu'un d'autre le trouve. Cet ordinateur ne vous la demandera pas.",
    key_load_other: "Charger une autre clé (.mcqid)",
    key_confirm_forget: "Oublier cette clé\u{a0}? Sans son fichier et sa phrase de passe, les copies scellées avec elle ne s'ouvriront plus jamais.",
    way_room: "En classe, en direct",
    way_room_help: "Les candidats scannent un code avec leur téléphone ou tapent une adresse. Leurs copies arrivent ici toutes seules, même inachevées.",
    way_room_elsewhere: "Avec le logiciel installé\u{a0}: les candidats scannent un code, leurs copies arrivent toutes seules. Une page web ne peut pas le faire.",
    way_file: "À distance, par lien ou par fichier",
    way_file_help: "Vous envoyez le sujet\u{a0}; chaque candidat vous renvoie sa copie.",
    open_room: "Ouvrir la salle",
    reopen_room: "Rouvrir sa salle",
    reopen_room_help: "Les copies déjà reçues y sont toujours, et les candidats peuvent continuer.",
    link_help: "Le plus simple\u{a0}: envoyez ce lien. Le sujet entier est dedans, et il s'ouvre dans n'importe quel navigateur.",
    copy_link: "Copier le lien",
    link_copied: "Copié.",
    room_title: "La salle est ouverte",
    room_qr: "Code à scanner, pour l'adresse",
    room_scan: "Scannez ce code, ou tapez\u{a0}:",
    room_same_wifi: "Sur le même réseau (Wi-Fi) que cet ordinateur.",
    room_full_screen: "Montrer à la classe",
    room_full_screen_tip: "Le code seul en plein écran, sans les noms (Échap pour revenir)",
    room_help: "Ça ne s'ouvre pas sur les téléphones\u{a0}?",
    room_no_network: "Cet ordinateur n'est sur aucun réseau\u{a0}: connectez-le au Wi-Fi des candidats. L'adresse apparaîtra toute seule.",
    room_other_address: "Cet ordinateur a plusieurs adresses. Essayez-en une autre\u{a0}:",
    room_handed_in: "{n} {n:copie rendue|copies rendues}",
    room_writing: "{n} en train d'écrire",
    room_collected: "{n} {n:ramassée|ramassées} en l'état",
    room_empty: "Personne pour l'instant. Chaque candidat apparaît ici dès qu'il commence.",
    room_row_in: "rendue",
    room_row_silent: "plus de nouvelles, réponses gardées",
    room_end: "Terminer et ramasser les copies",
    room_confirm_end: "Terminer l'épreuve\u{a0}? Plus aucune réponse ne pourra changer.",
    room_confirm_end_writing: "{n} {n:candidat écrit|candidats écrivent} encore\u{a0}: leurs copies seront ramassées en l'état. Terminer l'épreuve\u{a0}?",
    room_safe: "Chaque réponse est gardée ici dès qu'elle est donnée\u{a0}: un candidat qui part ou une batterie vide ne fait rien perdre.",
    room_see_results: "Voir ce que la classe a compris",
    room_show_correction: "Montrer la correction aux candidats",
    room_correction_shown: "La correction est ouverte sur les pages des candidats.",
    room_close: "Fermer la salle",
    room_confirm_close: "Des candidats écrivent encore. Fermer quand même la salle\u{a0}? Vous pourrez la rouvrir avec leurs réponses.",
    room_folder: "Copies gardées dans {folder}",
    room_not_here: "Cette version du logiciel ne peut pas ouvrir de salle. Passez par le lien ou le fichier.",
    room_no_port: "La salle n'a pas pu s'ouvrir\u{a0}: un autre logiciel occupe sa porte. Redémarrez l'ordinateur, ou passez par le lien ou le fichier.",
    room_no_folder: "Les copies ne peuvent pas être écrites dans vos documents ({why}).",
    room_bad_package: "Ce sujet a été publié avec une autre clé\u{a0}: publiez-le à nouveau.",
    room_help_lines: [
        "Si Windows demande d'autoriser MCQ Advanced sur le réseau, acceptez, réseaux publics compris.",
        "Les téléphones doivent être sur le même Wi-Fi que cet ordinateur, pas en 4G.",
        "Certains réseaux d'établissement isolent les appareils. Partagez alors la connexion de cet ordinateur (paramètres Windows, Point d'accès sans fil mobile) et faites-y venir les candidats, ou passez par le lien ou le fichier.",
    ],
    passphrase: "Phrase de passe",
    unlock: "Déverrouiller",
    new_passphrase: "Nouvelle phrase de passe (12 caractères au moins)",
    confirm_passphrase: "La même phrase, encore",
    identity_kept: "Votre clé est gardée ici : tapez sa phrase de passe pour la déverrouiller.",
    identity_forget: "Oublier cette clé",
    identity_lock: "Verrouiller",
    identity_lock_tip: "Verrouiller ma clé : sa phrase de passe sera redemandée avant de publier ou de corriger",
    identity_file: "cle-professeur.mcqid",
    show_passphrase: "Afficher",
    hide_passphrase: "Masquer",
    passphrase_count: "{n} / {min} caractères",
    publish_needs_identity: "Déverrouillez votre clé de professeur ci-dessous pour publier.",
    publish_warnings: "Le validateur signale encore {n} {n:avertissement|avertissements} : vous pouvez publier, mais relisez-les d'abord dans Écrire.",
    publish_advice: "{n} {n:question gagnerait|questions gagneraient} à une correction plus complète (explications, règle à retenir, où réviser) : facultatif, cela aide les candidats à apprendre de leurs erreurs.",
    severity_advice: "Conseil",
    advice_summaries: [
        "{n} {n:question n'explique|questions n'expliquent} aucune réponse.",
        "{n} {n:question a|questions ont} des réponses sans explication.",
        "{n} {n:question n'a|questions n'ont} pas de règle à retenir.",
        "{n} {n:question n'indique|questions n'indiquent} pas où réviser.",
    ],
    distribute_title: "Comment les candidats le passent",
    distribute_steps: [
        "Envoyez {file} à vos candidats (ENT, messagerie, clé USB) ou mettez-le en ligne.",
        "Ils l'ouvrent dans le lecteur, dans n'importe quel navigateur, sans rien installer : https://mickaelmancini.com/mcq-advanced/player/",
        "Au début de l'épreuve, donnez le code d'ouverture : il est sur la fiche de salle ci-dessous.",
        "À la fin, chaque candidat vous envoie sa copie, en fichier (.mcqres) ou en texte : déposez-les toutes dans Corriger, un zip convient aussi.",
    ],
    wrong_passphrase: "Phrase de passe incorrecte, ou ce n'est pas un fichier de clé.",
    passphrases_differ: "Les deux phrases diffèrent.",
    passphrase_too_short: "12 caractères au moins.",
    mode: "Faire passer le QCM",
    mode_practice: "Entraînement\u{a0}: chaque candidat lit la correction dès qu'il a fini",
    with_opening_code: "Code d'ouverture",
    opening_code_help: "Le sujet reste illisible tant que vous n'avez pas donné ce code, au tableau au début de l'épreuve. Utile si le fichier arrive chez les candidats avant, ou si une autre classe passe le même sujet plus tard.",
    with_end_code: "Code de fin",
    end_code_help: "Quand toutes les copies sont rendues, vous révélez ce code et chaque candidat lit sa correction détaillée. Sans lui, les candidats rendent leur copie et ne voient jamais la correction.",
    publish: "Créer le sujet à envoyer",
    working: "Chiffrement en cours...",
    published: "Paquet téléchargé :",
    download_again: "Retélécharger le paquet candidat",
    opening_code: "Code d'ouverture",
    end_code: "Code de fin",
    end_code_hint: "Gardez-le secret jusqu'à la remise de toutes les copies. Notez-le ou imprimez la fiche enseignant ; Corriger le retrouve aussi avec votre clé.",
    print_sheet: "Imprimer la fiche de salle",
    sheet_questions: "Questions",
    sheet_duration: "Durée",
    no_limit: "sans limite",
    sheet_steps: [
        "Ouvrez le sujet dans le lecteur : https://mickaelmancini.com/mcq-advanced/player/",
        "Saisissez votre nom, puis le code d'ouverture.",
        "À la fin, rendez votre copie, enregistrez-la et envoyez le fichier à votre enseignant.",
    ],
    sheet_name_only: "Saisissez votre nom.",
    sheet_correction_later: "La correction s'ouvrira avec un code donné après l'épreuve.",
    sheet_practice: "Sujet d'entraînement : aucun code, la correction s'affiche à la fin.",
    sheet_title: "Fiche de salle : {title}",
    sheet_has_code: "Contient le code d'ouverture : à afficher au début de l'épreuve, pas avant.",
    mode_exam_short: "EXAMEN",
    mode_practice_short: "ENTRAÎNEMENT",
    package_words: ["examen", "entrainement"],
    code_on_publish: "Le code sera créé à la publication.",
    publish_findings: "{n} {n:avertissement|avertissements} à relire d'abord (la publication reste possible) :",
    go_to_question: "Aller à la question {n}",
    go_to_settings: "Voir dans Réglages",
    stale_choices: "Ces réglages ont changé : publiez à nouveau. Ce qui suit est la publication précédente.",
    stale_paper: "Le QCM a changé depuis cette publication : publiez à nouveau pour que les candidats aient la dernière version.",
    print_teacher_sheet: "Imprimer la fiche enseignant",
    teacher_sheet_title: "Fiche enseignant : {title}",
    teacher_sheet_keep: "À garder pour vous : ne pas distribuer ni afficher.",
    teacher_sheet_package: "Paquet",
    teacher_sheet_opening_when: "à afficher au début de l'épreuve",
    teacher_sheet_end_when: "à donner quand toutes les copies sont rendues",
    teacher_sheet_none: "aucun",
    end_code_line: "Code de fin à donner quand toutes les copies sont rendues :",
    end_code_needs_key: "déverrouillez votre clé pour le voir.",
    earlier_title: "Dernière publication depuis ce navigateur",
    earlier_hint: "Son code d'ouverture est sur la fiche de salle imprimée. Publier à nouveau crée un autre paquet avec d'autres codes : les copies du précédent restent notées avec lui dans Corriger.",
    finding_end_code: "Recherche du code...",
    end_code_unknown: "Ce paquet a été publié avant la version 0.5 : son code de fin n'est que sur votre note ou votre fiche enseignant.",
    paper_title: "Sujet papier",
    paper_help_shuffled: "Une page à imprimer ou à enregistrer en PDF, sans les réponses : formules, code et images comme à l'écran. Les réponses sont mélangées une fois pour toutes, et le corrigé suit le même ordre.",
    paper_help_in_order: "Une page à imprimer ou à enregistrer en PDF, sans les réponses : formules, code et images comme à l'écran. Les réponses gardent l'ordre de saisie (le mélange est désactivé dans Réglages).",
    show_paper: "Afficher le sujet papier",
    hide_paper: "Masquer le sujet papier",
    print_paper: "Imprimer le sujet",
    print_paper_key: "Imprimer le corrigé",
    paper_name_line: "Nom et prénom :",
    paper_key_title: "Corrigé : {title}",
    paper_key_keep: "Pour l'enseignant : ne pas distribuer avant la fin de l'épreuve.",
    paper_key_answer: "Réponse",
    space_correct: "Corriger",
    correction: &CORRECT_FR,
    demo: &DEMO_FR,
    lang: Lang::Fr,
};

/// Puts values in a template: `{name}` becomes the value given for `name`.
/// `{name:one|many}` becomes `one` when `name` is 1, `many` otherwise.
/// `{name:zero|one|many}` also names the form for 0, which French puts in the singular.
pub fn fill(template: &str, values: &[(&str, String)]) -> String {
    let mut out = template.to_string();
    for (name, value) in values {
        out = out.replace(&format!("{{{name}}}"), value);
        let open = format!("{{{name}:");
        while let Some(start) = out.find(&open) {
            let Some(len) = out[start..].find('}') else {
                break;
            };
            let forms = out[start + open.len()..start + len].to_string();
            let parts: Vec<&str> = forms.split('|').collect();
            let count = value.trim().parse::<u64>().ok();
            let chosen = match (parts.as_slice(), count) {
                ([zero, _, _], Some(0)) => zero,
                ([_, one, _] | [one, _], Some(1)) => one,
                ([.., many], _) => many,
                ([], _) => "",
            }
            .to_string();
            out.replace_range(start..=start + len, &chosen);
        }
    }
    out
}

/// The Correct space: sentences with `{placeholders}` filled by `fill`.
#[derive(PartialEq)]
pub struct CorrectTexts {
    pub intro: &'static str,
    pub load_package: &'static str,
    pub use_published: &'static str,
    pub add_copies: &'static str,
    pub drop_hint: &'static str,
    pub waiting: &'static str,
    /// Before the key is unlocked, in place of "0 copies opened": the correction kept here.
    pub locked_correction: &'static str,
    pub locked_correction_untitled: &'static str,
    /// The same with a paper and no copy yet.
    pub locked_paper: &'static str,
    /// Files of the session the key unlocked does not open: another teacher's, kept aside.
    pub foreign_files: &'static str,
    /// `{title}` and `{file}`: two publications of one paper share their title.
    pub package_ready: &'static str,
    pub copies_in: &'static str,
    /// `{n}` opened, `{kept}` marked, `{out}` left out.
    pub copies_split: &'static str,
    /// A package kept aside: `{file}` aside, `{used}` the one the copies answer.
    pub other_version: &'static str,
    pub other_version_rule: &'static str,
    /// Between two quoted answers: `”, “` in English, `», «` in French.
    pub quote_join: &'static str,
    pub drop_other: &'static str,
    /// Copies in, none of them for the package in use.
    pub no_match: &'static str,
    /// The session stays in the browser, sealed.
    pub kept_note: &'static str,
    pub refused: &'static str,
    pub refused_unknown: &'static str,
    pub refused_not_yours: &'static str,
    pub refused_already_in: &'static str,
    pub refused_damaged: &'static str,
    pub refused_no_copy: &'static str,
    /// Removes the copies, not the package.
    pub clear: &'static str,
    pub confirm_clear: &'static str,
    pub summary: &'static str,
    /// `{sd}`, `{min}`, `{max}`, `{minutes}`.
    pub spread: &'static str,
    /// A single copy: no spread.
    pub spread_single: &'static str,
    pub histogram_title: &'static str,
    /// One bar, `{from}`, `{to}`, `{n}`.
    pub histogram_bar: &'static str,
    pub reliability: &'static str,
    /// Very low, low, fair, good.
    pub reliability_levels: [&'static str; 4],
    /// What to do with the marks, for each level.
    pub reliability_advice: [&'static str; 4],
    pub reliability_tip: &'static str,
    /// Under the class figures: the words of the analysis, in plain language.
    pub glossary_title: &'static str,
    pub glossary: [&'static str; 3],
    pub small_cohort: &'static str,
    pub items_not_computed: &'static str,
    /// The class at a glance, once copies are in: the paper and its files fold away.
    pub files_title: &'static str,
    /// A key the best students contradict: check it before anything else.
    pub doubt_title: &'static str,
    /// `{rival}`: the answer they prefer, `{key}`: the key.
    pub doubt_line: &'static str,
    pub doubt_fix: &'static str,
    pub doubt_accept: &'static str,
    /// The key is right: then the class is wrong, `{n}` of them.
    pub doubt_else: &'static str,
    pub lesson_title: &'static str,
    pub lesson_none: &'static str,
    /// Over the points one by one, after their list.
    pub lesson_details: &'static str,
    /// `{n}` out of `{total}` missed it, however they did.
    pub lesson_missed: &'static str,
    /// `{n}` out of `{total}` made the same mistake.
    pub lesson_alike: &'static str,
    /// `{n}` out of `{total}` ticked `{option}`.
    pub lesson_believed: &'static str,
    pub lesson_forgot: &'static str,
    /// `{n}` out of `{total}` missed it, no common mistake.
    pub lesson_scattered: &'static str,
    /// After any of them: `{n}` left it blank.
    pub lesson_blank: &'static str,
    pub lesson_right: [&'static str; 2],
    pub lesson_say: &'static str,
    pub lesson_course: &'static str,
    /// `{n}` names folded.
    pub lesson_names: &'static str,
    pub lesson_more: &'static str,
    /// `{themes}` the class holds.
    pub lesson_acquired: &'static str,
    /// Under the title: how a question gets here, `{share}`.
    pub lesson_rule: &'static str,
    pub themes_title: &'static str,
    pub reteach: &'static str,
    pub reteach_doubtful: &'static str,
    pub themes_columns: [&'static str; 6],
    /// A theme with too few questions: its figures stay, marked as indicative.
    pub theme_indicative: &'static str,
    /// The thresholds of the code: `{acquired}`, `{fragile}`, `{below}`, `{rate}`, `{share}`,
    /// `{min}`.
    pub themes_legend: &'static str,
    pub trap: &'static str,
    /// After a confusion chance cannot rule out yet: `{n}` copies.
    pub trap_unconfirmed: &'static str,
    /// A right option many left unticked.
    pub forgotten: &'static str,
    pub review_title: &'static str,
    pub key_doubt_rival: &'static str,
    pub key_doubt: &'static str,
    /// Students ticked "this question seems unclear or wrong": `{names}`.
    pub reported: &'static str,
    pub too_hard: &'static str,
    /// Some answered and missed it, others left it empty.
    pub too_hard_blank: &'static str,
    /// Nobody who answered missed it: every miss is an empty answer.
    pub too_hard_all_blank: &'static str,
    pub dead: &'static str,
    pub too_easy: &'static str,
    pub weak: &'static str,
    pub questions_title: &'static str,
    pub questions_columns: [&'static str; 9],
    /// On a question the students reported as unclear (never a student's private flag).
    pub reported_pill: &'static str,
    /// On the row of a neutralized question.
    pub neutralized_pill: &'static str,
    /// D from below 0 to good, in words.
    pub d_words: [&'static str; 4],
    pub d_none: &'static str,
    pub d_legend: &'static str,
    /// `{column}`.
    pub sort_by: &'static str,
    pub open_question: &'static str,
    pub tip_open_question: &'static str,
    pub open_in_editor: &'static str,
    /// In place of "Open in the editor" when this browser's editor does not hold the paper.
    pub not_in_editor: &'static str,
    pub back: &'static str,
    pub tip_back: &'static str,
    pub question_title: &'static str,
    pub question_figures: &'static str,
    pub question_d: &'static str,
    pub question_reported: &'static str,
    pub distribution: &'static str,
    pub right_answer: &'static str,
    pub also_accepted: &'static str,
    pub blank_row: &'static str,
    pub decide_title: &'static str,
    pub neutralize: &'static str,
    pub accept_also: &'static str,
    pub replace_key: &'static str,
    pub decide_hint: &'static str,
    pub decisions_title: &'static str,
    pub decided_neutral: &'static str,
    pub decided_rekey: &'static str,
    pub decided_accept: &'static str,
    /// What the decision changed: `{before}`, `{after}`.
    pub effect: &'static str,
    /// The mean did not move: `{after}`.
    pub effect_same: &'static str,
    /// `{n}` marks changed, `{list}` the first of them.
    pub effect_marks: &'static str,
    pub effect_no_mark: &'static str,
    pub undo: &'static str,
    pub anomalies_title: &'static str,
    pub anomalies_hint: &'static str,
    pub other_paper: &'static str,
    pub same_name: &'static str,
    pub unknown_questions: &'static str,
    pub identical: &'static str,
    pub left_window: &'static str,
    pub overtime: &'static str,
    pub fast: &'static str,
    pub hurried: &'static str,
    pub extra_time: &'static str,
    pub untimed: &'static str,
    pub marks_title: &'static str,
    pub columns: [&'static str; 8],
    /// On a name listed among the copies to look at closely.
    pub flagged: &'static str,
    /// Why, in a few words, under the name: `{n}` copies under the same name.
    pub flag_same_name: &'static str,
    /// `{n}` answers to questions the key lacks.
    pub flag_unknown_questions: &'static str,
    /// `{name}`: the student with the same answers.
    pub flag_identical: &'static str,
    /// `{n}` times out of the exam window.
    pub flag_left_window: &'static str,
    /// `{minutes}` over the limit.
    pub flag_overtime: &'static str,
    /// A very good copy, handed in after `{minutes}`.
    pub flag_fast: &'static str,
    /// Handed in after `{minutes}`, far sooner than the paper takes.
    pub flag_hurried: &'static str,
    /// The extra time pill in the marks table.
    pub extra_time_pill: &'static str,
    /// Above the extra time declared, apart from the copies to look at.
    pub arrangements_title: &'static str,
    pub open_sheet: &'static str,
    pub open_timeline: &'static str,
    pub timeline_title: &'static str,
    pub timeline_hint: &'static str,
    /// `{name}`, `{duration}`.
    pub timeline_name: &'static str,
    pub timeline_summary: &'static str,
    pub timeline_legend: &'static str,
    pub timeline_empty: &'static str,
    pub tl_answer: &'static str,
    pub tl_right: &'static str,
    /// Some credit, not all, as the marks count it.
    pub tl_partly: &'static str,
    pub tl_wrong: &'static str,
    pub tl_changes: [&'static str; 3],
    /// A box added to an answer with several, and one taken back.
    pub tl_added: &'static str,
    pub tl_removed: &'static str,
    pub tl_cleared: &'static str,
    pub tl_away: &'static str,
    pub tl_away_open: &'static str,
    pub tl_submitted: &'static str,
    pub export_notes: &'static str,
    pub export_themes: &'static str,
    pub export_questions: &'static str,
    /// `{name}`.
    pub downloaded: &'static str,
    pub print_all: &'static str,
    pub sheet_title: &'static str,
    pub sheet_where: &'static str,
    pub sheet_mistakes: &'static str,
    pub sheet_none: &'static str,
    pub sheet_yours: &'static str,
    pub sheet_blank: &'static str,
    /// After a ticked option that is wrong.
    pub sheet_extra: &'static str,
    /// After a right option left unticked.
    pub sheet_missing: &'static str,
    pub sheet_right: &'static str,
    pub sheet_also: &'static str,
    pub sheet_key_in_doubt: &'static str,
    pub sheet_remember: &'static str,
    pub sheet_revise: &'static str,
    pub sheet_start: &'static str,
    pub sheet_too_few: &'static str,
    pub mastery: [&'static str; 3],
    pub print_student_sheet: &'static str,
    pub export: &'static str,
    pub tip_export: &'static str,
    pub tip_open_sheet: &'static str,
    pub tip_open_timeline: &'static str,
    pub tip_undo: &'static str,
    pub print: &'static str,
}

pub static CORRECT_EN: CorrectTexts = CorrectTexts {
    intro: "The paper is the last one you published from this browser, or the package you load. Then add the students' copies: they open with your key only. Everything stays on this device.",
    load_package: "Load a package (.mcqpack)",
    use_published: "Use the last paper published",
    add_copies: "Add copies (.mcqres)",
    drop_hint: "All the copies at once: select them together in their folder (Ctrl+A), or drop the whole lot anywhere on the page, the package with them.",
    waiting: "{n} {n:file|files} waiting for your key.",
    locked_correction: "Your correction in progress ({title}, {n} {n:copy|copies}) is kept here: unlock your key above to reopen it.",
    locked_correction_untitled: "Your correction in progress ({n} {n:copy|copies}) is kept here: unlock your key above to reopen it.",
    locked_paper: "The paper “{title}” is kept here: unlock your key above to correct it.",
    foreign_files: "{n} {n:file|files} kept for another teacher's key: they open when that key is unlocked here.",
    package_ready: "Paper: {title} (file {file})",
    copies_in: "{n} {n:copy|copies} opened.",
    copies_split: "{n} {n:copy|copies} opened, {kept} marked ({out} left out: see “Copies to look at closely”).",
    other_version: "“{file}” is another publication: none of the copies answers it, so it is kept aside. The copies are marked with “{used}”, the package they sat.",
    quote_join: "”, “",
    other_version_rule: "Each publication has its own identifier: a copy is marked only with the package it sat. To correct a key, open the question's page below and choose Neutralize or Accept as well.",
    drop_other: "Remove this package",
    no_match: "None of the {n} {n:copy|copies} answers this paper: they were sat on another package. Load the package you gave the students.",
    kept_note: "Copies and decisions are kept in this browser, to carry on later. They stay sealed: only your key opens them.",
    refused: "Not taken",
    refused_unknown: "not a package or a copy",
    refused_not_yours: "made for another teacher's key",
    refused_already_in: "this copy is already in",
    refused_damaged: "damaged or altered file",
    refused_no_copy: "no copy inside",
    clear: "Empty the copies",
    confirm_clear: "Remove the {n} {n:copy|copies} opened and your decisions? Your files are not touched, and the paper stays.",
    summary: "{n} {n:copy|copies} · mean {mean}/20 · median {median}/20",
    spread: "Standard deviation {sd} · lowest {min} · highest {max} · mean time {minutes}",
    spread_single: "Time {minutes}",
    histogram_title: "Marks by band of 2 points",
    histogram_bar: "{from} to {to}: {n} {n:copy|copies}",
    reliability: "Reliability of the marks: {level} ({value}). {advice}",
    reliability_levels: ["low", "fragile", "fair", "good"],
    reliability_advice: [
        "The questions do not pull together: count this mark with a small weight.",
        "Count this mark with a reduced weight, or add another assessment.",
        "The questions pull together: these marks are reliable enough to count towards a report.",
        "These marks are reliable enough to count towards a report.",
    ],
    reliability_tip: "KR-20 index (coefficient alpha), from 0 to 1: do the questions measure the same thing together? From 0.7, the marks can support a decision.",
    glossary_title: "What do these figures mean?",
    glossary: [
        "D, from -1 to 1: how much better the quarter of the class that did best succeeds on a question than the quarter that did worst. From 0.3 it separates them well; under 0.1 it hardly does; below 0, the weaker students succeed more, often the sign of a doubtful key.",
        "Reliability (KR-20 index), from 0 to 1: whether the questions measure the same thing together. From 0.7, the marks can support a decision.",
        "A wrong option is one of the answers offered that are not right (also called a distractor).",
    ],
    small_cohort: "Small class ({n} {n:copy|copies}): the figures are indications.",
    items_not_computed: "Fewer than 8 copies: how well each question separates stronger from weaker students (D) and the reliability of the marks are not computed.",
    files_title: "Paper and copies",
    doubt_title: "Check your key",
    doubt_line: "Your key says “{key}”, but the students who did best chose “{rival}”.",
    doubt_fix: "“{rival}” is the right answer",
    doubt_accept: "Accept both",
    doubt_else: "If your key is right, explain this question again: {n} {n:student|students} missed it.",
    lesson_title: "To explain again",
    lesson_details: "What to say in class",
    lesson_alike: "same mistake for {n} out of {total}",
    lesson_missed: "missed by {n} out of {total}",
    lesson_none: "Nothing to explain again to the whole class: at least two thirds of it got every question.",
    lesson_believed: "{n} students out of {total} answered “{option}”",
    lesson_forgot: "{n} students out of {total} forgot “{option}”",
    lesson_scattered: "{n} students out of {total} missed it, each in their own way",
    lesson_blank: "{n} left it blank",
    lesson_right: [
        "The right answer: “{options}”",
        "The right answers: “{options}”",
    ],
    lesson_say: "To say:",
    lesson_course: "To reread:",
    lesson_names: "Who? {n} {n:student|students}",
    lesson_more: "{n} more {n:question|questions} missed by a third of the class or more",
    lesson_acquired: "Acquired: {themes}",
    lesson_rule: "The questions missed by a third of the class or more, the most common mistake first.",
    themes_title: "By theme",
    reteach: "{theme}: {rate} % success on average; {relearn} {relearn:student|students} out of {total} to relearn",
    reteach_doubtful: "Check first: {n} {n:question of this theme has|questions of this theme have} a doubtful key or were reported by students ({ids}); the notion may be fine.",
    themes_columns: [
        "Theme",
        "Questions",
        "Mean success",
        "Students: acquired",
        "Fragile",
        "To relearn",
    ],
    theme_indicative: "{n} {n:question|questions}: indicative",
    themes_legend: "Acquired: {acquired} % and more · Fragile: {fragile} to {below} % · To relearn: under {fragile} %. A theme is to teach again when the class succeeds under {rate} % on average, or when at least {share} % of the students have to relearn it; it takes at least {min} questions to conclude.",
    trap: "{rate} % of the class chose “{option}” ({question})",
    trap_unconfirmed: "to confirm: {n} {n:copy is|copies are} not enough to rule out chance",
    forgotten: "{rate} % of the class did not tick “{option}”, a right answer ({question})",
    review_title: "Questions to review",
    key_doubt_rival: "{question} · key or wording to check: the quarter of the class that did best prefers “{rival}”",
    key_doubt: "{question} · the quarter of the class that did best misses it more than the others (D = {d}): probably ambiguous",
    reported: "{question} · reported as unclear or wrong by {n} {n:student|students} ({names}): reread the statement and the key",
    too_hard: "{question} · missed by {pct} % of the class",
    too_hard_blank: "{question} · missed by {pct} %, left blank by {blank} % of the class",
    too_hard_all_blank: "{question} · left blank by {blank} % of the class",
    dead: "{question} · {n} {n:wrong option|wrong options} never chosen",
    too_easy: "{question} · succeeded by everyone",
    weak: "{question} · separates strong and weak students poorly (D = {d})",
    questions_title: "All the questions",
    questions_columns: [
        "No.",
        "Question",
        "Right",
        "Partly right",
        "Wrong",
        "Blank",
        "Wrong answer chosen most",
        "D",
        "Unclear",
    ],
    d_words: [
        "reversed: key to check",
        "separates poorly",
        "separates a little",
        "separates well",
    ],
    d_none: "not computed",
    d_legend: "Shares out of every copy. D: success of the quarter of the class that did best minus that of the quarter that did worst, from -1 to 1. It separates well from 0.3, poorly under 0.1; below 0, the key is to check.",
    sort_by: "Sort by {column}",
    open_question: "Details",
    tip_open_question: "Details of this question: answers, decision on the key",
    open_in_editor: "Open in the editor",
    not_in_editor: "This paper is not in this browser's editor: to change the question, import its .qcmz in Write first.",
    back: "Back to the results",
    tip_back: "Back to the results of the class",
    question_title: "Question {n}",
    question_figures: "Right {right} % · partly right {partial} % · wrong {wrong} % · blank {blank} % · out of {n} {n:copy|copies}",
    question_d: "D = {d}: {words}",
    question_reported: "Reported as unclear or wrong by {n} {n:student|students}: {names}.",
    distribution: "Answers of the class, out of {n} {n:copy|copies}",
    right_answer: "right answer",
    also_accepted: "accepted as well",
    blank_row: "No answer",
    decide_title: "Your decision",
    neutralize: "Neutralize",
    reported_pill: "Students who reported this question as unclear",
    neutralized_pill: "neutralized",
    accept_also: "Accept “{option}” as well",
    replace_key: "Make “{option}” the key",
    decide_hint: "Neutralize takes the question out of the marks; Accept as well counts that answer as right without penalizing the key; Make it the key keeps that answer alone. Every copy is marked again at once, and you can undo.",
    decisions_title: "Your decisions on the key",
    decided_neutral: "{question} neutralized: out of the marks, every copy is marked on {n} questions",
    decided_rekey: "{question}: key corrected, right answer “{options}”",
    decided_accept: "{question}: “{options}” accepted as well as the key",
    effect: "mean {before} → {after}/20",
    effect_same: "mean unchanged ({after}/20)",
    effect_marks: "{n} {n:mark changes|marks change}: {list}",
    effect_no_mark: "no mark changes",
    undo: "Undo",
    anomalies_title: "Copies to look at closely",
    anomalies_hint: "An anomaly is a reason to ask a question, never a verdict.",
    other_paper: "{name}: a copy of another package (practice version, another publication or another paper), not counted in the marks",
    same_name: "{name}: {n} copies under this name",
    unknown_questions: "{name}: {n} {n:answer|answers} to questions missing from the key",
    identical: "{first} and {second}: the same answers, {n} identical mistakes among them",
    left_window: "{name}: left the exam window {n} {n:time|times} ({minutes} away)",
    overtime: "{name}: {minutes} over the time limit, extra time included (the mark ignores it)",
    fast: "{name}: a very good copy handed in after {minutes}",
    hurried: "{name}: copy handed in after {minutes} (estimated reading time of the paper: {planned})",
    extra_time: "{name}: {extension}, to check against your list of arrangements",
    untimed: "{name}: no time limit, to check against your list of arrangements",
    marks_title: "Marks",
    columns: [
        "Name",
        "Mark /20",
        "Correct",
        "Partly correct",
        "Wrong",
        "Blank",
        "Time",
        "Details",
    ],
    flagged: "To look at closely",
    flag_same_name: "{n} copies under this name",
    flag_unknown_questions: "{n} {n:answer|answers} outside the key",
    flag_identical: "same answers as {name}",
    flag_left_window: "left the window {n} {n:time|times}",
    flag_overtime: "{minutes} over time",
    flag_fast: "very good in {minutes}",
    flag_hurried: "handed in after {minutes}",
    extra_time_pill: "Extra time declared: the time is set against the student's own limit",
    arrangements_title: "Extra time declared (an arrangement, not an anomaly):",
    open_sheet: "Sheet",
    open_timeline: "Timeline",
    timeline_title: "Timeline of the copy",
    timeline_hint: "Facts to talk about with the student, never a verdict.",
    timeline_name: "{name} · handed in after {duration}",
    timeline_summary: "{changes} answer {changes:change|changes}: {rw} from right to wrong, {wr} from wrong to right, {ww} from wrong to wrong. {away} {away:exit|exits} from the exam window, {minutes} away.",
    timeline_legend: "Green: right answer · Amber: partly right · Red: wrong answer · Grey: out of the exam window",
    timeline_empty: "Nothing was recorded for this copy.",
    tl_answer: "{question}: “{options}”",
    tl_right: "right",
    tl_partly: "partly right",
    tl_wrong: "wrong",
    tl_changes: [
        "replaces a right answer",
        "corrects a wrong answer",
        "changes a wrong answer",
    ],
    tl_added: "adds a box to the answer",
    tl_removed: "takes a box back",
    tl_cleared: "{question}: answer cleared",
    tl_away: "leaves the exam window ({duration})",
    tl_away_open: "leaves the exam window (not back before hand-in)",
    tl_submitted: "hands in the copy",
    export_notes: "Students' marks (marks.csv): for the report card, one row per copy",
    export_themes: "Results by theme (themes.csv): what the class has acquired",
    export_questions: "Results by question (questions.csv): each question and each answer",
    downloaded: "File downloaded: {name}",
    print_all: "Print the revision sheets (copies with something to review)",
    sheet_title: "What to review",
    sheet_where: "Where I stand",
    sheet_mistakes: "My mistakes ({n})",
    sheet_none: "None. Nothing to review on this paper.",
    sheet_yours: "I ticked:",
    sheet_blank: "I did not answer.",
    sheet_extra: "wrong",
    sheet_missing: "I missed:",
    sheet_right: "The right answer:",
    sheet_also: "Also accepted:",
    sheet_key_in_doubt: "Your teacher is checking the key of this question: ask in class.",
    sheet_remember: "To remember:",
    sheet_revise: "Revise:",
    sheet_start: "Where to start",
    sheet_too_few: "(too few questions to conclude)",
    mastery: ["acquired", "fragile", "to relearn"],
    print_student_sheet: "Print this sheet",
    export: "Export the results (CSV)",
    tip_export: "Export the results (CSV) of the class",
    tip_open_sheet: "Revision sheet of this student",
    tip_open_timeline: "Timeline of this copy",
    tip_undo: "Undo this decision",
    print: "Print",
};

pub static CORRECT_FR: CorrectTexts = CorrectTexts {
    intro: "Le QCM est le dernier que vous avez publié depuis ce navigateur, ou le paquet que vous chargez. Ajoutez ensuite les copies des candidats : elles ne s'ouvrent qu'avec votre clé. Tout reste sur cet appareil.",
    load_package: "Charger un paquet (.mcqpack)",
    use_published: "Reprendre le dernier QCM publié",
    add_copies: "Ajouter des copies (.mcqres)",
    drop_hint: "Toutes les copies d'un coup : sélectionnez-les ensemble dans leur dossier (Ctrl+A), ou glissez le lot entier n'importe où sur la page, le paquet avec.",
    waiting: "{n} {n:fichier|fichiers} en attente de votre clé.",
    locked_correction: "Votre correction en cours ({title}, {n} {n:copie|copie|copies}) est gardée ici : déverrouillez votre clé ci-dessus pour la rouvrir.",
    locked_correction_untitled: "Votre correction en cours ({n} {n:copie|copie|copies}) est gardée ici : déverrouillez votre clé ci-dessus pour la rouvrir.",
    locked_paper: "Le QCM « {title} » est gardé ici : déverrouillez votre clé ci-dessus pour le corriger.",
    foreign_files: "{n} {n:fichier gardé|fichier gardé|fichiers gardés} pour la clé d'un autre professeur : {n:il s'ouvrira|il s'ouvrira|ils s'ouvriront} quand cette clé sera déverrouillée ici.",
    package_ready: "QCM : {title} (fichier {file})",
    copies_in: "{n} {n:copie ouverte|copie ouverte|copies ouvertes}.",
    copies_split: "{n} {n:copie ouverte|copie ouverte|copies ouvertes}, {kept} {kept:notée|notée|notées} ({out} {out:écartée|écartée|écartées} : voir « Copies à regarder de près »).",
    other_version: "« {file} » est une autre publication : aucune copie n'y répond, il est mis de côté. Les copies sont notées avec « {used} », le paquet qu'elles ont passé.",
    quote_join: "», «",
    other_version_rule: "Chaque publication a son propre identifiant : une copie ne se corrige qu'avec le paquet qu'elle a passé. Pour corriger une clé, ouvrez la fiche de la question ci-dessous et choisissez Neutraliser ou Accepter aussi.",
    drop_other: "Retirer ce paquet",
    no_match: "Aucune des {n} {n:copie|copie|copies} ne répond à ce QCM : elles ont été passées sur un autre paquet. Chargez le paquet que vous avez donné aux candidats.",
    kept_note: "Copies et décisions gardées dans ce navigateur, pour reprendre plus tard. Elles restent scellées : seule votre clé les ouvre.",
    refused: "Non pris",
    refused_unknown: "ni un paquet ni une copie",
    refused_not_yours: "fait pour la clé d'un autre professeur",
    refused_already_in: "cette copie est déjà là",
    refused_damaged: "fichier abîmé ou modifié",
    refused_no_copy: "aucune copie dedans",
    clear: "Vider les copies",
    confirm_clear: "Retirer les {n} {n:copie ouverte|copie ouverte|copies ouvertes} et vos décisions ? Vos fichiers ne sont pas touchés, et le QCM reste chargé.",
    summary: "{n} {n:copie|copie|copies} · moyenne {mean}/20 · médiane {median}/20",
    spread: "Écart-type {sd} · note la plus basse {min} · la plus haute {max} · durée moyenne {minutes}",
    spread_single: "Durée {minutes}",
    histogram_title: "Répartition des notes par tranche de 2 points",
    histogram_bar: "{from} à {to} : {n} {n:copie|copie|copies}",
    reliability: "Fiabilité des notes : {level} ({value}). {advice}",
    reliability_levels: ["faible", "fragile", "correcte", "bonne"],
    reliability_advice: [
        "Les questions ne vont pas dans le même sens : comptez cette note avec un petit coefficient.",
        "Comptez cette note avec un coefficient réduit, ou complétez-la par une autre évaluation.",
        "Les questions vont dans le même sens : la note peut compter dans la moyenne.",
        "La note peut compter dans la moyenne.",
    ],
    reliability_tip: "Indice KR-20 (alpha de Cronbach), de 0 à 1 : les questions mesurent-elles ensemble la même chose ? À partir de 0,7, les notes peuvent appuyer une décision.",
    glossary_title: "Que veulent dire ces chiffres ?",
    glossary: [
        "D, de -1 à 1 : à quel point le quart de la classe qui a le mieux réussi réussit la question mieux que le quart qui a le moins réussi. À partir de 0,3 elle les sépare bien ; sous 0,1 elle les sépare mal ; sous 0, les plus faibles la réussissent davantage, souvent le signe d'un corrigé douteux.",
        "Fiabilité (indice KR-20), de 0 à 1 : les questions mesurent-elles ensemble la même chose ? À partir de 0,7, les notes peuvent appuyer une décision.",
        "Une mauvaise réponse est une des options proposées qui ne sont pas justes (on dit aussi « distracteur »).",
    ],
    small_cohort: "Petite classe ({n} {n:copie|copie|copies}) : chiffres indicatifs.",
    items_not_computed: "Moins de 8 copies : la capacité de chaque question à distinguer les candidats forts des plus faibles (D) et la fiabilité des notes ne sont pas calculées.",
    files_title: "Sujet et copies",
    doubt_title: "Vérifiez votre corrigé",
    doubt_line: "Votre corrigé dit «{key}», mais les candidats qui ont le mieux réussi ont choisi «{rival}».",
    doubt_fix: "La bonne réponse est «{rival}»",
    doubt_accept: "Accepter les deux",
    doubt_else: "Si votre corrigé est juste, cette question est à réexpliquer : {n} {n:candidat l'a manquée|candidat l'a manquée|candidats l'ont manquée}.",
    lesson_title: "À réexpliquer",
    lesson_details: "Quoi dire en classe",
    lesson_alike: "même erreur chez {n} sur {total}",
    lesson_missed: "manquée par {n} sur {total}",
    lesson_none: "Rien à réexpliquer à toute la classe : chaque question est réussie par au moins deux tiers des candidats.",
    lesson_believed: "{n} candidats sur {total} ont répondu «{option}»",
    lesson_forgot: "{n} candidats sur {total} ont oublié «{option}»",
    lesson_scattered: "{n} candidats sur {total} l'ont manquée, chacun à sa façon",
    lesson_blank: "{n} sans réponse",
    lesson_right: [
        "La bonne réponse : «{options}»",
        "Les bonnes réponses : «{options}»",
    ],
    lesson_say: "À dire :",
    lesson_course: "À relire :",
    lesson_names: "Qui ? {n} {n:candidat|candidat|candidats}",
    lesson_more: "{n} {n:autre question manquée|autre question manquée|autres questions manquées} par un tiers de la classe ou plus",
    lesson_acquired: "Acquis : {themes}",
    lesson_rule: "Les questions manquées par un tiers de la classe ou plus, l'erreur la plus répandue en premier.",
    themes_title: "Par thème",
    reteach: "{theme} : {rate} % de réussite en moyenne ; {relearn} {relearn:candidat|candidat|candidats} sur {total} à reprendre",
    reteach_doubtful: "À vérifier d'abord : {n} {n:question de ce thème a un corrigé douteux ou a été signalée|questions de ce thème ont un corrigé douteux ou ont été signalées} par des candidats ({ids}) ; la notion est peut-être acquise.",
    themes_columns: [
        "Thème",
        "Questions",
        "Réussite moyenne",
        "Candidats : acquis",
        "Fragile",
        "À reprendre",
    ],
    theme_indicative: "{n} {n:question|question|questions} : indicatif",
    themes_legend: "Acquis : {acquired} % et plus · Fragile : de {fragile} à {below} % · À reprendre : moins de {fragile} %. Un thème est à réenseigner quand la classe le réussit à moins de {rate} % en moyenne, ou quand au moins {share} % des candidats sont à reprendre ; il faut au moins {min} questions pour conclure.",
    trap: "{rate} % de la classe ont choisi «{option}» ({question})",
    trap_unconfirmed: "à confirmer : {n} {n:copie ne suffit|copie ne suffit|copies ne suffisent} pas à écarter le hasard",
    forgotten: "{rate} % de la classe n'ont pas coché «{option}», une bonne réponse ({question})",
    review_title: "Questions à revoir",
    key_doubt_rival: "{question} · corrigé ou énoncé à vérifier : le quart de la classe qui a le mieux réussi préfère «{rival}»",
    key_doubt: "{question} · le quart de la classe qui a le mieux réussi la rate plus que les autres (D = {d}) : probablement ambiguë",
    reported: "{question} · signalée floue ou erronée par {n} {n:candidat|candidat|candidats} ({names}) : relire l'énoncé et le corrigé",
    too_hard: "{question} · ratée par {pct} % de la classe",
    too_hard_blank: "{question} · ratée par {pct} %, laissée vide par {blank} % de la classe",
    too_hard_all_blank: "{question} · laissée vide par {blank} % de la classe",
    dead: "{question} · {n} {n:mauvaise réponse jamais choisie|mauvaise réponse jamais choisie|mauvaises réponses jamais choisies}",
    too_easy: "{question} · réussie par tout le monde",
    weak: "{question} · sépare mal les candidats forts et faibles (D = {d})",
    questions_title: "Toutes les questions",
    questions_columns: [
        "N°",
        "Question",
        "Juste",
        "En partie juste",
        "Faux",
        "Sans réponse",
        "Réponse fausse la plus choisie",
        "D",
        "Pas claire",
    ],
    d_words: [
        "à l'envers : corrigé à vérifier",
        "sépare mal",
        "sépare un peu",
        "sépare bien",
    ],
    d_none: "non calculé",
    d_legend: "Parts calculées sur toutes les copies. D : réussite du quart de la classe qui a le mieux réussi moins celle du quart qui a le moins réussi, de -1 à 1. Elle sépare bien à partir de 0,3, mal sous 0,1 ; sous 0, le corrigé est à vérifier.",
    sort_by: "Trier par {column}",
    open_question: "Fiche",
    tip_open_question: "Fiche de la question : réponses, décision sur le corrigé",
    open_in_editor: "Ouvrir dans l'éditeur",
    not_in_editor: "Ce sujet n'est pas dans l'éditeur de ce navigateur : pour modifier la question, importez d'abord son .qcmz dans Écrire.",
    back: "Retour aux résultats",
    tip_back: "Retour aux résultats de la classe",
    question_title: "Question {n}",
    question_figures: "Juste {right} % · en partie juste {partial} % · faux {wrong} % · sans réponse {blank} % · sur {n} {n:copie|copie|copies}",
    question_d: "D = {d} : {words}",
    question_reported: "Signalée floue ou erronée par {n} {n:candidat|candidat|candidats} : {names}.",
    distribution: "Réponses de la classe, sur {n} {n:copie|copie|copies}",
    right_answer: "bonne réponse",
    also_accepted: "acceptée aussi",
    blank_row: "Sans réponse",
    decide_title: "Votre décision",
    neutralize: "Neutraliser",
    reported_pill: "Candidats qui ont signalé cette question comme pas claire",
    neutralized_pill: "neutralisée",
    accept_also: "Accepter aussi «{option}»",
    replace_key: "Remplacer la clé par «{option}»",
    decide_hint: "Neutraliser retire la question du barème ; Accepter aussi compte cette réponse comme juste sans pénaliser la bonne ; Remplacer la clé n'accepte plus que cette réponse. Toutes les copies sont re-notées aussitôt, et c'est annulable.",
    decisions_title: "Vos décisions sur le corrigé",
    decided_neutral: "{question} neutralisée : hors barème, chaque copie est notée sur {n} questions",
    decided_rekey: "{question} : corrigé rectifié, bonne réponse «{options}»",
    decided_accept: "{question} : «{options}» acceptée aussi",
    effect: "moyenne {before} → {after}/20",
    effect_same: "moyenne inchangée ({after}/20)",
    effect_marks: "{n} {n:note change|note change|notes changent}\u{a0}: {list}",
    effect_no_mark: "aucune note ne change",
    undo: "Annuler",
    anomalies_title: "Copies à regarder de près",
    anomalies_hint: "Une anomalie est une raison de poser une question, jamais un verdict.",
    other_paper: "{name} : copie d'un autre paquet (version entraînement, autre publication ou autre QCM), non comptée dans les notes",
    same_name: "{name} : {n} copies sous ce nom",
    unknown_questions: "{name} : {n} {n:réponse|réponse|réponses} à des questions absentes du corrigé",
    identical: "{first} et {second} : mêmes réponses, dont {n} erreurs identiques",
    left_window: "{name} : {n} {n:sortie|sortie|sorties} de la fenêtre d'épreuve ({minutes} dehors)",
    overtime: "{name} : temps dépassé de {minutes}, temps majoré compris (la note n'en tient pas compte)",
    fast: "{name} : très bonne copie rendue en {minutes}",
    hurried: "{name} : copie rendue en {minutes} (temps de lecture estimé du sujet : {planned})",
    extra_time: "{name} : {extension}, à vérifier avec votre liste d'aménagements",
    untimed: "{name} : sans limite de temps, à vérifier avec votre liste d'aménagements",
    marks_title: "Notes",
    columns: [
        "Nom",
        "Note /20",
        "Justes",
        "En partie justes",
        "Fausses",
        "Sans réponse",
        "Durée",
        "Détails",
    ],
    flagged: "À regarder de près",
    flag_same_name: "{n} copies sous ce nom",
    flag_unknown_questions: "{n} {n:réponse|réponse|réponses} hors corrigé",
    flag_identical: "mêmes réponses que {name}",
    flag_left_window: "{n} {n:sortie|sortie|sorties} de la fenêtre",
    flag_overtime: "temps dépassé de {minutes}",
    flag_fast: "très bonne en {minutes}",
    flag_hurried: "rendue en {minutes}",
    extra_time_pill: "Temps majoré déclaré\u{a0}: la durée est comparée à la limite du candidat",
    arrangements_title: "Temps majoré déclaré (un aménagement, pas une anomalie)\u{a0}:",
    open_sheet: "Fiche",
    open_timeline: "Chronologie",
    timeline_title: "Chronologie de la copie",
    timeline_hint: "Des faits pour en parler avec le candidat, jamais un verdict.",
    timeline_name: "{name} · rendue après {duration}",
    timeline_summary: "{changes} {changes:changement|changement|changements} de réponse : {rw} de juste à faux, {wr} de faux à juste, {ww} de faux à faux. {away} {away:sortie|sortie|sorties} de la fenêtre d'épreuve, {minutes} dehors.",
    timeline_legend: "Vert : réponse juste · Ambre : en partie juste · Rouge : réponse fausse · Gris : hors de la fenêtre d'épreuve",
    timeline_empty: "Rien n'a été enregistré pour cette copie.",
    tl_answer: "{question} : «{options}»",
    tl_right: "juste",
    tl_partly: "en partie juste",
    tl_wrong: "faux",
    tl_changes: [
        "remplace une réponse juste",
        "corrige une réponse fausse",
        "change une réponse fausse",
    ],
    tl_added: "complète sa réponse",
    tl_removed: "retire une case",
    tl_cleared: "{question} : réponse effacée",
    tl_away: "quitte la fenêtre d'épreuve ({duration})",
    tl_away_open: "quitte la fenêtre d'épreuve (pas revenu avant la remise)",
    tl_submitted: "rend sa copie",
    export_notes: "Notes des candidats (notes.csv) : pour le bulletin, une ligne par copie",
    export_themes: "Bilan par thème (themes.csv) : ce que la classe maîtrise",
    export_questions: "Bilan par question (questions.csv) : chaque question et chaque réponse",
    downloaded: "Fichier téléchargé : {name}",
    print_all: "Imprimer les fiches de révision (copies avec des erreurs)",
    sheet_title: "Ce que j'ai à revoir",
    sheet_where: "Où j'en suis",
    sheet_mistakes: "Mes erreurs ({n})",
    sheet_none: "Aucune. Rien à revoir sur ce QCM.",
    sheet_yours: "J'ai coché\u{a0}:",
    sheet_blank: "Je n'ai pas répondu.",
    sheet_extra: "fausse",
    sheet_missing: "J'ai oublié\u{a0}:",
    sheet_right: "La bonne réponse :",
    sheet_also: "Acceptée aussi :",
    sheet_key_in_doubt: "Le corrigé de cette question est en cours de vérification : posez la question en classe.",
    sheet_remember: "À retenir :",
    sheet_revise: "Réviser :",
    sheet_start: "Par quoi commencer",
    sheet_too_few: "(trop peu de questions pour conclure)",
    mastery: ["acquis", "fragile", "à reprendre"],
    print_student_sheet: "Imprimer cette fiche",
    export: "Exporter les résultats (CSV)",
    tip_export: "Exporter les résultats (CSV) de la classe",
    tip_open_sheet: "Fiche de révision de ce candidat",
    tip_open_timeline: "Chronologie de cette copie",
    tip_undo: "Annuler cette décision",
    print: "Imprimer",
};

/// The teacher demo: what the status line says and the tour of what to try.
#[derive(PartialEq)]
pub struct DemoTexts {
    pub preparing: &'static str,
    pub ready: &'static str,
    pub failed: &'static str,
    pub title: &'static str,
    pub intro: &'static str,
    /// Title and text of each step, in the order of `demo::STEP_SPACES`.
    pub steps: [(&'static str, &'static str); 8],
    pub identity_note: &'static str,
    /// Asked before the demo paper takes the place of a draft that holds work.
    pub confirm: &'static str,
    /// The answer of `confirm` that opens the demo.
    pub open: &'static str,
    /// The tour's button that ends the visit and brings the draft back.
    pub leave: &'static str,
    /// Asked on leaving when the demo paper was changed during the visit.
    pub leave_confirm: &'static str,
    /// Said once the visit is over.
    pub left: &'static str,
}

pub static DEMO_EN: DemoTexts = DemoTexts {
    preparing: "Preparing the sample class: paper, package and 32 fictional copies...",
    ready: "Sample class ready: the paper is in the editor, 32 fictional copies wait in Correct.",
    failed: "The sample class could not be prepared.",
    title: "Sample class tour",
    intro: "A fictional paper and class. Click a step to go there.",
    steps: [
        (
            "Write.",
            "Edit a question; the preview shows it as a student will, on a phone or in the dark theme, with its formulas, picture and coloured code.",
        ),
        (
            "Check.",
            "The live check flags every problem, question by question, before anything is published.",
        ),
        (
            "Set up.",
            "Duration, scoring, penalties, shuffling, and the themes with their course references.",
        ),
        (
            "Publish.",
            "In class, open the room: students scan a code and their copies arrive here by themselves. From afar, send the link or the file.",
        ),
        (
            "Correct.",
            "32 fictional copies are already in: what to explain again tomorrow and to whom, then the marks.",
        ),
        (
            "Settle a doubtful key.",
            "A box ticked by mistake puts the key in doubt: accept the answer the strongest students chose, and every mark is computed again.",
        ),
        (
            "Look at a copy.",
            "Identical copies, exits from the window, overtime: open a student's timeline or revision sheet, export the marks as CSV.",
        ),
        (
            "Import and export.",
            "In the top bar: import a GIFT, Moodle XML, Aiken or CSV bank, export to Moodle or as a paper without answers.",
        ),
    ],
    identity_note: "The copies are opened with a public sample key that serves them only. Your own papers get their own key by themselves.",
    confirm: "Open the sample class? Your draft is set aside and comes back when you leave the tour.",
    open: "Open the sample class",
    leave: "Leave the sample class",
    leave_confirm: "Leave the tour? Your changes to the sample paper are dropped and your draft comes back.",
    left: "Tour over: your draft is back in the editor.",
};

pub static DEMO_FR: DemoTexts = DemoTexts {
    preparing: "Préparation de la classe d'exemple : sujet, paquet et 32 copies fictives...",
    ready: "Classe d'exemple prête : le sujet est dans l'éditeur, 32 copies fictives attendent dans Corriger.",
    failed: "La classe d'exemple n'a pas pu être préparée.",
    title: "Visite de la classe d'exemple",
    intro: "Un sujet et une classe fictifs. Cliquez une étape pour y aller.",
    steps: [
        (
            "Rédiger.",
            "Modifiez une question ; l'aperçu la montre comme le candidat la verra, sur téléphone ou en thème sombre, avec ses formules, son image et son code coloré.",
        ),
        (
            "Vérifier.",
            "Le contrôle en direct signale chaque problème, question par question, avant toute publication.",
        ),
        (
            "Régler.",
            "Durée, barème, pénalités, mélange, et les thèmes avec leur renvoi de cours.",
        ),
        (
            "Publier.",
            "En classe, ouvrez la salle : les candidats scannent un code et leurs copies arrivent ici toutes seules. À distance, envoyez le lien ou le fichier.",
        ),
        (
            "Corriger.",
            "32 copies fictives sont déjà là : ce qu'il faut réexpliquer demain et à qui, puis les notes.",
        ),
        (
            "Trancher une clé douteuse.",
            "Une case cochée par erreur fait douter de la clé : acceptez la réponse choisie par les meilleurs candidats, et toutes les notes sont recalculées.",
        ),
        (
            "Examiner une copie.",
            "Copies identiques, sorties de fenêtre, dépassement de temps : ouvrez la chronologie d'un candidat ou sa fiche de révision, exportez les notes en CSV.",
        ),
        (
            "Importer et exporter.",
            "Dans la barre du haut : importez une banque GIFT, Moodle XML, Aiken ou CSV, exportez vers Moodle ou en sujet sans réponses.",
        ),
    ],
    identity_note: "Les copies sont ouvertes avec une clé d'exemple publique, qui ne sert qu'à elles. Vos propres sujets recevront leur clé tout seuls.",
    confirm: "Ouvrir la classe d'exemple ? Votre brouillon est mis de côté et revient quand vous quittez la visite.",
    open: "Ouvrir la classe d'exemple",
    leave: "Quitter la classe d'exemple",
    leave_confirm: "Quitter la visite ? Vos modifications du sujet d'exemple sont abandonnées et votre brouillon revient.",
    left: "Visite terminée : votre brouillon est revenu dans l'éditeur.",
};

#[cfg(test)]
mod tests {
    use mcq_model::{Issue, Location, Severity};

    use super::{EN, FR, fill};

    #[test]
    fn counts_pick_their_singular_or_plural() {
        let one = fill("{n} {n:copie|copies}", &[("n", "1".to_string())]);
        let many = fill("{n} {n:copie|copies}", &[("n", "3".to_string())]);
        assert_eq!((one.as_str(), many.as_str()), ("1 copie", "3 copies"));
        assert_eq!(
            fill(
                "{a} {a:x|y}, {b} {b:x|y}",
                &[("a", "1".into()), ("b", "0".into())]
            ),
            "1 x, 0 y"
        );
        let zero = "{n} {n:copie|copie|copies}";
        let say = |n: &str| fill(zero, &[("n", n.to_string())]);
        assert_eq!(
            [say("0"), say("1"), say("2")],
            ["0 copie", "1 copie", "2 copies"]
        );
    }

    #[test]
    fn the_editor_names_fields_where_the_core_names_syntax() {
        let issue = Issue::new(
            Severity::Warning,
            "NO_RULE",
            Location::Paper,
            "No rule to remember: add `RULE:`.",
            "Aucune règle à retenir : ajoutez `RULE:`.",
        );
        assert_eq!(
            FR.form_issue(&issue),
            "Aucune règle à retenir : remplissez « Règle à retenir »."
        );
        assert_eq!(
            EN.form_issue(&issue),
            "No rule to remember: fill in “Rule to remember”."
        );
    }

    #[test]
    fn no_core_message_reaches_the_editor_with_its_syntax() {
        let mut project = mcq_edit::Project::default();
        project.paper.questions.push(mcq_model::Question {
            id: "q1".into(),
            options: vec![mcq_model::AnswerOption::default(); 2],
            ..mcq_model::Question::default()
        });
        for issue in project.issues() {
            for text in [FR.form_issue(&issue), EN.form_issue(&issue)] {
                for syntax in ["`RULE:`", "`[x]`", "`COURSE:`", "`level 1`", "`title:`"] {
                    assert!(!text.contains(syntax), "{text}");
                }
            }
        }
    }
}
