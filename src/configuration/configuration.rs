use dprint_core::configuration::NewLineKind;
use dprint_core::configuration::ParseConfigurationError;
use serde::Deserialize;
use serde::Serialize;

/// Resolved configuration.
#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Configuration {
  /// The maximum width of each line (apfmt's `max_width`).
  pub line_width: u32,
  /// The number of spaces per indentation level (apfmt's `tab_spaces`).
  pub indent_width: u8,
  /// The kind of newline to use (apfmt's `newline_style`).
  pub new_line_kind: NewLineKind,
  /// The Rust edition to parse.
  pub edition: Edition,
  /// How the small-construct width limits are derived from `lineWidth`.
  pub use_small_heuristics: UseSmallHeuristics,
  /// Maximum width of call arguments on a single line.
  pub fn_call_width: u32,
  /// Maximum width of the arguments of a function-like attribute on a single line.
  pub attr_fn_like_width: u32,
  /// Maximum width of the fields of a struct literal or pattern on a single line.
  pub struct_lit_width: u32,
  /// Maximum width of the fields of an enum struct variant on a single line.
  pub struct_variant_width: u32,
  /// Maximum width of array elements on a single line.
  pub array_width: u32,
  /// Maximum width of a chain of fields and method calls on a single line.
  pub chain_width: u32,
  /// Maximum width of a single-line `if ... { ... } else { ... }`.
  pub single_line_if_else_max_width: u32,
  /// Maximum width of a single-line `let ... else { ... };`; `0` always breaks it.
  pub single_line_let_else_max_width: u32,
  /// Maximum number of consecutive blank lines.
  pub blank_lines_upper_bound: u32,
  /// Maximum width of simple call arguments and array elements filled on lines instead of one per line; `0` disables filling.
  pub short_array_element_width_threshold: u32,
  /// Whether to put `;` after a `return`, `break`, or `continue` ending a block.
  pub trailing_semicolon: bool,
  /// Whether to put `,` after a match arm whose body is a block.
  pub match_block_trailing_comma: bool,
  /// Whether to sort groups of `mod name;`.
  pub reorder_modules: bool,
  /// Whether to format the bodies of `macro_rules!`.
  pub format_macro_bodies: bool,
  /// Column gap above which the widest list items stop aligning their trailing comments; `0` disables alignment.
  pub trailing_comment_align_threshold: u32,
  /// Cost of a line exceeding `lineWidth`, in columns of overflow.
  pub overflow_line_penalty: u32,
  /// Whether to put a space after the opening of a comment (`//a` -> `// a`, `/*a*/` -> `/* a */`).
  pub normalize_comment_sigil_spacing: bool,
  /// Whether to copy syntax apfmt cannot format yet unchanged instead of failing with an error.
  pub allow_unsupported: bool,
}

macro_rules! generate_str_to_from {
  ($enum_name:ident, $([$member_name:ident, $string_value:expr]),* ) => {
    impl std::str::FromStr for $enum_name {
      type Err = ParseConfigurationError;

      fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
          $($string_value => Ok(Self::$member_name)),*,
          _ => Err(ParseConfigurationError(String::from(s))),
        }
      }
    }

    impl std::fmt::Display for $enum_name {
      fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
          $(Self::$member_name => f.write_str($string_value)),*,
        }
      }
    }
  };
}

/// The Rust edition to parse.
#[derive(Clone, PartialEq, Eq, Copy, Debug, Serialize, Deserialize)]
pub enum Edition {
  #[serde(rename = "2015")]
  Edition2015,
  #[serde(rename = "2018")]
  Edition2018,
  #[serde(rename = "2021")]
  Edition2021,
  #[serde(rename = "2024")]
  Edition2024,
}

generate_str_to_from![
  Edition,
  [Edition2015, "2015"],
  [Edition2018, "2018"],
  [Edition2021, "2021"],
  [Edition2024, "2024"]
];

/// How the small-construct width limits are derived from `lineWidth`.
#[derive(Clone, PartialEq, Eq, Copy, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum UseSmallHeuristics {
  Default,
  Max,
  Off,
}

generate_str_to_from![UseSmallHeuristics, [Default, "default"], [Max, "max"], [Off, "off"]];
