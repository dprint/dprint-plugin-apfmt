# @dprint/apfmt

npm distribution of [dprint-plugin-apfmt](https://github.com/dprint/dprint-plugin-apfmt) which is a wrapper plugin for [apfmt](https://github.com/spirali/apfmt).

Use this with [@dprint/formatter](https://github.com/dprint/js-formatter) or just use @dprint/formatter and download the [dprint-plugin-apfmt Wasm file](https://github.com/dprint/dprint-plugin-apfmt/releases).

## Example

```ts
import { getBuffer } from "@dprint/apfmt";
import { createFromBuffer } from "@dprint/formatter";

const formatter = createFromBuffer(getBuffer());

console.log(formatter.formatText({
  filePath: "main.rs",
  fileText: "fn main(){println!(\"hello\")}",
}));
```
