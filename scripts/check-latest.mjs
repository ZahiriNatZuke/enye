// Checks latest.json as the settings window does: node scripts/check-latest.mjs <latest.json> <version> <sha256 of the zip>
import { createPublicKey, verify } from 'node:crypto';
import fs from 'node:fs';

const [file, version, sha256] = process.argv.slice(2);
const latest = JSON.parse(fs.readFileSync(file, 'utf8'));
const point = Buffer.from(fs.readFileSync(new URL('../crates/settings/release-key.pub', import.meta.url), 'utf8').trim(), 'hex');
const jwk = { kty: 'EC', crv: 'P-256', x: point.subarray(0, 32).toString('base64url'), y: point.subarray(32).toString('base64url') };
const key = { key: createPublicKey({ key: jwk, format: 'jwk' }), dsaEncoding: 'ieee-p1363' };
const good = latest.version === version && latest.sha256 === sha256
  && verify('sha256', Buffer.from(`enye ${version} ${sha256}\n`), key, Buffer.from(latest.signature, 'hex'));
console.log(good ? `latest.json is good for ${version}` : 'latest.json is not good: wrong version, file or key');
process.exit(good ? 0 : 1);
