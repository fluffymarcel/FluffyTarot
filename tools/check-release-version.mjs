import { readFileSync } from 'node:fs';

const readJson = (name) => JSON.parse(readFileSync(new URL(name, import.meta.url), 'utf8'));
const version = readJson('../package.json').version;
const tauriVersion = readJson('../src-tauri/tauri.conf.json').version;
const requested = process.env.REQUESTED_VERSION?.replace(/^v/, '');
if (!requested || requested !== version || tauriVersion !== version) {
  throw new Error(`Expected matching release, package and Tauri versions. Got ${requested}, ${version}, ${tauriVersion}.`);
}
