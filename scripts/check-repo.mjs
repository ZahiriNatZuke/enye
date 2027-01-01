// Repository rules, with no dependencies. Run by CI and before every release:
//   node scripts/check-repo.mjs [--tag vX.Y.Z] [--private <file with one private term per line>]
// It checks: exact crate versions, one version everywhere, actions pinned by commit, no user paths
// or e-mail addresses, and the same interface texts in Spanish and English.
import { execFileSync } from 'node:child_process';
import fs from 'node:fs';
import path from 'node:path';

const root = path.resolve(path.dirname(new URL(import.meta.url).pathname.replace(/^\/([A-Za-z]:)/, '$1')), '..');
const args = process.argv.slice(2);
const option = name => (args.includes(name) ? args[args.indexOf(name) + 1] : undefined);
const errors = [];
const fail = message => errors.push(message);
const read = file => fs.readFileSync(path.join(root, file), 'utf8');

const files = execFileSync('git', ['ls-files', '--cached', '--others', '--exclude-standard', '-z'], { cwd: root, encoding: 'utf8' })
  .split('\0')
  .filter(Boolean)
  .filter(file => fs.existsSync(path.join(root, file)));
const BINARY = /\.(png|ico|jpg|jpeg|gif|webp|zip|exe)$/i;
const textFiles = files.filter(file => !BINARY.test(file));

// 1. Exact versions: every version requirement in a manifest starts with "=".
for (const file of files.filter(f => /(^|\/)Cargo\.toml$/.test(f))) {
  let section = '';
  for (const [index, line] of read(file).split(/\r?\n/).entries()) {
    const header = line.match(/^\[(.+)\]$/);
    if (header) section = header[1];
    if (!/dependencies/.test(section)) continue;
    const version = line.match(/^\s*[\w-]+\s*=\s*"([^"]+)"/) || line.match(/\bversion\s*=\s*"([^"]+)"/);
    if (version && !/^=\d+\.\d+\.\d+/.test(version[1])) fail(`${file}:${index + 1} version "${version[1]}" is not exact (use "=x.y.z")`);
  }
}

// 2. One version everywhere.
const version = (read('Cargo.toml').match(/\[workspace\.package\][^[]*?\bversion\s*=\s*"(\d+\.\d+\.\d+)"/s) || [])[1];
if (!version) fail('Cargo.toml: no [workspace.package] version');
else {
  const [major, minor, patch] = version.split('.');
  const expect = (file, pattern, what) => {
    if (!pattern.test(read(file))) fail(`${file}: ${what} does not match version ${version}`);
  };
  expect('crates/settings/tauri.conf.json', new RegExp(`"version":\\s*"${version}"`), 'version');
  expect('crates/agent/enye.rc', new RegExp(`FILEVERSION ${major},${minor},${patch},0`), 'FILEVERSION');
  expect('crates/agent/enye.rc', new RegExp(`PRODUCTVERSION ${major},${minor},${patch},0`), 'PRODUCTVERSION');
  expect('crates/agent/enye.rc', new RegExp(`"FileVersion", "${version}"`), 'FileVersion string');
  expect('crates/agent/enye.rc', new RegExp(`"ProductVersion", "${version}"`), 'ProductVersion string');
  expect('crates/agent/enye.manifest', new RegExp(`version="${version}\\.0"`), 'assembly version');
  expect('CHANGELOG.md', new RegExp(`^## \\[${version.replaceAll('.', '\\.')}\\]`, 'm'), 'changelog entry');
  const tag = option('--tag');
  if (tag !== undefined && tag !== `v${version}`) fail(`tag ${tag} does not match version ${version}`);
}

// 3. Actions pinned by full commit.
for (const file of files.filter(f => /^\.github\/workflows\/.+\.ya?ml$/.test(f))) {
  for (const [index, line] of read(file).split(/\r?\n/).entries()) {
    const uses = line.match(/^\s*(?:-\s*)?uses:\s*(\S+)/);
    if (uses && !/@[0-9a-f]{40}$/.test(uses[1])) fail(`${file}:${index + 1} action ${uses[1]} is not pinned by commit`);
  }
}

// 4. No user paths or e-mail addresses.
const USER_PATH = /[A-Za-z]:[\\/]+Users[\\/]+(?!Public\b|runneradmin\b|<|%|\$|\{|\*|\.\.\.)[A-Za-z0-9._-]+/;
const UNIX_HOME = /\/(?:home|Users)\/(?!runner\b)[a-z][a-z0-9._-]+\//;
const EMAIL = /[A-Za-z0-9._%+-]+@[A-Za-z0-9-]+(?:\.[A-Za-z0-9-]+)*\.[A-Za-z]{2,}/g;
const ALLOWED_EMAIL = /@(users\.noreply\.github\.com|example\.(com|org))$/i;
for (const file of textFiles) {
  for (const [index, line] of read(file).split(/\r?\n/).entries()) {
    if (USER_PATH.test(line) || UNIX_HOME.test(line)) fail(`${file}:${index + 1} contains a user path`);
    for (const address of line.match(EMAIL) || []) {
      if (!ALLOWED_EMAIL.test(address)) fail(`${file}:${index + 1} contains an e-mail address`);
    }
  }
}

// 5. Same interface texts in both languages.
const TEXTS = new Function(`${read('crates/settings/ui/i18n.js')}; return TEXTS;`)();
const flatten = (object, prefix = '') =>
  Object.entries(object).flatMap(([key, value]) =>
    value && typeof value === 'object' ? flatten(value, `${prefix}${key}.`) : [`${prefix}${key}`]);
const [es, en] = [new Set(flatten(TEXTS.es)), new Set(flatten(TEXTS.en))];
for (const key of es) if (!en.has(key)) fail(`i18n: "${key}" is missing in English`);
for (const key of en) if (!es.has(key)) fail(`i18n: "${key}" is missing in Spanish`);

// 6. Optional: private terms kept outside the repository.
const privateFile = option('--private');
if (privateFile) {
  const terms = fs.readFileSync(privateFile, 'utf8').split(/\r?\n/).map(t => t.trim().toLowerCase()).filter(Boolean);
  for (const file of textFiles) {
    const text = read(file).toLowerCase();
    for (const term of terms) if (text.includes(term)) fail(`${file} contains a private term (#${terms.indexOf(term) + 1} of the list)`);
  }
}

if (errors.length) {
  console.error(errors.map(e => `error: ${e}`).join('\n'));
  console.error(`\n${errors.length} problem(s)`);
  process.exit(1);
}
console.log(`repository rules ok (${files.length} files, version ${version})`);
