// One search for the docs and the operations. Its list is fetched when somebody opens it, never before.
const box = document.getElementById('find-all') as HTMLDialogElement;
const word = document.getElementById('find-word') as HTMLInputElement;
const list = document.getElementById('find-list')!;
const none = document.getElementById('find-none')!;
type Row = [at: string, name: string, more: string];
let rows: Promise<Row[]> | undefined;

async function look() {
  const words = word.value.toLowerCase().split(/\s+/).filter(Boolean);
  const all: Row[] = await (rows ??= fetch('/search.json').then((r) => r.json()));
  const found = !words.length ? [] : all
    .map(([at, name, more]) => {
      const [low, rest] = [name.toLowerCase(), `${more} ${at}`.toLowerCase()];
      let worth = 0;
      for (const one of words) {
        if (low.startsWith(one)) worth += 6;
        else if (low.includes(one)) worth += 4;
        else if (rest.includes(one)) worth += 1;
        else return undefined;
      }
      return { at, name, more, worth: worth + (at.startsWith('/console') ? 0 : 1) };
    })
    .filter((one) => !!one)
    .sort((a, b) => b.worth - a.worth)
    .slice(0, 24);
  list.replaceChildren(...found.map((one, i) => {
    const [item, link, name, more] = ['li', 'a', 'b', 'small'].map((tag) => document.createElement(tag)) as [HTMLElement, HTMLAnchorElement, HTMLElement, HTMLElement];
    link.href = one.at;
    link.classList.toggle('on', i === 0);
    [name.textContent, more.textContent] = [one.name, one.more];
    link.append(name, more);
    item.append(link);
    return item;
  }));
  none.hidden = found.length > 0;
  none.textContent = words.length ? 'Nothing has these words. Try a shorter one.' : 'Type a word, such as webhook, poll or backup.';
}
function open() {
  box.showModal();
  word.select();
  look().catch(() => (none.textContent = 'The search could not be loaded. Try again.'));
}
document.getElementById('seek')!.onclick = open;
addEventListener('keydown', (e) => {
  if (e.key !== '/' || e.ctrlKey || e.metaKey || box.open) return;
  if ((e.target as HTMLElement).closest('input, textarea, select, [contenteditable]')) return;
  e.preventDefault();
  open();
});
word.oninput = () => void look();
word.onkeydown = (e) => {
  const links = [...list.querySelectorAll('a')];
  const now = links.findIndex((a) => a.classList.contains('on'));
  if (e.key === 'Enter') {
    e.preventDefault();
    links[now]?.click();
  }
  const step = { ArrowDown: 1, ArrowUp: -1 }[e.key];
  if (!step || !links.length) return;
  e.preventDefault();
  const next = (now + step + links.length) % links.length;
  links[now]?.classList.remove('on');
  links[next].classList.add('on');
  links[next].scrollIntoView({ block: 'nearest' });
};
list.addEventListener('click', () => box.close());
box.addEventListener('click', (e) => e.target === box && box.close());
