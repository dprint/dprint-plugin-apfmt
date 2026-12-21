# dprint-plugin-apfmt

[![npm version](https://img.shields.io/npm/v/@dprint/apfmt.svg)](https://www.npmjs.com/package/@dprint/apfmt) [![CI](https://github.com/dprint/dprint-plugin-apfmt/workflows/CI/badge.svg)](https://github.com/dprint/dprint-plugin-apfmt/actions?query=workflow%3ACI)

Wrapper for [apfmt](https://github.com/spirali/apfmt) for use as a formatting plugin in [dprint](https://github.com/dprint/dprint). It formats Rust files (`.rs`).

## Install

[Install](https://dprint.dev/install/) and [setup](https://dprint.dev/setup/) dprint.

Then in your project's directory with a dprint.json file, run:

```shellsession
dprint add apfmt
```

Note: You do not need apfmt or Rust installed as dprint will run the formatter from the .wasm file in a sandboxed environment.

## Configuration

See the [configuration page](https://dprint.dev/plugins/apfmt/config/) for all the options. The defaults are apfmt's, so the plugin formats like the apfmt CLI does out of the box:

```jsonc
{
  "apfmt": {
    // the global lineWidth, indentWidth and newLineKind apply too
    "lineWidth": 100,
    "indentWidth": 4,
    "edition": "2024",
    "useSmallHeuristics": "default",
    "trailingSemicolon": true,
    "matchBlockTrailingComma": false,
    "reorderModules": true,
    "formatMacroBodies": true,
    "normalizeCommentSigilSpacing": false,
    "allowUnsupported": true
  },
  "plugins": [
    // ...etc...
  ]
}
```

A few differences from the apfmt CLI:

- `apfmt.toml`, `rustfmt.toml`, and `Cargo.toml` aren't read. Put options in the `"apfmt"` property above instead, and set `edition` to your crate's edition if it isn't `"2024"`.
- With `allowUnsupported` enabled (the default, matching `apfmt --unsupported=warn`), syntax apfmt doesn't format yet is copied unchanged without printing warnings. Set `"allowUnsupported": false` to fail with an error instead.
- Use dprint's `"excludes"` instead of `disable_all_formatting`.

Range formatting isn't supported, so a request to format part of a file leaves it as it is.

## JS Formatting API

- [JS Formatter](https://github.com/dprint/js-formatter) - Browser/Deno and Node
- [npm package](https://www.npmjs.com/package/@dprint/apfmt)

## Versioning

This repo automatically upgrades to the latest version of apfmt once a day. You can check which version of `apfmt-core` is being used by looking at the `apfmt-core` entry in the Cargo.toml file in this repo:

https://github.com/dprint/dprint-plugin-apfmt/blob/main/Cargo.toml

At the moment, the version of this plugin does not reflect the version of apfmt.

## Credits

- [apfmt](https://github.com/spirali/apfmt) by Ada Bohm, under the MIT or Apache-2.0 license.

## License

This project is licensed under the MIT License - see the [LICENSE](LICENSE) file for details. See [third_party](third_party) for the license of the apfmt code it includes.
