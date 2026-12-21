use std::borrow::Cow;
use std::fmt::Write;
use std::path::Path;

use dprint_core::configuration::resolve_new_line_kind;

use crate::configuration::Configuration;
use crate::configuration::Edition;

/// Error that occurred while formatting Rust text.
#[derive(Debug, thiserror::Error)]
pub enum FormatError {
  /// The text could not be parsed.
  #[error("{0}")]
  Syntax(String),
  /// The text contains syntax that apfmt cannot format yet.
  #[error("{0}")]
  Unsupported(String),
  /// apfmt reported an error.
  #[error("{0}")]
  Apfmt(String),
}

pub fn format_text(_file_path: &Path, input_text: &str, config: &Configuration) -> Result<Option<String>, FormatError> {
  let new_line = resolve_new_line_kind(input_text, config.new_line_kind);
  let apfmt_config = build_config(config, new_line);
  let formatted =
    apfmt_core::format_source_code(&apfmt_config, input_text).map_err(|err| format_error(err, input_text))?;
  let mut output = formatted.code;
  // apfmt_core returns the formatted code without a trailing line break; the CLI appends one when non-empty
  if !output.is_empty() {
    output.push_str(new_line);
  }
  if output == input_text {
    Ok(None)
  } else {
    Ok(Some(output))
  }
}

fn build_config(config: &Configuration, new_line: &str) -> apfmt_core::Config {
  apfmt_core::Config {
    max_width: config.line_width,
    tab_spaces: u32::from(config.indent_width),
    blank_lines_upper_bound: config.blank_lines_upper_bound,
    fn_call_width: config.fn_call_width,
    chain_width: config.chain_width,
    array_width: config.array_width,
    struct_lit_width: config.struct_lit_width,
    attr_fn_like_width: config.attr_fn_like_width,
    struct_variant_width: config.struct_variant_width,
    single_line_if_else_max_width: config.single_line_if_else_max_width,
    single_line_let_else_max_width: config.single_line_let_else_max_width,
    short_array_element_width_threshold: config.short_array_element_width_threshold,
    trailing_semicolon: config.trailing_semicolon,
    match_block_trailing_comma: config.match_block_trailing_comma,
    reorder_modules: config.reorder_modules,
    format_macro_bodies: config.format_macro_bodies,
    trailing_comment_align_threshold: config.trailing_comment_align_threshold,
    overflow_line_penalty: config.overflow_line_penalty,
    normalize_comment_sigil_spacing: config.normalize_comment_sigil_spacing,
    newline_style: if new_line == "\r\n" {
      apfmt_core::NewlineStyle::Windows
    } else {
      apfmt_core::NewlineStyle::Unix
    },
    edition: match config.edition {
      Edition::Edition2015 => apfmt_core::Edition::Edition2015,
      Edition::Edition2018 => apfmt_core::Edition::Edition2018,
      Edition::Edition2021 => apfmt_core::Edition::Edition2021,
      Edition::Edition2024 => apfmt_core::Edition::Edition2024,
    },
    disable_all_formatting: false,
    dump_parse_tree: false,
    dump_doc_tree: false,
    check_result: false,
    allow_unsupported: config.allow_unsupported,
  }
}

fn format_error(err: apfmt_core::Error, input_text: &str) -> FormatError {
  match err {
    apfmt_core::Error::SyntaxErrors(errors) => {
      // apfmt_core replaces \r\n with \n before parsing, so error offsets index into that text
      let normalized: Cow<'_, str> = if input_text.contains("\r\n") {
        Cow::Owned(input_text.replace("\r\n", "\n"))
      } else {
        Cow::Borrowed(input_text)
      };
      let mut message = String::new();
      for (index, error) in errors.iter().enumerate() {
        if index > 0 {
          message.push('\n');
        }
        let offset: usize = error.range().start().into();
        let (line, column) = line_and_column(&normalized, offset);
        let _ = write!(message, "Syntax error at line {line}, column {column}: {error}");
      }
      FormatError::Syntax(message)
    }
    err @ apfmt_core::Error::Unsupported(_) => FormatError::Unsupported(err.to_string()),
    err => FormatError::Apfmt(err.to_string()),
  }
}

fn line_and_column(text: &str, offset: usize) -> (usize, usize) {
  let mut offset = offset.min(text.len());
  while !text.is_char_boundary(offset) {
    offset -= 1;
  }
  let text_before = &text[..offset];
  let line_start = text_before.rfind('\n').map(|index| index + 1).unwrap_or(0);
  let line = text_before.matches('\n').count() + 1;
  let column = text_before[line_start..].chars().count() + 1;
  (line, column)
}

#[cfg(test)]
mod test {
  use super::*;

  #[test]
  fn gets_line_and_column() {
    let text = "a\nbc\n\u{e9}d";
    assert_eq!(line_and_column(text, 0), (1, 1));
    assert_eq!(line_and_column(text, 3), (2, 2));
    assert_eq!(line_and_column(text, 5), (3, 1));
    // middle of a multi-byte character and past the end
    assert_eq!(line_and_column(text, 6), (3, 1));
    assert_eq!(line_and_column(text, 100), (3, 3));
  }
}
