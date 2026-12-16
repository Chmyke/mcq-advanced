//! A statement or an option as plain readable text, where no formula can be drawn: a cell of a
//! spreadsheet, a short title, a tooltip. Markdown marks go, LaTeX becomes what a teacher would
//! write by hand: `$\frac{1}{2} + \frac{1}{3}$` reads `1/2 + 1/3`, `$x^2 \le 4$` reads `x² ≤ 4`.
//! Pure, no allocation beyond the result; unknown commands keep their name without the backslash.

/// `source` as plain text on one line: Markdown emphasis and code marks removed, formulas between
/// `$` or `$$` written out.
pub fn readable(source: &str) -> String {
    let mut out = String::new();
    let mut rest = source;
    while let Some(start) = rest.find('$') {
        out.push_str(&plain(&rest[..start]));
        let after = &rest[start..];
        let fence = if after.starts_with("$$") { "$$" } else { "$" };
        let inner = &after[fence.len()..];
        match inner.find(fence) {
            Some(end) => {
                out.push_str(&latex(&inner[..end]));
                rest = &inner[end + fence.len()..];
            }
            None => {
                // A lone dollar is a price, not a formula.
                out.push_str(&plain(after));
                rest = "";
            }
        }
    }
    out.push_str(&plain(rest));
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Markdown outside formulas: emphasis and code marks removed.
fn plain(text: &str) -> String {
    text.replace("**", "").replace("__", "").replace('`', "")
}

/// A LaTeX formula as text.
pub fn latex(source: &str) -> String {
    let chars: Vec<char> = source.chars().collect();
    let mut at = 0;
    let text = sequence(&chars, &mut at, false);
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Reads until the end, or until the closing brace of a group when `group`.
fn sequence(chars: &[char], at: &mut usize, group: bool) -> String {
    let mut out = String::new();
    while *at < chars.len() {
        let c = chars[*at];
        match c {
            '}' if group => {
                *at += 1;
                return out;
            }
            '{' => {
                *at += 1;
                out.push_str(&sequence(chars, at, true));
            }
            '\\' => {
                *at += 1;
                out.push_str(&command(chars, at));
            }
            '^' | '_' => {
                *at += 1;
                let arg = argument(chars, at);
                out.push_str(&script(&arg, c == '^'));
            }
            '~' => {
                *at += 1;
                out.push(' ');
            }
            _ => {
                *at += 1;
                out.push(c);
            }
        }
    }
    out
}

/// One argument: a group, a command or a single character.
fn argument(chars: &[char], at: &mut usize) -> String {
    while *at < chars.len() && chars[*at] == ' ' {
        *at += 1;
    }
    match chars.get(*at) {
        Some('{') => {
            *at += 1;
            sequence(chars, at, true)
        }
        Some('\\') => {
            *at += 1;
            command(chars, at)
        }
        Some(c) => {
            *at += 1;
            c.to_string()
        }
        None => String::new(),
    }
}

/// Parentheses around anything longer than a number or a name, so `1/(x+1)` stays right.
fn operand(text: &str) -> String {
    let text = text.trim();
    let simple = text
        .chars()
        .all(|c| c.is_alphanumeric() || c == '.' || c == ',')
        || text.chars().count() <= 1;
    if simple {
        text.to_string()
    } else {
        format!("({text})")
    }
}

const SUPERSCRIPTS: [(char, char); 14] = [
    ('0', '⁰'),
    ('1', '¹'),
    ('2', '²'),
    ('3', '³'),
    ('4', '⁴'),
    ('5', '⁵'),
    ('6', '⁶'),
    ('7', '⁷'),
    ('8', '⁸'),
    ('9', '⁹'),
    ('+', '⁺'),
    ('-', '⁻'),
    ('n', 'ⁿ'),
    ('i', 'ⁱ'),
];

const SUBSCRIPTS: [(char, char); 12] = [
    ('0', '₀'),
    ('1', '₁'),
    ('2', '₂'),
    ('3', '₃'),
    ('4', '₄'),
    ('5', '₅'),
    ('6', '₆'),
    ('7', '₇'),
    ('8', '₈'),
    ('9', '₉'),
    ('+', '₊'),
    ('-', '₋'),
];

/// An exponent or an index: small characters when every one has its small form, otherwise
/// `^(...)` or `_...`.
fn script(arg: &str, up: bool) -> String {
    let table: &[(char, char)] = if up { &SUPERSCRIPTS } else { &SUBSCRIPTS };
    let small: Option<String> = arg
        .trim()
        .chars()
        .map(|c| table.iter().find(|(k, _)| *k == c).map(|(_, v)| *v))
        .collect();
    match small {
        Some(s) if !s.is_empty() => s,
        _ if up => format!("^{}", operand(arg)),
        _ => format!("_{}", operand(arg)),
    }
}

const SYMBOLS: [(&str, &str); 41] = [
    ("times", "×"),
    ("cdot", "·"),
    ("div", "÷"),
    ("le", "≤"),
    ("leq", "≤"),
    ("leqslant", "≤"),
    ("ge", "≥"),
    ("geq", "≥"),
    ("geqslant", "≥"),
    ("ne", "≠"),
    ("neq", "≠"),
    ("pm", "±"),
    ("mp", "∓"),
    ("approx", "≈"),
    ("equiv", "≡"),
    ("infty", "∞"),
    ("in", "∈"),
    ("notin", "∉"),
    ("subset", "⊂"),
    ("cup", "∪"),
    ("cap", "∩"),
    ("emptyset", "∅"),
    ("rightarrow", "→"),
    ("to", "→"),
    ("Rightarrow", "⇒"),
    ("Leftrightarrow", "⇔"),
    ("ldots", "…"),
    ("dots", "…"),
    ("cdots", "⋯"),
    ("degree", "°"),
    ("circ", "°"),
    ("pi", "π"),
    ("alpha", "α"),
    ("beta", "β"),
    ("gamma", "γ"),
    ("delta", "δ"),
    ("Delta", "Δ"),
    ("theta", "θ"),
    ("lambda", "λ"),
    ("mu", "μ"),
    ("sigma", "σ"),
];

/// A command after its backslash.
fn command(chars: &[char], at: &mut usize) -> String {
    let start = *at;
    while *at < chars.len() && chars[*at].is_ascii_alphabetic() {
        *at += 1;
    }
    if *at == start {
        // A one-character command: `\,`, `\{`, `\%`...
        let Some(&c) = chars.get(*at) else {
            return String::new();
        };
        *at += 1;
        return match c {
            ',' | ';' | ':' | '!' | ' ' => " ".to_string(),
            '\\' => " ".to_string(),
            other => other.to_string(),
        };
    }
    let name: String = chars[start..*at].iter().collect();
    match name.as_str() {
        "frac" | "dfrac" | "tfrac" => {
            let top = argument(chars, at);
            let bottom = argument(chars, at);
            format!("{}/{}", operand(&top), operand(&bottom))
        }
        "sqrt" => format!("√{}", operand(&argument(chars, at))),
        "text" | "mathrm" | "textrm" | "mathbf" | "textbf" | "mathit" | "textit"
        | "operatorname" | "mbox" => argument(chars, at),
        "left" | "right" | "big" | "Big" | "displaystyle" => String::new(),
        "quad" | "qquad" => " ".to_string(),
        "lt" => "<".to_string(),
        "gt" => ">".to_string(),
        "mathbb" => {
            let set = argument(chars, at);
            match set.as_str() {
                "R" => "ℝ",
                "N" => "ℕ",
                "Z" => "ℤ",
                "Q" => "ℚ",
                "C" => "ℂ",
                _ => return set,
            }
            .to_string()
        }
        other => SYMBOLS
            .iter()
            .find(|(k, _)| *k == other)
            .map_or_else(|| other.to_string(), |(_, v)| (*v).to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fractions_and_operators_read_as_by_hand() {
        assert_eq!(
            readable(r"Combien vaut $\frac{1}{2} + \frac{1}{3}$ ?"),
            "Combien vaut 1/2 + 1/3 ?"
        );
        assert_eq!(readable(r"$\frac{x+1}{2}$"), "(x+1)/2");
        assert_eq!(readable(r"$0 \times x = 5$"), "0 × x = 5");
        assert_eq!(readable(r"$x^2 \le 4$"), "x² ≤ 4");
        assert_eq!(readable(r"$a^{n+1}$"), "aⁿ⁺¹");
        assert_eq!(readable(r"$e^{x/2}$"), "e^(x/2)");
        assert_eq!(readable(r"$u_{10}$"), "u₁₀");
        assert_eq!(readable(r"$\sqrt{2}$ et $\sqrt{x+1}$"), "√2 et √(x+1)");
        assert_eq!(readable(r"$$\dfrac{6}{5}$$"), "6/5");
        assert_eq!(readable(r"$\left( a \right)$"), "( a )");
        assert_eq!(readable(r"$x \in \mathbb{R}$"), "x ∈ ℝ");
        assert_eq!(readable(r"$\text{aire} = \pi r^2$"), "aire = π r²");
    }

    #[test]
    fn markdown_marks_go_and_lone_dollars_stay() {
        assert_eq!(readable("**Gras** et `code`"), "Gras et code");
        assert_eq!(readable("Ça coûte 5 $ en tout"), "Ça coûte 5 $ en tout");
        assert_eq!(readable("deux\n  lignes"), "deux lignes");
        assert_eq!(readable(r"$\unknown{x}$"), "unknownx");
    }
}
