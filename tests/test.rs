extern crate dprint_development;
extern crate dprint_plugin_apfmt;

use std::path::PathBuf;
use std::sync::Arc;

use dprint_core::configuration::*;
use dprint_development::*;
use dprint_plugin_apfmt::configuration::Configuration;
use dprint_plugin_apfmt::configuration::Edition;
use dprint_plugin_apfmt::configuration::UseSmallHeuristics;
use dprint_plugin_apfmt::configuration::resolve_config;
use dprint_plugin_apfmt::*;

#[test]
fn test_specs() {
  let global_config = GlobalConfiguration::default();

  run_specs(
    &PathBuf::from("./tests/specs"),
    &ParseSpecOptions {
      default_file_name: "file.rs",
    },
    &RunSpecsOptions {
      fix_failures: false,
      format_twice: true,
    },
    {
      let global_config = global_config.clone();
      Arc::new(move |file_path, file_text, _range, spec_config| {
        let spec_config: ConfigKeyMap = serde_json::from_value(spec_config.clone().into()).unwrap();
        let config_result = resolve_config(spec_config, &global_config);
        ensure_no_diagnostics(&config_result.diagnostics);

        format_text(file_path, file_text, &config_result.config).map_err(|err| err.into())
      })
    },
    Arc::new(move |_file_path, _file_text, _spec_config| panic!("Plugin does not support dprint-core tracing.")),
  )
}

#[test]
fn should_have_schema_defaults_matching_resolved_config() {
  let schema: serde_json::Value = serde_json::from_str(include_str!("../deployment/schema.json")).unwrap();
  let properties = schema["properties"].as_object().unwrap();
  let config = serde_json::to_value(default_config()).unwrap();
  let config = config.as_object().unwrap();
  assert_eq!(properties.len(), config.len());
  for (key, value) in config {
    assert_eq!(&properties[key]["default"], value, "default of {key}");
  }
}

#[test]
fn should_scale_heuristics_from_line_width() {
  let config = resolve_map(ConfigKeyMap::from([(
    "lineWidth".to_string(),
    ConfigKeyValue::from_i32(155),
  )]));
  assert_eq!(widths(&config), [96, 112, 29, 56, 96, 96, 80, 80]);

  // smaller lineWidth does not scale heuristics down
  let config = resolve_map(ConfigKeyMap::from([(
    "lineWidth".to_string(),
    ConfigKeyValue::from_i32(50),
  )]));
  assert_eq!(config.line_width, 50);
  assert_eq!(widths(&config), [60, 70, 18, 35, 60, 60, 50, 50]);

  let config = resolve_map(ConfigKeyMap::from([
    ("lineWidth".to_string(), ConfigKeyValue::from_i32(80)),
    ("useSmallHeuristics".to_string(), ConfigKeyValue::from_str("max")),
  ]));
  assert_eq!(widths(&config), [80; 8]);

  let config = resolve_map(ConfigKeyMap::from([
    ("lineWidth".to_string(), ConfigKeyValue::from_i32(80)),
    ("useSmallHeuristics".to_string(), ConfigKeyValue::from_str("off")),
  ]));
  assert_eq!(widths(&config), [80, 80, 0, 0, 80, 80, 0, 0]);

  // explicit width overrides heuristics and is capped at lineWidth
  let config = resolve_map(ConfigKeyMap::from([
    ("lineWidth".to_string(), ConfigKeyValue::from_i32(80)),
    ("useSmallHeuristics".to_string(), ConfigKeyValue::from_str("max")),
    ("fnCallWidth".to_string(), ConfigKeyValue::from_i32(30)),
    ("chainWidth".to_string(), ConfigKeyValue::from_i32(90)),
  ]));
  assert_eq!(widths(&config), [30, 80, 80, 80, 80, 80, 80, 80]);
}

#[test]
fn should_use_global_config() {
  let global = GlobalConfiguration {
    line_width: Some(120),
    indent_width: Some(2),
    use_tabs: Some(true),
    new_line_kind: Some(NewLineKind::LineFeed),
  };
  let result = resolve_config(ConfigKeyMap::new(), &global);
  assert!(result.diagnostics.is_empty());
  assert_eq!(result.config.line_width, 120);
  assert_eq!(result.config.indent_width, 2);
  assert_eq!(result.config.new_line_kind, NewLineKind::LineFeed);
  assert_eq!(result.config.fn_call_width, 72);
  assert_eq!(result.config.edition, Edition::Edition2024);
  assert_eq!(result.config.use_small_heuristics, UseSmallHeuristics::Default);

  // accepts edition as either a string or an integer
  let config = resolve_map(ConfigKeyMap::from([(
    "edition".to_string(),
    ConfigKeyValue::from_i32(2021),
  )]));
  assert_eq!(config.edition, Edition::Edition2021);
}

#[test]
fn should_report_invalid_config() {
  let result = resolve_config(
    ConfigKeyMap::from([
      ("lineWidth".to_string(), ConfigKeyValue::from_i32(0)),
      ("edition".to_string(), ConfigKeyValue::from_str("2020")),
      ("useSmallHeuristics".to_string(), ConfigKeyValue::from_str("invalid")),
      ("useTabs".to_string(), ConfigKeyValue::from_bool(true)),
    ]),
    &GlobalConfiguration::default(),
  );
  let property_names = result
    .diagnostics
    .iter()
    .map(|d| d.property_name.as_str())
    .collect::<Vec<_>>();
  assert_eq!(
    property_names,
    ["lineWidth", "useSmallHeuristics", "edition", "useTabs"]
  );
  // falls back to a safe non-zero lineWidth
  assert_eq!(result.config.line_width, 100);
}

#[test]
fn should_handle_newlines() {
  let mut config = default_config();
  config.new_line_kind = NewLineKind::CarriageReturnLineFeed;
  let result = format_text(&PathBuf::from("./file.rs"), "fn f() {\nlet x = 1;\n}\n", &config).unwrap();
  assert_eq!(result.unwrap(), "fn f() {\r\n    let x = 1;\r\n}\r\n");

  config.new_line_kind = NewLineKind::Auto;
  let result = format_text(&PathBuf::from("./file.rs"), "fn f() {\r\nlet x = 1;\r\n}\r\n", &config).unwrap();
  assert_eq!(result.unwrap(), "fn f() {\r\n    let x = 1;\r\n}\r\n");

  let result = format_text(
    &PathBuf::from("./file.rs"),
    "fn f() {\r\n    let x = 1;\r\n}\r\n",
    &config,
  )
  .unwrap();
  assert!(result.is_none());

  config.new_line_kind = NewLineKind::LineFeed;
  let result = format_text(
    &PathBuf::from("./file.rs"),
    "fn f() {\r\n    let x = 1;\r\n}\r\n",
    &config,
  )
  .unwrap();
  assert_eq!(result.unwrap(), "fn f() {\n    let x = 1;\n}\n");
}

#[test]
fn should_handle_empty_and_whitespace_only_files() {
  assert!(
    format_text(&PathBuf::from("./file.rs"), "", &default_config())
      .unwrap()
      .is_none()
  );
  assert_eq!(
    format_text(&PathBuf::from("./file.rs"), "   \n\n  ", &default_config())
      .unwrap()
      .unwrap(),
    ""
  );
}

#[test]
fn should_handle_shebang_and_comments_only() {
  let formatted = format_text(
    &PathBuf::from("./file.rs"),
    "#!/usr/bin/env rust-script\n\nfn main() {}\n",
    &default_config(),
  )
  .unwrap();
  assert!(formatted.is_none());

  let formatted = format_text(&PathBuf::from("./file.rs"), "// just a comment\n", &default_config()).unwrap();
  assert!(formatted.is_none());
}

#[test]
fn should_return_none_when_formatted() {
  let result = format_text(&PathBuf::from("./file.rs"), "fn main() {}\n", &default_config()).unwrap();
  assert!(result.is_none());
}

#[test]
fn should_report_syntax_errors_with_line_and_column() {
  let err = format_text(
    &PathBuf::from("./file.rs"),
    "fn main() {\n    let x = ;\n}\n",
    &default_config(),
  )
  .unwrap_err();
  assert!(matches!(err, FormatError::Syntax(_)));
  let message = err.to_string();
  assert!(message.contains("line 2, column 13"), "{message}");

  // CRLF line endings report the same line and column
  let err = format_text(
    &PathBuf::from("./file.rs"),
    "fn main() {\r\n    let x = ;\r\n}\r\n",
    &default_config(),
  )
  .unwrap_err();
  assert!(err.to_string().contains("line 2, column 13"), "{err}");
}

#[test]
fn should_allow_or_reject_unsupported_syntax() {
  let input = "fn f() {\n    let   v: m!() = 1;\n    try { 1 }\n}\n";
  let expected = "fn f() {\n    let v: m!() = 1;\n    try { 1 }\n}\n";

  // allowed by default, matching the apfmt CLI
  let formatted = format_text(&PathBuf::from("./file.rs"), input, &default_config())
    .unwrap()
    .unwrap();
  assert_eq!(formatted, expected);
  assert!(
    format_text(&PathBuf::from("./file.rs"), &formatted, &default_config())
      .unwrap()
      .is_none()
  );

  let mut strict = default_config();
  strict.allow_unsupported = false;
  let err = format_text(&PathBuf::from("./file.rs"), input, &strict).unwrap_err();
  assert!(matches!(err, FormatError::Unsupported(_)));
  let message = err.to_string();
  assert!(message.contains("MACRO_TYPE"), "{message}");
  assert!(message.contains("`try` block"), "{message}");
}

#[test]
fn should_apply_overflow_line_penalty() {
  let input = "fn run() {\n    compute(very_long_first_argument, very_long_second_argument);\n}\n";
  let mut low_penalty = default_config();
  low_penalty.line_width = 20;
  low_penalty.overflow_line_penalty = 0;
  let mut high_penalty = low_penalty.clone();
  high_penalty.overflow_line_penalty = 100;

  let low = format_text(&PathBuf::from("./file.rs"), input, &low_penalty)
    .unwrap()
    .unwrap();
  let high = format_text(&PathBuf::from("./file.rs"), input, &high_penalty).unwrap();
  assert_ne!(Some(low), high);
}

fn default_config() -> Configuration {
  resolve_config(Default::default(), &GlobalConfiguration::default()).config
}

fn resolve_map(config: ConfigKeyMap) -> Configuration {
  let result = resolve_config(config, &GlobalConfiguration::default());
  assert!(result.diagnostics.is_empty(), "{:?}", result.diagnostics);
  result.config
}

fn widths(config: &Configuration) -> [u32; 8] {
  [
    config.fn_call_width,
    config.attr_fn_like_width,
    config.struct_lit_width,
    config.struct_variant_width,
    config.array_width,
    config.chain_width,
    config.single_line_if_else_max_width,
    config.single_line_let_else_max_width,
  ]
}
