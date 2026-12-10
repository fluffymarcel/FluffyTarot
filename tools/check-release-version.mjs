import { readFileSync } from 'node:fs';

const readText = (name) => readFileSync(new URL(name, import.meta.url), 'utf8');
const readJson = (name) => JSON.parse(readText(name));
const versionIn = (text) => /^version\s*=\s*"([^"]+)"\s*$/m.exec(text)?.[1];
const version = readJson('../package.json').version;
const tauriVersion = readJson('../src-tauri/tauri.conf.json').version;
const portable = readJson('../src-tauri/tauri.windows-portable.conf.json');
const cargoVersion = versionIn(readText('../src-tauri/Cargo.toml').split(/^\[/m)[1] ?? '');
const lockPackage = readText('../src-tauri/Cargo.lock').split(/^\[\[package\]\]/m)
  .find((section) => /^name = "furry-arcana"\s*$/m.test(section));
const lockVersion = versionIn(lockPackage ?? '');
const requested = process.env.REQUESTED_VERSION?.replace(/^v/, '');
const versions = [version, tauriVersion, portable.version ?? tauriVersion, cargoVersion, lockVersion];
if (!requested || versions.some((candidate) => candidate !== requested)) {
  throw new Error(`Release ${requested} must match package.json, Tauri, Portable, Cargo.toml and Cargo.lock. Found ${versions.join(', ')}.`);
}
