use crate::config::{Rule, Schema, ValueType};
use crate::parser::Environment;
use serde::Serialize;

#[derive(Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Severity {
    Error,
    Warning,
}

#[derive(Debug, Serialize)]
pub struct Finding {
    pub variable: String,
    pub severity: Severity,
    pub message: &'static str,
}

#[derive(Debug, Serialize)]
pub struct Report {
    pub passed: usize,
    pub findings: Vec<Finding>,
}

impl Report {
    pub fn failed(&self, strict: bool) -> bool {
        self.findings
            .iter()
            .any(|f| f.severity == Severity::Error || strict)
    }
}

fn validate_value(value: &str, rule: &Rule) -> Result<(), &'static str> {
    if value.trim().is_empty() && rule.required {
        return Err("Required value is empty");
    }
    if rule
        .min_length
        .is_some_and(|min| value.chars().count() < min)
    {
        return Err("Value is shorter than minimum length");
    }
    match rule.kind {
        ValueType::String => {}
        ValueType::Integer => {
            let number = value.parse::<i64>().map_err(|_| "Expected integer")?;
            if rule.min.is_some_and(|min| number < min)
                || rule.max.is_some_and(|max| number > max)
            {
                return Err("Integer outside allowed bounds");
            }
        }
        ValueType::Boolean if !matches!(value, "true" | "false") => {
            return Err("Expected true or false");
        }
        ValueType::Url if !url::Url::parse(value).is_ok_and(|url| url.has_host()) => {
            return Err("Expected an absolute URL with a host");
        }
        _ => {}
    }
    if rule
        .allowed
        .as_ref()
        .is_some_and(|allowed| !allowed.iter().any(|candidate| candidate == value))
    {
        return Err("Value is not in the allowed list");
    }
    Ok(())
}

pub fn validate(env: &Environment, schema: &Schema) -> Report {
    let mut report = Report {
        passed: 0,
        findings: Vec::new(),
    };
    let mut add = |variable: &str, severity, message| {
        report.findings.push(Finding {
            variable: variable.to_owned(),
            severity,
            message,
        });
    };
    for key in &env.duplicates {
        add(key, Severity::Error, "Duplicate variable definition");
    }
    for (key, rule) in &schema.variables {
        let result = match env.values.get(key) {
            Some(value) => validate_value(value, rule),
            None if rule.required => Err("Missing required variable"),
            None => continue,
        };
        match result {
            Ok(()) if !env.duplicates.contains(key) => report.passed += 1,
            Ok(()) => {}
            Err(message) => add(key, Severity::Error, message),
        }
    }
    for key in env.values.keys() {
        if !schema.variables.contains_key(key) {
            add(key, Severity::Warning, "Unknown variable");
        }
    }
    report
}
