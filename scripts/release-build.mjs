// Builds the installers without the paths of this computer inside (D-108). Rust stores the source
// path of every possible panic in the executable, and by default that includes the user's folder.
// Usage: npm run release [-- <arguments for `tauri build`>]
import { spawnSync } from "node:child_process";
import { existsSync, readFileSync, statSync } from "node:fs";
import { homedir, hostname } from "node:os";
import { join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const root = resolve(fileURLToPath(import.meta.url), "../..");
const home = homedir();
const cargoHome = process.env.CARGO_HOME ?? join(home, ".cargo");
const rustupHome = process.env.RUSTUP_HOME ?? join(home, ".rustup");

// When several prefixes match, rustc applies the last one: from the general to the specific.
const remaps = [
  [home, "~"],
  [rustupHome, "rustup"],
  [cargoHome, "cargo"],
  [root, "agendo"],
];
const flags = remaps.flatMap(([from, to]) => [
  "--remap-path-prefix",
  `${from}=${to}`,
]);

const started = Date.now();
const build = spawnSync(
  process.execPath,
  [
    join(root, "node_modules/@tauri-apps/cli/tauri.js"),
    "build",
    ...process.argv.slice(2),
  ],
  {
    cwd: root,
    stdio: "inherit",
    // The encoded form is the only one that admits paths with spaces.
    env: { ...process.env, CARGO_ENCODED_RUSTFLAGS: flags.join("\x1f") },
  },
);
if (build.status !== 0) process.exit(build.status ?? 1);

const exe = join(root, "src-tauri/target/release/agendo.exe");
if (!existsSync(exe)) {
  console.error(`No existe ${exe}: no se puede comprobar.`);
  process.exit(1);
}
if (statSync(exe).mtimeMs < started) {
  console.log("El ejecutable ya estaba al día; se comprueba el que hay.");
}

// Both encodings Windows programs use; without zeros UTF-16 text reads as plain text.
const bytes = readFileSync(exe);
const texts = [bytes, bytes.filter((byte) => byte !== 0)].map((data) =>
  data.toString("latin1").toLowerCase().replaceAll("\\", "/"),
);
const forbidden = [home, cargoHome, rustupHome, root, hostname(), "c:/users/"];
const leaks = forbidden.filter((value) => {
  const wanted = value.toLowerCase().replaceAll("\\", "/");
  return texts.some((text) => text.includes(wanted));
});
if (leaks.length > 0) {
  console.error(
    `NO PUBLICAR: el ejecutable contiene datos de este equipo:\n  ${leaks.join("\n  ")}`,
  );
  process.exit(1);
}
console.log("OK: el ejecutable no contiene rutas ni el nombre de este equipo.");
