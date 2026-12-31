// Writes the licenses of everything shipped inside the application.
import { execFileSync } from "node:child_process";
import { existsSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";

const TARGET = "x86_64-pc-windows-msvc";
const cargo = (...args) => execFileSync("cargo", args, { encoding: "utf8", maxBuffer: 1 << 28 });

/** Only what ends in the Windows programs: no build tools, no tests. */
const used = new Set(
  cargo("tree", "--workspace", "--locked", "--target", TARGET, "-e", "normal", "--prefix", "none", "--format", "{p}")
    .split(/\r?\n/).map((line) => line.split(" ").slice(0, 2).join(" ").replace(" v", " ")),
);
const { packages } = JSON.parse(cargo("metadata", "--format-version", "1", "--locked", "--filter-platform", TARGET));
const found = packages
  .filter(({ name, version, source }) => source && used.has(`${name} ${version}`))
  .map(({ name, version, license, manifest_path }) => ({ name, version, license, folder: dirname(manifest_path) }));

const lock = JSON.parse(readFileSync("package-lock.json", "utf8"));
for (const [path, { version, license, dev }] of Object.entries(lock.packages)) {
  if (path && !dev) found.push({ name: path.replace(/^.*node_modules\//, ""), version, license, folder: path });
}
// Tailwind writes its base styles into the final CSS, although it is a build tool.
const tailwind = lock.packages["node_modules/tailwindcss"];
found.push({ name: "tailwindcss", version: tailwind.version, license: tailwind.license, folder: "node_modules/tailwindcss" });

const groups = new Map();
const without = [];
for (const item of found.sort((a, b) => a.name.localeCompare(b.name, "en"))) {
  const files = existsSync(item.folder) ? readdirSync(item.folder, { withFileTypes: true })
    .filter((file) => file.isFile() && /^(licen[cs]e|copying|notice|copyright)/i.test(file.name)).map(({ name }) => name).sort() : [];
  const label = `${item.name} ${item.version} (${item.license ?? "licença não declarada"})`;
  if (files.length === 0) without.push(label);
  for (const file of files) {
    const text = readFileSync(join(item.folder, file), "utf8").replace(/\r\n?/g, "\n").trim();
    groups.set(text, [...(groups.get(text) ?? []), label]);
  }
}

const line = "=".repeat(78);
const parts = [
  "Licenças das bibliotecas incluídas no Fresta Intelligence\n\nWSL, Ubuntu, Docker Desktop, Ollama e Strix não estão incluídos: são baixados\ndos sites oficiais, cada um com a própria licença.\n\nNenhuma biblioteca foi modificada. O código-fonte de cada uma, incluindo as que\nusam a licença MPL-2.0, está em https://crates.io e https://www.npmjs.com, pelo\nnome e versão indicados aqui.",
  ...[...groups].map(([text, names]) => `${[...new Set(names)].join("\n")}\n\n${text}`),
  `Bibliotecas que declaram a licença, mas não trazem o texto dela no pacote:\n\n${without.join("\n")}`,
];
writeFileSync("src-tauri/LICENCAS-DE-TERCEIROS.txt", `${parts.join(`\n\n${line}\n\n`)}\n`);
console.log(`${found.length} libraries, ${groups.size} texts, ${without.length} without a text:`, without.join("; "));
