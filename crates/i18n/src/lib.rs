//! User interface translations.
//!
//! English source strings double as lookup keys: `tr!("Cancel")` returns "Cancel" in English and the French
//! catalog entry in French. A string with no entry falls back to English. The language is set once at startup,
//! so changing it takes a restart.
//!
//! Dynamic values go through named placeholders, never `format!` around `tr!`, so that translators can move
//! them: `tr!("Merging into «{layer}»", layer = name)`. Format numbers before passing them in.

use std::collections::HashMap;
use std::sync::OnceLock;

mod fr;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Language {
    #[default]
    English,
    French,
}

impl Language {
    pub const ALL: [Language; 2] = [Language::English, Language::French];

    /// Stable code used in settings files.
    pub fn code(self) -> &'static str {
        match self {
            Language::English => "en",
            Language::French => "fr",
        }
    }

    pub fn from_code(code: &str) -> Option<Language> {
        Language::ALL.into_iter().find(|language| language.code() == code)
    }

    /// The language's name in itself, as shown in the language menu.
    pub fn native_name(self) -> &'static str {
        match self {
            Language::English => "English",
            Language::French => "Français",
        }
    }
}

static ACTIVE_LANGUAGE: OnceLock<Language> = OnceLock::new();
static FRENCH_CATALOG: OnceLock<HashMap<&'static str, &'static str>> = OnceLock::new();

/// Sets the interface language. Only the first call has an effect: the language is fixed for the whole run.
pub fn set_language(language: Language) {
    let _ = ACTIVE_LANGUAGE.set(language);
}

pub fn language() -> Language {
    ACTIVE_LANGUAGE.get().copied().unwrap_or_default()
}

/// The active language's translation of an English source string.
pub fn translate(english: &'static str) -> &'static str {
    match language() {
        Language::English => english,
        Language::French => FRENCH_CATALOG
            .get_or_init(|| fr::entries().collect())
            .get(english)
            .copied()
            .unwrap_or(english),
    }
}

/// `value` with `decimals` digits after the decimal separator of the active language ("0.25" or "0,25").
pub fn format_decimal(value: f64, decimals: usize) -> String {
    let text = format!("{value:.decimals$}");
    match language() {
        Language::English => text,
        Language::French => text.replace('.', ","),
    }
}

/// Whether `count` takes the plural form: English pluralises 0 ("0 nodes"), French does not ("0 nœud").
pub fn is_plural(count: usize) -> bool {
    match language() {
        Language::English => count != 1,
        Language::French => count > 1,
    }
}

/// `number` with thousands grouped the way the active language writes them ("1,234,567" or "1 234 567").
pub fn group_digits(number: i64) -> String {
    let separator = match language() {
        Language::English => ',',
        Language::French => ' ',
    };
    let digits = number.unsigned_abs().to_string();
    let mut grouped = String::new();
    for (i, digit) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i) % 3 == 0 {
            grouped.push(separator);
        }
        grouped.push(digit);
    }
    if number < 0 { format!("-{grouped}") } else { grouped }
}

/// Translates an English UI string; `tr!("Text {name}", name = value)` also fills named placeholders.
#[macro_export]
macro_rules! tr {
    ($english:literal) => {
        $crate::translate($english)
    };
    ($english:literal, $($name:ident = $value:expr),+ $(,)?) => {{
        let mut text = $crate::translate($english).to_string();
        $(text = text.replace(concat!("{", stringify!($name), "}"), &$value.to_string());)+
        text
    }};
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    fn placeholders(text: &str) -> Vec<&str> {
        let mut names: Vec<&str> = text
            .split('{')
            .skip(1)
            .filter_map(|rest| rest.split_once('}').map(|(name, _)| name))
            .filter(|name| !name.is_empty() && name.chars().all(|c| c.is_alphanumeric() || c == '_'))
            .collect();
        names.sort_unstable();
        names.dedup();
        names
    }

    /// The string literals passed to `tr!` in a source file, unescaped the way rustc does for the common escapes.
    fn translated_literals(source: &str) -> Vec<String> {
        let mut literals = Vec::new();
        for (index, _) in source.match_indices("tr!(") {
            let preceding = source[..index].chars().next_back();
            if preceding.is_some_and(|character| character.is_alphanumeric() || character == '_') {
                continue;
            }
            let after_macro = &source[index + 4..];
            let Some(literal_body) = after_macro.trim_start().strip_prefix('"') else { continue };
            let mut literal = String::new();
            let mut characters = literal_body.chars();
            while let Some(character) = characters.next() {
                match character {
                    '"' => break,
                    '\\' => match characters.next() {
                        Some('n') => literal.push('\n'),
                        Some('t') => literal.push('\t'),
                        Some(escaped) => literal.push(escaped),
                        None => break,
                    },
                    other => literal.push(other),
                }
            }
            literals.push(literal);
        }
        literals
    }

    fn rust_sources(directory: &Path, found: &mut Vec<std::path::PathBuf>) {
        for entry in std::fs::read_dir(directory).unwrap().flatten() {
            let path = entry.path();
            if path.is_dir() {
                rust_sources(&path, found);
            } else if path.extension().is_some_and(|extension| extension == "rs") {
                found.push(path);
            }
        }
    }

    #[test]
    fn every_ui_string_has_a_french_translation() {
        let catalog: HashMap<&str, &str> = fr::entries().collect();
        let crates_directory = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
        let mut sources = Vec::new();
        rust_sources(crates_directory, &mut sources);
        let mut missing = Vec::new();
        for path in sources.iter().filter(|path| !path.starts_with(Path::new(env!("CARGO_MANIFEST_DIR")))) {
            let source = std::fs::read_to_string(path).unwrap();
            for literal in translated_literals(&source) {
                if !catalog.contains_key(literal.as_str()) {
                    missing.push(format!("{}: {literal:?}", path.display()));
                }
            }
        }
        assert!(missing.is_empty(), "strings without a French translation:\n{}", missing.join("\n"));
    }

    #[test]
    fn french_entries_keep_placeholders_and_agree_on_duplicates() {
        let mut seen: HashMap<&str, &str> = HashMap::new();
        for (english, french) in fr::entries() {
            assert_eq!(placeholders(english), placeholders(french), "placeholders differ for {english:?}");
            if let Some(previous) = seen.insert(english, french) {
                assert_eq!(previous, french, "two French translations for {english:?}");
            }
        }
    }

    #[test]
    fn placeholders_are_filled() {
        assert_eq!(tr!("{count} objects in {layer}", count = 3, layer = "Data"), "3 objects in Data");
        assert_eq!(Language::from_code("fr"), Some(Language::French));
        assert_eq!(Language::from_code("xx"), None);
        assert_eq!(group_digits(-1234567), "-1,234,567");
        assert!(is_plural(0) && !is_plural(1) && is_plural(2));
    }
}
