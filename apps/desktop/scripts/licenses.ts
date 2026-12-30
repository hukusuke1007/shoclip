// 使っているライブラリの名前とライセンスの本文を集め、設定の「アプリについて」に出す一覧を作る。
// 実行: pnpm --filter desktop libraries（`--check` を付けると、今の依存と合っているかだけを調べる）
import { execFileSync } from "node:child_process";
import { readdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import process from "node:process";
import { fileURLToPath } from "node:url";

interface Library {
  name: string;
  version: string;
  license: string;
  url: string | null;
}

interface Found extends Library {
  authors: string[];
  texts: string[];
}

interface CargoPackage {
  id: string;
  name: string;
  version: string;
  license: string | null;
  repository: string | null;
  authors: string[];
  source: string | null;
  manifest_path: string;
}

interface CargoNode {
  id: string;
  deps: { pkg: string; dep_kinds: { kind: string | null }[] }[];
}

/** 配布する OS。どれか1つでも使っていれば載せる */
const TARGETS = [
  "aarch64-apple-darwin",
  "x86_64-apple-darwin",
  "aarch64-unknown-linux-gnu",
  "x86_64-unknown-linux-gnu",
];
const APPS = new Set(["shoclip"]);
const MIT = "Permission is hereby granted, free of charge";

const desktop = fileURLToPath(new URL("../", import.meta.url));
const output = join(desktop, "src/settings/licenses.json");

const run = (command: string, args: string[]) =>
  JSON.parse(
    execFileSync(command, args, {
      cwd: desktop,
      encoding: "utf8",
      maxBuffer: 1 << 28,
      stdio: ["ignore", "pipe", "ignore"],
    }),
  );

const mitOf = (holder: string) => `MIT License

Copyright (c) ${holder}

${MIT}, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.`;

/** 配られているフォルダにある、ライセンスの本文。どれかを選べるライブラリでは、MIT だけにする。 */
function textsIn(folder: string, license: string): string[] {
  const names = readdirSync(folder, { withFileTypes: true })
    .filter((entry) => entry.isFile())
    .map((entry) => entry.name)
    .filter((name) => /^(licen[cs]e|copying|notice|copyright|unlicense)/i.test(name))
    .filter((name) => !name.endsWith(".spdx"))
    .toSorted();
  const texts = names.map((name) =>
    readFileSync(join(folder, name), "utf8").replaceAll("\r\n", "\n").trim(),
  );
  const isChoice = / OR |\//.test(license) && !license.includes(" AND ");
  const mit = texts.filter((text) => text.replaceAll(/\s+/g, " ").includes(MIT));
  return isChoice && mit.length > 0 ? mit : texts;
}

function fromCargo(): Found[] {
  const found = new Map<string, Found>();
  for (const target of TARGETS) {
    const args = ["metadata", "--format-version", "1", "--locked", "--filter-platform", target];
    const { packages, resolve }: { packages: CargoPackage[]; resolve: { nodes: CargoNode[] } } =
      run("cargo", args);
    const nodes = new Map(resolve.nodes.map((node) => [node.id, node]));
    const waiting = packages.filter((one) => APPS.has(one.name)).map((one) => one.id);
    const used = new Set<string>();
    for (let id = waiting.pop(); id !== undefined; id = waiting.pop()) {
      if (used.has(id)) continue;
      used.add(id);
      // ビルドとテストだけに使うものは、配るものに入らない。
      const deps = nodes.get(id)!.deps.filter((dep) => dep.dep_kinds.some((one) => !one.kind));
      waiting.push(...deps.map((dep) => dep.pkg));
    }
    for (const one of packages) {
      if (one.source === null || !used.has(one.id) || found.has(one.id)) continue;
      const license = one.license ?? "";
      const { name, version, repository: url, authors } = one;
      const texts = textsIn(dirname(one.manifest_path), license);
      found.set(one.id, { name, version, license, url, authors, texts });
    }
  }
  return [...found.values()];
}

function fromPnpm(): Found[] {
  const listed: Record<string, { name: string; paths: string[] }[]> = run("pnpm", [
    "licenses",
    "list",
    "--prod",
    "--json",
  ]);
  return Object.entries(listed).flatMap(([license, libraries]) =>
    libraries.flatMap(({ name, paths }) =>
      paths.map((path) => {
        const { version, repository }: { version: string; repository?: string | { url: string } } =
          JSON.parse(readFileSync(join(path, "package.json"), "utf8"));
        const url = typeof repository === "string" ? repository : (repository?.url ?? null);
        return { name, version, license, url, authors: [], texts: textsIn(path, license) };
      }),
    ),
  );
}

/** 本文が入っていないものは、同じ開発元の同じライセンスか、決まった文面で補う。 */
function textsOf(one: Found, all: Found[]): string[] {
  if (one.texts.length > 0) return one.texts;
  // MPL-2.0 の本文には著作権者の名前が入らないので、どこのものでも同じ。
  const siblings = all.filter((other) => other === one || (one.url && other.url === one.url));
  const same = (one.license === "MPL-2.0" ? all : siblings).find(
    (other) => other.texts.length > 0 && other.license === one.license,
  );
  if (same) return same.texts;
  if (/\bMIT\b/.test(one.license)) {
    const authors = siblings
      .flatMap((other) => other.authors)
      .map((author) => author.replace(/\s*<.*>/, ""));
    return [mitOf([...new Set(authors)].join(", ") || `The ${one.name} authors`)];
  }
  throw new Error(`${one.name} ${one.version}（${one.license}）のライセンスの本文がない`);
}

const cleanUrl = (url: string | null) =>
  url &&
  url
    .replace(/^git\+/, "")
    .replace(/\.git$/, "")
    .replace(/\/$/, "");

const rust: Found = {
  name: "Rust standard library",
  version: "",
  license: "MIT OR Apache-2.0",
  url: "https://github.com/rust-lang/rust",
  authors: ["The Rust Project Contributors"],
  texts: [],
};
const all = [rust, ...fromCargo(), ...fromPnpm()];
const texts: string[] = [];
const libraries = all
  .map((one) => {
    const { name, version, license, url } = one;
    const indexes = textsOf(one, all).map((text) => {
      if (!texts.includes(text)) texts.push(text);
      return texts.indexOf(text);
    });
    return { name, version, license, url: cleanUrl(url), texts: indexes };
  })
  .toSorted(
    (a, b) => a.name.localeCompare(b.name, "en") || a.version.localeCompare(b.version, "en"),
  );

const json = `${JSON.stringify({ libraries, texts }, null, 1)}\n`;
if (process.argv.includes("--check")) {
  if (readFileSync(output, "utf8") !== json) {
    console.error(
      "ライブラリの一覧が古くなっています。pnpm --filter desktop libraries で作り直してください。",
    );
    process.exit(1);
  }
} else {
  writeFileSync(output, json);
  console.log(`${libraries.length} 件、本文 ${texts.length} 種類`);
}
