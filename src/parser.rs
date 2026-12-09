use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Default)]
pub struct Environment {
    pub values: BTreeMap<String, String>,
    pub duplicates: BTreeSet<String>,
}

pub fn valid_name(name: &str) -> bool {
    let mut chars = name.chars();
    matches!(chars.next(), Some(c) if c.is_ascii_alphabetic() || c == '_')
        && chars.all(|c| c.is_ascii_alphanumeric() || c == '_')
}

fn parse_value(raw: &str) -> Option<String> {
    let raw = raw.trim();
    if let Some(quote) = raw.chars().next().filter(|c| *c == '\'' || *c == '"') {
        let mut value = String::new();
        let mut escaped = false;
        for (index, ch) in raw[1..].char_indices() {
            if escaped {
                match ch {
                    'n' => value.push('\n'),
                    'r' => value.push('\r'),
                    't' => value.push('\t'),
                    '\\' | '"' | '$' => value.push(ch),
                    _ => return None,
                }
                escaped = false;
            } else if ch == '\\' && quote == '"' {
                escaped = true;
            } else if ch == quote {
                let tail = raw[index + 2..].trim();
                return (tail.is_empty() || tail.starts_with('#')).then_some(value);
            } else {
                value.push(ch);
            }
        }
        return None;
    }
    let end = raw
        .char_indices()
        .find(|(i, c)| *c == '#' && (*i == 0 || raw[..*i].ends_with(char::is_whitespace)))
        .map_or(raw.len(), |(i, _)| i);
    Some(raw[..end].trim_end().to_owned())
}

/// Parse a deliberately limited, literal dotenv syntax. No process environment
/// lookup, variable interpolation, shell evaluation, or multiline values.
pub fn parse(input: &str) -> Result<Environment, String> {
    let mut env = Environment::default();
    for (index, line) in input.trim_start_matches('\u{feff}').lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let line = line
            .strip_prefix("export ")
            .map_or(line, str::trim_start);
        let error = || format!("Invalid dotenv syntax on line {}", index + 1);
        let (key, raw) = line.split_once('=').ok_or_else(error)?;
        let key = key.trim();
        if !valid_name(key) {
            return Err(error());
        }
        let value = parse_value(raw).ok_or_else(error)?;
        if env.values.insert(key.to_owned(), value).is_some() {
            env.duplicates.insert(key.to_owned());
        }
    }
    Ok(env)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn literal_values_and_comments() {
        let env = parse("A=x#y\nB='x # y'\nexport C=hello # comment\nD=\"${HOME}\"\n").unwrap();
        assert_eq!(env.values["A"], "x#y");
        assert_eq!(env.values["B"], "x # y");
        assert_eq!(env.values["C"], "hello");
        assert_eq!(env.values["D"], "${HOME}");
    }

    #[test]
    fn duplicate_names_are_recorded() {
        let env = parse("A=one\nA=two").unwrap();
        assert!(env.duplicates.contains("A"));
    }

    #[test]
    fn errors_do_not_include_input() {
        let err = parse("SECRET=\"private-value").unwrap_err();
        assert_eq!(err, "Invalid dotenv syntax on line 1");
    }
}
