// Independent checks of the post-R5 report and its complete keyed review.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';

const read = (name) => readFileSync(new URL(`../../${name}`, import.meta.url), 'utf8');
const report = read('docs/sverif/report.md');
const followups = read('docs/sverif/followups.md');
const review = read('docs/sverif/recheck_bounds.md');
const inventory = read('docs/sverif/assertion_bounds.tsv');
const kinds = new Set(['property', 'root residual', 'truncation']);
const keys = inventory.split('\n').filter((line) => !line.startsWith('#'))
  .map((line) => line.split('\t')).filter((row) => kinds.has(row[3]))
  .map(([file, fn, ordinal]) => `${file.slice(6, -3)}:${fn}:${ordinal}`);
const reviewed = [...review.matchAll(/^\| ([a-z_]+:[a-z_]+:\d+) \|/gm)]
  .map((match) => match[1]);
assert.equal(keys.length, 67);
assert.equal(new Set(reviewed).size, reviewed.length, 'duplicate keyed review');
assert.deepEqual([...reviewed].sort(), [...keys].sort(), 'missing or extra review');
const open = [...report.matchAll(/\*\*(F\d+(?:-[A-Z]\d*)?) — (?:OPEN|LIMIT) ([A-F])/g)];
assert.equal(open.length, 4);
for (const [, id] of open) assert.ok(followups.includes(`## ${id}`), id);
const lowestGrade = (grades) => grades.sort().at(-1) ?? 'A';
assert.equal(lowestGrade([]), 'A');
assert.equal(lowestGrade(['A', 'C', 'B']), 'C');
const grade = lowestGrade(open.map((match) => match[2]));
const final = report.trimEnd().split('\n').at(-1);
assert.equal(final, `SVERIF: ${grade} 2027-01-01 99044dbb77ddc50f3c4baef4a79eb87df3224c98`);
for (const version of ['mpmath 1.3.0', 'numpy 2.3.5', 'scipy 1.16.3']) {
  assert.ok(report.includes(version), version);
}
assert.ok(report.includes('342 rows independently reproduced'));
assert.ok(report.includes('0.17299999296665192'));
assert.ok(report.includes('0.4999000132083893'));
assert.ok(report.includes('recheck_bounds.md'));
assert.ok(report.includes('OPEN B, D7.3'));
assert.ok(report.includes('GATE GREEN'));
console.log(`R5 report: ${grade}; 67 keyed recalculations; 4 open findings/limits; versions and exclusions explicit`);
