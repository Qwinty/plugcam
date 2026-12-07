import { readFileSync } from 'node:fs';

const packagePath = 'package.json';
const tauriPath = 'src-tauri/tauri.conf.json';
const cargoPath = 'src-tauri/Cargo.toml';
const read = path => readFileSync(path, 'utf8');

try {
  const packageJson = read(packagePath);
  if (!packageJson.includes('\r\n') || /[\r\n]/u.test(packageJson.replaceAll('\r\n', ''))) {
    throw new Error(`${packagePath} must use CRLF line endings`);
  }

  // Read the explicit version from [package], excluding dependency and workspace tables.
  const packageTable = read(cargoPath).split(/(?=^[ \t]*\[)/mu)
    .find(table => /^[ \t]*\[package\][ \t]*(?:#[^\r\n]*)?\r?\n/u.test(table));
  const cargoVersion = packageTable?.match(/^[ \t]*version[ \t]*=[ \t]*(?:"([^"\r\n]+)"|'([^'\r\n]+)')[ \t]*(?:#[^\r\n]*)?$/mu);
  const versions = {
    [packagePath]: JSON.parse(packageJson).version,
    [tauriPath]: JSON.parse(read(tauriPath)).version,
    [cargoPath]: cargoVersion?.[1] ?? cargoVersion?.[2],
  };
  if (Object.values(versions).some(version => typeof version !== 'string' || version.length === 0)
      || new Set(Object.values(versions)).size !== 1) {
    throw new Error(`expected the same explicit version in all manifests (${Object.entries(versions)
      .map(([path, version]) => `${path}=${version ?? 'missing'}`).join(', ')})`);
  }

  console.log(`version:check pass (${versions[packagePath]}, package.json CRLF)`);
} catch (error) {
  console.error(`version:check: ${error.message}`);
  process.exitCode = 1;
}
