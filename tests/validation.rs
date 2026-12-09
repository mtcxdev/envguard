use envguard::{config::Schema, parser, validator};

const SCHEMA: &str = r#"
[variables.PORT]
type = "integer"
min = 1
max = 65535

[variables.DEBUG]
type = "boolean"
required = false

[variables.SECRET]
type = "string"
min_length = 1

[variables.APP_ENV]
allowed = ["production", "development"]
"#;

#[test]
fn valid_configuration_passes() {
    let schema = Schema::parse(SCHEMA).unwrap();
    let env = parser::parse("PORT=3000\nSECRET=dummy\nAPP_ENV=production").unwrap();
    let report = validator::validate(&env, &schema);
    assert_eq!(report.passed, 3);
    assert!(!report.failed(true));
}

#[test]
fn invalid_configuration_does_not_leak_values() {
    let schema = Schema::parse(SCHEMA).unwrap();
    let env = parser::parse("PORT=70000\nSECRET=\nAPP_ENV=private-value\nDEBUG=yes").unwrap();
    let report = validator::validate(&env, &schema);
    assert!(report.failed(false));
    assert_eq!(report.findings.len(), 4);
    assert!(!serde_json::to_string(&report).unwrap().contains("private-value"));
}

#[test]
fn unknown_variables_warn_unless_strict() {
    let schema = Schema::parse(SCHEMA).unwrap();
    let env = parser::parse("PORT=3000\nSECRET=dummy\nAPP_ENV=production\nEXTRA=1").unwrap();
    let report = validator::validate(&env, &schema);
    assert!(!report.failed(false));
    assert!(report.failed(true));
}

#[test]
fn generated_schema_omits_values() {
    let env = parser::parse("TOKEN=private-value").unwrap();
    let schema = Schema::from_example(&env).unwrap();
    let output = toml::to_string(&schema).unwrap();
    assert!(output.contains("TOKEN"));
    assert!(!output.contains("private-value"));
}

#[test]
fn malformed_schema_is_redacted() {
    let err = Schema::parse("private-value = [").unwrap_err();
    assert!(!err.contains("private-value"));
}

#[test]
fn duplicate_and_missing_are_errors() {
    let schema = Schema::parse(SCHEMA).unwrap();
    let env = parser::parse("PORT=3000\nPORT=4000\nAPP_ENV=production").unwrap();
    let report = validator::validate(&env, &schema);
    assert!(report.failed(false));
    assert_eq!(report.findings.len(), 2);
}
