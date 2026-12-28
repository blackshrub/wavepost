// Tests what /today says in every situation: connected, failed, no news, a day with a hole, the first day. Run: node scripts/today.mjs
import assert from 'node:assert/strict';
import { answer, days, latest, legend, sums } from '../src/scripts/today.ts';

const at = (text) => Date.parse(text);
const made = (list) => ({ since: list[0]?.at, checks: list.length, connected: list.filter((one) => one.ok).length, versions: new Set(list.map((one) => one.version)).size, list });
const good = (when) => ({ at: when, ok: true, version: '2.3000.1', ms: 900 });
const two = made([good('2026-12-27T22:40Z'), good('2026-12-28T04:35Z')]);

assert.equal(answer(two, at('2026-12-28T05:23Z')).short, 'Yes, 48 minutes ago.');
assert.equal(answer(two, at('2026-12-28T07:30Z')).short, 'Yes, 2 hours ago.');
assert.equal(answer(two).short, 'Yes, on 28 December at 04:35 UTC.');
assert.equal(answer(two, at('2026-12-28T12:00Z')).state, 'unknown', 'two missed checks are no yes');
assert.match(answer(two, at('2026-12-28T12:00Z')).long, /7 hours ago, and it connected/);
assert.equal(answer(made([]), at('2026-12-28T12:00Z')).state, 'unknown');
const bad = made([...two.list, { at: '2026-12-28T07:36Z', ok: false, version: '2.3000.<b>' }]);
assert.equal(answer(bad, at('2026-12-28T08:00Z')).short, 'Not right now.');
assert.ok(![answer(bad, at('2026-12-28T08:00Z')).long, days(bad), latest(bad)].some((text) => text.includes('<b>')), 'nothing from the file becomes markup');
assert.match(sums(bad), /2 of 3 checks/);
assert.match(sums(two), /<dt>2 checks<\/dt>/);
// One row a day, the newest first, always eight cells. A failure is never hidden behind a later check in the same three hours.
assert.equal(days(bad).match(/<tr>/g).length, 2);
assert.equal(days(bad).match(/<td>/g).length, 16);
assert.ok(days(bad).indexOf('28 Dec') < days(bad).indexOf('27 Dec'));
// A day without a check keeps its row, a missed check is told apart from hours still to come.
const hole = made([good('2026-12-25T22:40Z'), good('2026-12-27T01:30Z')]);
assert.equal(days(hole, at('2026-12-27T08:00Z')).match(/<tr>/g).length, 3);
assert.equal(days(hole, at('2026-12-27T08:00Z')).match(/class="missed"/g).length, 9);
assert.equal(days(hole, at('2026-12-27T08:00Z')).match(/class="later"/g).length, 13);
assert.match(legend(days(hole, at('2026-12-27T08:00Z'))), /No check/);
assert.doesNotMatch(legend(days(two, at('2026-12-28T05:23Z'))), /Did not connect/);
assert.deepEqual([sums(made([])), days(made([]))], ['', '']);
const mixed = made([{ at: '2026-12-28T01:07Z', ok: false }, good('2026-12-28T02:28Z')]);
assert.match(days(mixed), /class="bad"/);
assert.equal(days(made(Array.from({ length: 30 }, (_, n) => good(`2026-11-${String(n + 1).padStart(2, '0')}T01:00Z`)))).match(/<tr>/g).length, 14);
console.log('what /today says in every situation is right');
