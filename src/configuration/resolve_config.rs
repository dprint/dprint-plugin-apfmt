use super::Configuration;
use super::Edition;
use super::UseSmallHeuristics;
use dprint_core::configuration::*;

/// Resolves configuration from a collection of key value strings.
///
/// # Example
///
/// ```
/// use dprint_core::configuration::ConfigKeyMap;
/// use dprint_core::configuration::resolve_global_config;
/// use dprint_plugin_apfmt::configuration::resolve_config;
///
/// let mut config_map = ConfigKeyMap::new(); // get a collection of key value pairs from somewhere
/// let global_config_result = resolve_global_config(&mut config_map);
///
/// // check global_config_result.diagnostics here...
///
/// let config_map = ConfigKeyMap::new(); // get a collection of k/v pairs from somewhere
/// let config_result = resolve_config(
///     config_map,
///     &global_config_result.config
/// );
///
/// // check config_result.diagnostics here and use config_result.config
/// ```
pub fn resolve_config(
  config: ConfigKeyMap,
  global_config: &GlobalConfiguration,
) -> ResolveConfigurationResult<Configuration> {
  let mut diagnostics = Vec::new();
  let mut config = config;

  // defaults match apfmt's own defaults rather than dprint's recommended ones
  let mut line_width = get_value(
    &mut config,
    "lineWidth",
    global_config.line_width.unwrap_or(100),
    &mut diagnostics,
  );
  if line_width == 0 {
    diagnostics.push(ConfigurationDiagnostic {
      property_name: "lineWidth".to_string(),
      message: "Value must be greater than 0.".to_string(),
    });
    line_width = 100;
  }

  let use_small_heuristics = get_value(
    &mut config,
    "useSmallHeuristics",
    UseSmallHeuristics::Default,
    &mut diagnostics,
  );

  let resolved_config = Configuration {
    line_width,
    indent_width: get_value(
      &mut config,
      "indentWidth",
      global_config.indent_width.unwrap_or(4),
      &mut diagnostics,
    ),
    new_line_kind: get_value(
      &mut config,
      "newLineKind",
      global_config.new_line_kind.unwrap_or(NewLineKind::Auto),
      &mut diagnostics,
    ),
    edition: get_edition(&mut config, &mut diagnostics),
    use_small_heuristics,
    fn_call_width: get_bounded_width(
      &mut config,
      "fnCallWidth",
      heuristic_width(use_small_heuristics, 60, line_width, true),
      line_width,
      &mut diagnostics,
    ),
    attr_fn_like_width: get_bounded_width(
      &mut config,
      "attrFnLikeWidth",
      heuristic_width(use_small_heuristics, 70, line_width, true),
      line_width,
      &mut diagnostics,
    ),
    struct_lit_width: get_bounded_width(
      &mut config,
      "structLitWidth",
      heuristic_width(use_small_heuristics, 18, line_width, false),
      line_width,
      &mut diagnostics,
    ),
    struct_variant_width: get_bounded_width(
      &mut config,
      "structVariantWidth",
      heuristic_width(use_small_heuristics, 35, line_width, false),
      line_width,
      &mut diagnostics,
    ),
    array_width: get_bounded_width(
      &mut config,
      "arrayWidth",
      heuristic_width(use_small_heuristics, 60, line_width, true),
      line_width,
      &mut diagnostics,
    ),
    chain_width: get_bounded_width(
      &mut config,
      "chainWidth",
      heuristic_width(use_small_heuristics, 60, line_width, true),
      line_width,
      &mut diagnostics,
    ),
    single_line_if_else_max_width: get_bounded_width(
      &mut config,
      "singleLineIfElseMaxWidth",
      heuristic_width(use_small_heuristics, 50, line_width, false),
      line_width,
      &mut diagnostics,
    ),
    single_line_let_else_max_width: get_bounded_width(
      &mut config,
      "singleLineLetElseMaxWidth",
      heuristic_width(use_small_heuristics, 50, line_width, false),
      line_width,
      &mut diagnostics,
    ),
    blank_lines_upper_bound: get_value(&mut config, "blankLinesUpperBound", 1, &mut diagnostics),
    short_array_element_width_threshold: get_value(
      &mut config,
      "shortArrayElementWidthThreshold",
      10,
      &mut diagnostics,
    ),
    trailing_semicolon: get_value(&mut config, "trailingSemicolon", true, &mut diagnostics),
    match_block_trailing_comma: get_value(&mut config, "matchBlockTrailingComma", false, &mut diagnostics),
    reorder_modules: get_value(&mut config, "reorderModules", true, &mut diagnostics),
    format_macro_bodies: get_value(&mut config, "formatMacroBodies", true, &mut diagnostics),
    trailing_comment_align_threshold: get_value(&mut config, "trailingCommentAlignThreshold", 40, &mut diagnostics),
    overflow_line_penalty: get_value(&mut config, "overflowLinePenalty", 20, &mut diagnostics),
    normalize_comment_sigil_spacing: get_value(&mut config, "normalizeCommentSigilSpacing", false, &mut diagnostics),
    // the apfmt CLI defaults to copying unsupported syntax unchanged (`--unsupported=warn`)
    allow_unsupported: get_value(&mut config, "allowUnsupported", true, &mut diagnostics),
  };

  diagnostics.extend(get_unknown_property_diagnostics(config));

  ResolveConfigurationResult {
    config: resolved_config,
    diagnostics,
  }
}

fn get_edition(config: &mut ConfigKeyMap, diagnostics: &mut Vec<ConfigurationDiagnostic>) -> Edition {
  let Some(value) = config.shift_remove("edition") else {
    return Edition::Edition2024;
  };
  let parsed = match value {
    ConfigKeyValue::String(text) => text.parse::<Edition>().map_err(|_| text),
    // accept integer editions like `2021`, matching apfmt.toml and dprint-plugin-rustfmt
    ConfigKeyValue::Number(2015) => Ok(Edition::Edition2015),
    ConfigKeyValue::Number(2018) => Ok(Edition::Edition2018),
    ConfigKeyValue::Number(2021) => Ok(Edition::Edition2021),
    ConfigKeyValue::Number(2024) => Ok(Edition::Edition2024),
    ConfigKeyValue::Number(num) => Err(num.to_string()),
    _ => {
      diagnostics.push(ConfigurationDiagnostic {
        property_name: "edition".to_string(),
        message: "Expected a string.".to_string(),
      });
      return Edition::Edition2024;
    }
  };
  match parsed {
    Ok(edition) => edition,
    Err(invalid) => {
      diagnostics.push(ConfigurationDiagnostic {
        property_name: "edition".to_string(),
        message: format!("Invalid value: {invalid}"),
      });
      Edition::Edition2024
    }
  }
}

/// Mirrors apfmt's `Heuristics::apply` so width limits scale from `lineWidth`
/// and `useSmallHeuristics` the same way as in an `apfmt.toml` or `rustfmt.toml`.
fn heuristic_width(heuristics: UseSmallHeuristics, default: u32, max_width: u32, unlimited_when_off: bool) -> u32 {
  match heuristics {
    UseSmallHeuristics::Default => {
      let ratio = if max_width > 100 {
        (max_width as f32 / 100.0 * 10.0).round() / 10.0
      } else {
        1.0
      };
      (default as f32 * ratio).round() as u32
    }
    UseSmallHeuristics::Max => max_width,
    UseSmallHeuristics::Off if unlimited_when_off => max_width,
    UseSmallHeuristics::Off => 0,
  }
}

fn get_bounded_width(
  config: &mut ConfigKeyMap,
  key: &str,
  default: u32,
  max_width: u32,
  diagnostics: &mut Vec<ConfigurationDiagnostic>,
) -> u32 {
  match get_nullable_value::<u32>(config, key, diagnostics) {
    Some(value) => value.min(max_width),
    None => default,
  }
}
