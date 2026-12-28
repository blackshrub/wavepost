// @ts-expect-error The site has no types of Node, and this is its only use.
import { execFileSync } from 'node:child_process';

/** The day each file last changed, as git knows it. Google only trusts a day that is true. */
const days = new Map<string, string>();
let one = '';
for (const line of execFileSync('git', ['log', '--format=@%cs', '--name-only', '--', 'docs', 'site'], { cwd: '..', encoding: 'utf8', maxBuffer: 1 << 28 }).split('\n')) {
  if (line[0] === '@') one = line.slice(1);
  else if (line && !days.has(line)) days.set(line, one);
}
/** The last day of everything that begins with one of these paths. */
export const day = (...paths: string[]) => [...days].filter(([file]) => paths.some((path) => file.startsWith(path))).reduce((last, [, on]) => (on > last ? on : last), '');
