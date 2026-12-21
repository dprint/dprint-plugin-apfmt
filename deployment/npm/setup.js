// @ts-check
const fs = require("fs");
const path = require("path");
const args = process.argv.slice(2);
const rootDir = path.join(__dirname, "../..");
const wasmPath = path.join(rootDir, "target/wasm32-unknown-unknown/release/dprint_plugin_apfmt.wasm");
const targetPath = path.join(__dirname, "plugin.wasm");
fs.copyFileSync(wasmPath, targetPath);
// the license has to be distributed along with the plugin, and the plugin includes apfmt-core
fs.writeFileSync(
  path.join(__dirname, "LICENSE"),
  fs.readFileSync(path.join(rootDir, "LICENSE"), "utf8")
    + "\n---\n\napfmt (compiled into the plugin, MIT OR Apache-2.0):\n\n"
    + fs.readFileSync(path.join(rootDir, "third_party/apfmt/LICENSE-MIT"), "utf8"),
);

if (args.length > 0) {
  // update the version based on the first argument
  const packageJsonPath = path.join(__dirname, "package.json");
  const packageJsonText = fs.readFileSync(packageJsonPath, "utf8");
  const packageJson = JSON.parse(packageJsonText);
  if (args[0] === "sync-version") {
    const cargoTomlPath = path.join(rootDir, "Cargo.toml");
    const cargoTomlText = fs.readFileSync(cargoTomlPath, "utf8");
    const versionMatch = cargoTomlText.match(/^version\s*=\s*"([^"]+)"/m);
    if (!versionMatch) {
      throw new Error("Could not find version in Cargo.toml");
    }
    packageJson.version = versionMatch[1];
  } else {
    packageJson.version = args[0];
  }
  fs.writeFileSync(packageJsonPath, JSON.stringify(packageJson, undefined, 2) + "\n");
}
