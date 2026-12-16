//! Formulas as plain text, for the places that show a line of text rather than a page: lists,
//! summaries, the length of an answer. `\frac{1}{2}` reads `1/2`, `\sqrt{x}` reads `√x`, `x^2`
//! reads `x²`. Nothing here is for the student's screen, where formulas are drawn as MathML.

use crate::{Segment, split};

/// A text with each formula replaced by its plain reading, and `\$` by a dollar sign.
pub fn readable(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for segment in split(text).segments {
        match segment {
            Segment::Text(prose) => out.push_str(&prose.replace(r"\$", "$")),
            Segment::Math { latex, .. } => out.push_str(&latex_to_text(latex)),
        }
    }
    out
}

/// The plain reading of a formula's LaTeX source: symbols as their characters, fractions with a
/// slash, roots with `√`, small powers and indices as superscript and subscript characters.
/// A command it does not know reads as its name.
pub fn latex_to_text(latex: &str) -> String {
    let chars: Vec<char> = latex.chars().collect();
    let mut reader = Reader { chars, at: 0 };
    let text = reader.sequence(None);
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

struct Reader {
    chars: Vec<char>,
    at: usize,
}

impl Reader {
    fn peek(&self) -> Option<char> {
        self.chars.get(self.at).copied()
    }

    /// Everything up to `end` (a closing brace) or the end of the source.
    fn sequence(&mut self, end: Option<char>) -> String {
        let mut out = String::new();
        while let Some(c) = self.peek() {
            if Some(c) == end {
                self.at += 1;
                break;
            }
            out.push_str(&self.item());
        }
        out
    }

    /// One argument: a group in braces, a command, or a single character.
    fn argument(&mut self) -> String {
        while self.peek().is_some_and(char::is_whitespace) {
            self.at += 1;
        }
        match self.peek() {
            Some('{') => {
                self.at += 1;
                self.sequence(Some('}'))
            }
            Some(_) => self.item(),
            None => String::new(),
        }
    }

    /// An optional argument in brackets, as the index of `\sqrt[3]{x}`.
    fn optional(&mut self) -> Option<String> {
        if self.peek() != Some('[') {
            return None;
        }
        self.at += 1;
        Some(self.sequence(Some(']')))
    }

    fn item(&mut self) -> String {
        let Some(c) = self.peek() else {
            return String::new();
        };
        self.at += 1;
        match c {
            '{' => self.sequence(Some('}')),
            '}' => String::new(),
            '\\' => self.command(),
            '^' => {
                let power = self.argument();
                raised(&power, superscript, '^')
            }
            '_' => {
                let index = self.argument();
                raised(&index, subscript, '_')
            }
            '~' => " ".to_string(),
            '*' => "×".to_string(),
            c => c.to_string(),
        }
    }

    fn command(&mut self) -> String {
        let start = self.at;
        while self.peek().is_some_and(|c| c.is_ascii_alphabetic()) {
            self.at += 1;
        }
        if self.at == start {
            // A one-character command: `\,`, `\{`, `\%`, `\$`...
            let Some(c) = self.peek() else {
                return String::new();
            };
            self.at += 1;
            return match c {
                ',' | ';' | ':' | ' ' | '>' => " ".to_string(),
                '!' => String::new(),
                '\\' => " ".to_string(),
                c => c.to_string(),
            };
        }
        let name: String = self.chars[start..self.at].iter().collect();
        match name.as_str() {
            "frac" | "dfrac" | "tfrac" | "cfrac" => {
                let top = self.argument();
                let bottom = self.argument();
                format!("{}/{}", grouped(&top), grouped(&bottom))
            }
            "sqrt" => {
                let degree = self.optional();
                let radicand = grouped(&self.argument());
                match degree.as_deref().map(str::trim) {
                    None | Some("") | Some("2") => format!("√{radicand}"),
                    Some("3") => format!("∛{radicand}"),
                    Some("4") => format!("∜{radicand}"),
                    Some(n) => format!("{}√{radicand}", raised(n, superscript, '^')),
                }
            }
            "text" | "textrm" | "textbf" | "textit" | "mathrm" | "mathbf" | "mathit" | "mathsf"
            | "mathtt" | "mathbb" | "mathcal" | "operatorname" | "boldsymbol" | "overline"
            | "underline" | "vec" | "hat" | "bar" | "widehat" | "overrightarrow" | "mbox" => {
                self.argument()
            }
            "left" | "right" | "big" | "Big" | "bigg" | "Bigg" | "displaystyle" | "textstyle"
            | "limits" | "nolimits" => String::new(),
            "quad" | "qquad" => " ".to_string(),
            other => symbol(other).map_or_else(|| other.to_string(), str::to_string),
        }
    }
}

/// A fraction's part keeps its meaning once flattened: `(x+1)/2`, not `x+1/2`.
fn grouped(part: &str) -> String {
    let part = part.trim();
    let simple = part
        .chars()
        .all(|c| c.is_alphanumeric() || matches!(c, '.' | ',' | '²' | '³' | '√'));
    if simple || part.is_empty() {
        part.to_string()
    } else {
        format!("({part})")
    }
}

/// A power or an index in raised or lowered characters when each has one, else `^(...)`.
fn raised(part: &str, map: fn(char) -> Option<char>, mark: char) -> String {
    let part = part.trim();
    if part == "\u{2218}" || part == "°" {
        return "°".to_string();
    }
    let mapped: Option<String> = part.chars().map(map).collect();
    match mapped {
        Some(text) if !text.is_empty() => text,
        _ if part.chars().count() == 1 => format!("{mark}{part}"),
        _ => format!("{mark}({part})"),
    }
}

fn superscript(c: char) -> Option<char> {
    Some(match c {
        '0' => '⁰',
        '1' => '¹',
        '2' => '²',
        '3' => '³',
        '4' => '⁴',
        '5' => '⁵',
        '6' => '⁶',
        '7' => '⁷',
        '8' => '⁸',
        '9' => '⁹',
        '+' => '⁺',
        '-' | '−' => '⁻',
        '=' => '⁼',
        '(' => '⁽',
        ')' => '⁾',
        'n' => 'ⁿ',
        'i' => 'ⁱ',
        _ => return None,
    })
}

fn subscript(c: char) -> Option<char> {
    Some(match c {
        '0' => '₀',
        '1' => '₁',
        '2' => '₂',
        '3' => '₃',
        '4' => '₄',
        '5' => '₅',
        '6' => '₆',
        '7' => '₇',
        '8' => '₈',
        '9' => '₉',
        '+' => '₊',
        '-' | '−' => '₋',
        '=' => '₌',
        '(' => '₍',
        ')' => '₎',
        _ => return None,
    })
}

/// The character of a symbol command, by name.
fn symbol(name: &str) -> Option<&'static str> {
    Some(match name {
        "times" => "×",
        "div" => "÷",
        "cdot" => "·",
        "pm" => "±",
        "mp" => "∓",
        "leq" | "le" | "leqslant" => "≤",
        "geq" | "ge" | "geqslant" => "≥",
        "neq" | "ne" => "≠",
        "approx" => "≈",
        "simeq" | "sim" => "∼",
        "equiv" => "≡",
        "infty" => "∞",
        "pi" => "π",
        "alpha" => "α",
        "beta" => "β",
        "gamma" => "γ",
        "delta" => "δ",
        "epsilon" | "varepsilon" => "ε",
        "theta" => "θ",
        "lambda" => "λ",
        "mu" => "μ",
        "rho" => "ρ",
        "sigma" => "σ",
        "tau" => "τ",
        "phi" | "varphi" => "φ",
        "omega" => "ω",
        "Delta" => "Δ",
        "Sigma" => "Σ",
        "Omega" => "Ω",
        "Pi" => "Π",
        "in" => "∈",
        "notin" => "∉",
        "subset" => "⊂",
        "cup" => "∪",
        "cap" => "∩",
        "emptyset" | "varnothing" => "∅",
        "forall" => "∀",
        "exists" => "∃",
        "to" | "rightarrow" => "→",
        "leftarrow" => "←",
        "Rightarrow" | "implies" => "⇒",
        "Leftrightarrow" | "iff" => "⇔",
        "degree" | "circ" => "°",
        "ldots" | "dots" | "cdots" => "…",
        "angle" => "∠",
        "perp" => "⊥",
        "parallel" => "∥",
        "sum" => "∑",
        "prod" => "∏",
        "int" => "∫",
        "partial" => "∂",
        "nabla" => "∇",
        "sin" => "sin ",
        "cos" => "cos ",
        "tan" => "tan ",
        "ln" => "ln ",
        "log" => "log ",
        "exp" => "exp ",
        "lim" => "lim ",
        "max" => "max ",
        "min" => "min ",
        "percent" => "%",
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fractions_roots_and_powers_read_as_text() {
        assert_eq!(latex_to_text(r"\frac{1}{2}"), "1/2");
        assert_eq!(latex_to_text(r"\frac{x+1}{2}"), "(x+1)/2");
        assert_eq!(latex_to_text(r"\sqrt{49}"), "√49");
        assert_eq!(latex_to_text(r"\sqrt{x+1}"), "√(x+1)");
        assert_eq!(latex_to_text(r"\sqrt[3]{8}"), "∛8");
        assert_eq!(latex_to_text("x^2"), "x²");
        assert_eq!(latex_to_text("x^{10}"), "x¹⁰");
        assert_eq!(latex_to_text("e^{ix}"), "e^(ix)");
        assert_eq!(latex_to_text("x_1 + x_{12}"), "x₁ + x₁₂");
        assert_eq!(latex_to_text("a^b"), "a^b");
    }

    #[test]
    fn symbols_read_as_their_characters() {
        assert_eq!(latex_to_text(r"3 \times 4 \div 2"), "3 × 4 ÷ 2");
        assert_eq!(latex_to_text(r"x \leq 2 \geq \pi"), "x ≤ 2 ≥ π");
        assert_eq!(latex_to_text(r"90^\circ"), "90°");
        assert_eq!(latex_to_text(r"\left( a \right)"), "( a )");
        assert_eq!(latex_to_text(r"10\,\text{cm}"), "10 cm");
        assert_eq!(latex_to_text(r"\unknown{x}"), "unknownx");
    }

    #[test]
    fn a_text_keeps_its_prose_and_reads_its_formulas() {
        assert_eq!(
            readable(r"Combien vaut $\frac{1}{2} + \frac{1}{3}$ ?"),
            "Combien vaut 1/2 + 1/3 ?"
        );
        assert_eq!(readable(r"$\sqrt{49} = 7$ cm"), "√49 = 7 cm");
        assert_eq!(readable(r"It costs \$5"), "It costs $5");
        assert_eq!(readable("$$x^2$$"), "x²");
        assert_eq!(readable("No formula here."), "No formula here.");
    }

    #[test]
    fn broken_sources_never_panic() {
        for source in [r"\frac{1}{", r"\sqrt[", "x^", "{{{", r"\", "}}"] {
            let _ = latex_to_text(source);
        }
    }
}
