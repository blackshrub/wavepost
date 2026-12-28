// Plays a recording: 40 messages, and a server that is killed on the way. The times are the measured ones.
import run from '../parts/trip.json';
import { height, place } from './wave';

const trip = document.getElementById('trip')!;
const canvas = trip.querySelector('canvas')!;
const pen = canvas.getContext('2d')!;
const names = trip.querySelectorAll<HTMLElement>('.state');
const again = document.getElementById('trip-play') as HTMLButtonElement;
const [clock, said] = [document.getElementById('trip-clock')!, document.getElementById('trip-said')!];
const calm = matchMedia('(prefers-reduced-motion: reduce)');
const END = Math.max(...run.rows.map((row) => row[4]));
const RIDE = 460;

const count = (now: number, state: number) => run.rows.filter((row) => row[state] <= now).length;
const smooth = (t: number) => t * t * (3 - 2 * t);
/** How far a message is, from 0 at the left edge to 1. It rides to the next state and lands at the time it was recorded. */
function where(row: number[], now: number): number {
  let state = row.findLastIndex((at) => at <= now);
  const next = row[state + 1];
  const from = state < 0 ? -0.1 : place(state);
  if (next === undefined) return from;
  const begins = Math.max(next - RIDE, state < 0 ? -RIDE : row[state]);
  return now <= begins ? from : from + (place(state + 1) - from) * smooth((now - begins) / (next - begins));
}

function words(now: number): string {
  if (now >= END) return 'We killed the server on the way. All 40 were read, none got lost, none went out twice.';
  if (now >= run.up) return `The server is back. ${count(now, 4)} of 40 read, and the rest goes on by itself.`;
  if (now >= run.down) return `We kill the server. ${40 - count(run.down, 4)} messages are still on their way.`;
  if (!count(now, 0)) return 'An app is about to send 40 messages.';
  return count(now, 4) ? `${count(now, 4)} of 40 read.` : `${count(now, 0)} messages on disk, on their way.`;
}

let [wide, high, ink, paper, sea] = [0, 0, '', '', ''];
function measure() {
  const [box, scale] = [trip.getBoundingClientRect(), Math.min(devicePixelRatio, 2)];
  [wide, high] = [box.width, box.height];
  [canvas.width, canvas.height] = [Math.round(wide * scale), Math.round(high * scale)];
  pen.setTransform(scale, 0, 0, scale, 0, 0);
  // Read from things that are drawn: a variable would come back as written, and a canvas cannot read light-dark().
  const look = (part: string) => getComputedStyle(trip.querySelector(part)!);
  [ink, paper, sea] = [look('.line').stroke, look('canvas').color, look('.sea').fill];
}

function draw(now: number, swell: number) {
  const dead = now >= run.down && now < run.up;
  const y = (at: number) => height(at, swell) * high;
  pen.clearRect(0, 0, wide, high);
  const wave = new Path2D();
  for (let i = 0; i <= 120; i++) wave.lineTo((i / 120) * wide, y(i / 120));
  const water = new Path2D(wave);
  water.lineTo(wide, high);
  water.lineTo(0, high);
  pen.fillStyle = sea;
  pen.fill(water);
  pen.strokeStyle = pen.fillStyle = ink;
  pen.lineWidth = wide > 700 ? 7 : 5;
  pen.lineCap = 'round';
  // A dead server draws no line, only where it was.
  pen.setLineDash(dead ? [1, 15] : []);
  pen.stroke(wave);
  pen.setLineDash([]);
  const big = wide > 700 ? 9 : 7;
  for (let state = 0; state < 5; state++) {
    pen.beginPath();
    pen.arc(place(state) * wide, y(place(state)), big, 0, 7);
    pen.fillStyle = paper;
    pen.fill();
    pen.lineWidth = big * 0.6;
    pen.stroke();
    // The name stands where the calm water has it, and goes up and down with its stop.
    names[state].style.translate = `0 ${(y(place(state)) - height(place(state)) * high).toFixed(1)}px`;
  }
  // Ten in a row and four rows, so that anybody can count them.
  const gap = Math.min(15, wide / 5 / 10.6);
  pen.fillStyle = ink;
  run.rows.forEach((row, n) => {
    const at = where(row, now);
    const x = at * wide + ((n % 10) - 4.5) * gap;
    const over = y(Math.min(1, Math.max(0, at))) - big * 2.4 - Math.floor(n / 10) * gap;
    pen.beginPath();
    pen.arc(x, over, gap * 0.36, 0, 7);
    pen.fill();
  });
}

let [turn, now, swell] = [0, END, 1];
function show() {
  draw(now, swell);
  clock.textContent = `${(Math.max(0, Math.min(now, END)) / 1000).toFixed(1)} s`;
  const text = words(now);
  if (said.textContent !== text) said.textContent = text;
  trip.dataset.server = now >= run.down && now < run.up ? 'dead' : 'alive';
}

function play() {
  const mine = ++turn;
  again.textContent = 'Skip to the end';
  let [last, beat] = [performance.now(), 0];
  now = -RIDE;
  const step = (time: number) => {
    if (mine !== turn) return;
    const passed = Math.min(time - last, 50);
    last = time;
    now += passed;
    // The water stands still with the server, and comes to rest after the last message.
    if (now < run.down || now >= run.up) beat += passed;
    const rest = now > END ? Math.max(0, 1 - (now - END) / 900) : 1;
    swell = 1 - 0.55 * rest * Math.sin(beat / 420) ** 2;
    show();
    if (now < END + 900) requestAnimationFrame(step);
    else stop();
  };
  requestAnimationFrame(step);
}

function stop() {
  turn++;
  [now, swell] = [END, 1];
  again.textContent = 'Play it again';
  show();
}

again.onclick = () => (again.textContent === 'Skip to the end' ? stop() : play());
measure();
show();
trip.classList.add('drawn');
new ResizeObserver(() => {
  measure();
  show();
}).observe(trip);
for (const change of [matchMedia('(prefers-color-scheme: dark)'), matchMedia('(forced-colors: active)')]) change.addEventListener('change', () => (measure(), show()));
again.hidden = false;
// Once by itself, when it is in sight.
if (!calm.matches) {
  const seen = new IntersectionObserver(
    ([entry]) => {
      if (!entry.isIntersecting) return;
      seen.disconnect();
      play();
    },
    { threshold: 0.5 },
  );
  seen.observe(trip);
}
