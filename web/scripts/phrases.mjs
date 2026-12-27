// Finds every text of the pages while they are built, so that it can be shown in another language or with another name.
// The screens stay plain English: `<p>{n()} of {all()} connected</p>` becomes a lookup of "{0} of {1} connected", and
// `src/phrase.ts` does the looking. The build writes all of them to `words/en.json`, which is what a translator fills in.
import { readdirSync, readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';

const HOME = fileURLToPath(new URL('../src/phrase.ts', import.meta.url));

/** Attributes whose value nobody reads. */
const SILENT =
  /^(class|classList|type|name|href|src|id|rel|target|icon|kind|for|role|method|accept|autocomplete|autocapitalize|inputmode|d|viewBox|style|value|pattern|data-.*|popover.*|enterkeyhint)$/;
/** Calls whose words are for a machine. */
const MACHINE =
  /^(ask|raw|fetch|address|href|go|open|addEventListener|querySelector|querySelectorAll|closest|matches|matchMedia|getElementById|getItem|setItem|removeItem|createElement|setAttribute|getAttribute|execCommand|DateTimeFormat|DisplayNames|URL|URLSearchParams|RegExp|toLocaleString|toLocaleDateString|startsWith|endsWith|includes|split|join|replace|replaceAll|append|set|get|has)$/;
/** Elements that show something as it is. */
const AS_IS = /^(code|pre|kbd|samp|script|style|svg)$/;

/** Whether a person reads this. A name for a machine has no space, or is written in small letters. */
export const isText = (text) => {
  const bare = text.replace(/\{\d+\}/g, ' ').trim();
  if (!/\p{L}{2}/u.test(bare) || /^(GET|POST|PUT|PATCH|DELETE) |Content-Type|cubic-bezier|^[Mm] ?-?[\d.]+|^\d+,/.test(bare)) return false;
  if (/[<>{}=;\\|]|^[/#.]|\w\(\w*\)/.test(bare)) return false;
  // More than one line is a sample of a file.
  if (text.trim().includes('\n')) return false;
  if (/\s/.test(text.trim())) return /\p{L}{2}/u.test(bare);
  return /^(WavePost|\p{Lu}\p{Ll}+)[.!?…]?$/u.test(bare);
};
/** The spaces that JSX leaves of a text in the source. */
const tidy = (text) => {
  const lines = text.replace(/\r/g, '').split('\n');
  const kept = lines.length < 2 ? lines : lines.map((l, i) => (i ? l.trimStart() : l)).filter((l) => l.trim());
  return kept.join(' ').replace(/\s+/g, ' ');
};

/** What was found: the text, and the files it stands in. */
export const found = new Map();
const note = (text, file) => found.set(text, (found.get(text) ?? new Set()).add(file));

export const phrases = ({ types: t }) => {
  const nameOf = (callee) => (t.isIdentifier(callee) ? callee.name : t.isMemberExpression(callee) ? callee.property.name : undefined);
  const elementOf = (node) => (t.isJSXElement(node) && t.isJSXIdentifier(node.openingElement.name) ? node.openingElement.name.name : '');
  const isKey = (node) => t.isMemberExpression(node) && ['key', 'code', 'event', 'type'].includes(node.property.name);

  /** Whether words at this place are for people. A comment with @as-is says that nothing below it is. */
  const isShown = (path) => {
    // What a function does that was handed to such a call or element is its own matter.
    let near = true;
    for (let at = path; at.parentPath; at = at.parentPath) {
      const { parent, node } = at;
      if (t.isTSType(parent) || t.isDirective(parent)) return false;
      if (at === path && (t.isImportDeclaration(parent) || t.isExportDeclaration(parent) || t.isImportExpression(parent))) return false;
      if (at === path && t.isObjectProperty(parent) && parent.key === node) return false;
      if (at === path && t.isMemberExpression(parent) && parent.property === node) return false;
      if (at === path && t.isBinaryExpression(parent) && (parent.operator === 'in' || isKey(parent.left) || isKey(parent.right)))
        return false;
      if (at === path && t.isTaggedTemplateExpression(parent)) return false;
      if (
        near &&
        (t.isCallExpression(parent) || t.isNewExpression(parent)) &&
        parent.callee !== node &&
        MACHINE.test(nameOf(parent.callee) ?? '')
      )
        return false;
      if (near && t.isJSXAttribute(parent)) near = false;
      if (t.isJSXAttribute(parent) && SILENT.test(parent.name.name ?? '')) return false;
      if (near && t.isJSXElement(parent) && AS_IS.test(elementOf(parent))) return false;
      if (t.isFunction(node)) near = false;
      if (node.leadingComments?.some((c) => c.value.includes('@as-is'))) return false;
    }
    return true;
  };

  return {
    name: 'phrases',
    visitor: {
      Program: {
        enter(program, state) {
          const file = (state.filename ?? '').split('/src/')[1] ?? '';
          if (!file || /^(phrase|types|snippets)\.ts$|icons\.tsx$/.test(file)) return;
          const names = {};
          const lookup = (what, english, parts) => {
            names[what] ??= program.scope.generateUidIdentifier(what);
            note(english, file);
            const call = t.callExpression(names[what], [t.stringLiteral(english), ...parts]);
            // Solid follows every call for changes. These words never change.
            if (!parts.length) t.addComment(call, 'leading', '@once');
            return call;
          };
          const inside = {
            /** A run of words and what stands between them is one sentence, so that a translator can turn it around. */
            'JSXElement|JSXFragment'(path) {
              const { node } = path;
              if (AS_IS.test(elementOf(node))) return path.skip();
              const all = node.children
                .map((c) => (t.isJSXText(c) ? { text: tidy(c.extra?.raw === undefined ? c.value : c.value) } : { node: c }))
                .filter((c) =>
                  c.text === undefined ? !(t.isJSXExpressionContainer(c.node) && t.isJSXEmptyExpression(c.node.expression)) : c.text,
                );
              for (const c of all)
                if (
                  c.node &&
                  t.isJSXExpressionContainer(c.node) &&
                  t.isStringLiteral(c.node.expression) &&
                  !isText(c.node.expression.value)
                )
                  c.text = c.node.expression.value;
              const isWord = (c) => c.text !== undefined && /\p{L}/u.test(c.text);
              // An icon in front of the words, or a button after them, is no part of the sentence.
              const isPart = (c) => c.text !== undefined || t.isJSXExpressionContainer(c.node);
              const from = all.findIndex(isPart);
              const to = all.findLastIndex(isPart);
              const run = from < 0 ? [] : all.slice(from, to + 1);
              if (!run.some(isWord)) return;
              // Only words that stand by themselves, with functions or lists around them, are no sentence either.
              const parts = [];
              const english = run
                .map((c) => {
                  if (c.text !== undefined) return c.text;
                  parts.push(t.isJSXExpressionContainer(c.node) ? c.node.expression : c.node);
                  return `{${parts.length - 1}}`;
                })
                .join('');
              const before = /^\s*/.exec(english)[0];
              const after = /\s*$/.exec(english)[0];
              const later = (part) =>
                t.isJSXElement(part) || t.isJSXFragment(part) || t.isFunction(part) || t.isLiteral(part)
                  ? part
                  : t.arrowFunctionExpression([], part);
              const call = lookup(parts.length ? 'pieces' : 'phrase', english.trim(), parts.map(later));
              const space = (text) => (text ? [t.jsxExpressionContainer(t.stringLiteral(' '))] : []);
              const plain = (c) => (c.text === undefined ? c.node : t.jsxExpressionContainer(t.stringLiteral(c.text)));
              node.children = [
                ...all.slice(0, from).map(plain),
                ...space(before),
                t.jsxExpressionContainer(call),
                ...space(after),
                ...all.slice(to + 1).map(plain),
              ];
            },
            StringLiteral(path) {
              const { node, parent } = path;
              if (t.isCallExpression(parent) && nameOf(parent.callee) === 'many') {
                if (parent.arguments[1] !== node) return;
                note(`{0} ${node.value}`, file);
                note(`{0} ${parent.arguments[2]?.value ?? `${node.value}s`}`, file);
                return;
              }
              if (t.isCallExpression(parent) && Object.values(names).includes(parent.callee)) return;
              if (!isText(node.value) || !isShown(path)) return;
              const [, before, words, after] = /^(\s*)([\s\S]*?)(\s*)$/.exec(node.value);
              let call = lookup('phrase', words, []);
              if (before) call = t.binaryExpression('+', t.stringLiteral(before), call);
              if (after) call = t.binaryExpression('+', call, t.stringLiteral(after));
              path.replaceWith(t.isJSXAttribute(parent) ? t.jsxExpressionContainer(call) : call);
              path.skip();
            },
            TemplateLiteral(path) {
              const { node } = path;
              const english = node.quasis.map((q, i) => q.value.cooked + (q.tail ? '' : `{${i}}`)).join('');
              if (!isText(english) || !isShown(path)) return;
              const [, before, words, after] = /^(\s*)([\s\S]*?)(\s*)$/.exec(english);
              let call = lookup('phrase', words, node.expressions);
              if (before) call = t.binaryExpression('+', t.stringLiteral(before), call);
              if (after) call = t.binaryExpression('+', call, t.stringLiteral(after));
              path.replaceWith(call);
            },
          };
          program.traverse(inside);
          const used = Object.entries(names).map(([what, id]) => t.importSpecifier(id, t.identifier(what)));
          if (used.length) program.unshiftContainer('body', t.importDeclaration(used, t.stringLiteral(HOME)));
        },
      },
    },
  };
};

const WORDS = fileURLToPath(new URL('../words/', import.meta.url));
/** The languages that come with the pages, by their code. */
export const languages = () =>
  Object.fromEntries(
    readdirSync(WORDS)
      .filter((name) => name.endsWith('.json'))
      .map((name) => [name.slice(0, -5), JSON.parse(readFileSync(WORDS + name, 'utf8'))]),
  );
