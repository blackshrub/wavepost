// Makes the typed parts of both clients from the description a running gateway gives of itself.
//   node clients/make.mjs http://127.0.0.1:3000           writes them
//   node clients/make.mjs http://127.0.0.1:3000 --check   changes nothing, and fails when they are out of date
// A file with the description does as well as an address.
import { readFileSync, writeFileSync } from 'node:fs';

const args = process.argv.slice(2);
const check = args.includes('--check');
const from = args.find((a) => a !== '--check');
if (!from) throw new Error('Give the address of a gateway or a file: node clients/make.mjs http://127.0.0.1:3000');
const doc = /^https?:/.test(from)
  ? await (await fetch(new URL('/v1/openapi.json', from), { signal: AbortSignal.timeout(10_000) })).json()
  : JSON.parse(readFileSync(from, 'utf8'));

const by = (key) => (a, b) => (key(a) < key(b) ? -1 : 1);
const pascal = (name) => name.replace(/(?:^|[^a-z0-9]+)([a-z0-9])/gi, (_, c) => c.toUpperCase());
const camel = (name) => name.replace(/_([a-z0-9])/g, (_, c) => c.toUpperCase());
const oneLine = (text) => (text ?? '').replace(/\s+/g, ' ').trim();
const refName = (s) => s.$ref.split('/').pop();

// `Event` stands there with open data. The list of webhooks knows the fields of each event, so it is made from that.
const schemas = Object.entries(doc.components.schemas).filter(([name]) => name !== 'Event').sort(by(([name]) => name));
const events = Object.entries(doc.webhooks)
  .map(([name, w]) => [name, w.post.requestBody.content['application/json'].schema.properties.payload])
  .sort(by(([name]) => name));

const operations = Object.entries(doc.paths)
  .flatMap(([path, verbs]) => Object.entries(verbs).map(([verb, op]) => ({ ...op, path, verb: verb.toUpperCase() })))
  .filter((op) => op.operationId)
  .map((op) => {
    const [group] = op.tags;
    const params = (op.parameters ?? []).filter((p) => p.in === 'path' || p.in === 'query');
    const body = op.requestBody?.content['application/json'].schema;
    const reads = op.verb === 'GET' || op.verb === 'DELETE';
    if (!op.operationId.startsWith(`${group}_`)) throw new Error(`${op.operationId} is not named after its tag ${group}`);
    if (reads ? body : params.some((p) => p.in === 'query')) throw new Error(`${op.operationId}: the clients put the fields of GET and DELETE in the query and all others in the body`);
    const answer = Object.entries(op.responses).find(([code]) => code.startsWith('2'))[1].content;
    return {
      group,
      name: op.operationId.slice(group.length + 1),
      verb: op.verb,
      path: op.path,
      summary: oneLine(op.summary),
      params: {
        properties: Object.fromEntries(params.map((p) => [p.name, { ...p.schema, description: p.schema.description ?? p.description }])),
        required: params.filter((p) => p.required).map((p) => p.name),
      },
      body,
      file: !answer['application/json'],
      out: answer['application/json']?.schema,
    };
  })
  .sort(by((op) => `${op.group}.${op.name}`));
const groups = [...new Set(operations.map((op) => op.group))];

function typescript() {
  const key = (name) => (/^[a-z_]\w*$/i.test(name) ? name : JSON.stringify(name));
  const comment = (text, pad) => (text ? `${pad}/** ${oneLine(text).replaceAll('*/', '* /')} */\n` : '');
  const object = (s, pad) => {
    const fields = Object.entries(s.properties ?? {});
    if (!fields.length)
      return `Record<string, ${typeof s.additionalProperties === 'object' ? type(s.additionalProperties, pad) : 'unknown'}>`;
    const deep = `${pad}  `;
    const lines = fields.map(
      ([name, f]) => `${comment(f.description, deep)}${deep}${key(name)}${s.required?.includes(name) ? '' : '?'}: ${type(f, deep)};\n`,
    );
    return `{\n${lines.join('')}${pad}}`;
  };
  const type = (s, pad = '') => {
    if (s === true || !s) return 'unknown';
    if (s.$ref) return refName(s);
    if (s.const !== undefined) return JSON.stringify(s.const);
    if (s.enum) return s.enum.map((v) => JSON.stringify(v)).join(' | ');
    const many = s.oneOf ?? s.anyOf;
    if (many) return [...new Set(many.map((m) => type(m, pad)))].join(' | ');
    if (s.prefixItems) return `[${s.prefixItems.map((i) => type(i, pad)).join(', ')}]`;
    const names = { integer: 'number', array: () => `Array<${type(s.items, pad)}>`, object: () => object(s, pad) };
    const one = (t) => (typeof names[t] === 'function' ? names[t]() : (names[t] ?? t ?? 'unknown'));
    return [s.type].flat().map(one).join(' | ');
  };

  const out = ['// Made by clients/make.mjs from /v1/openapi.json. Do not change it by hand.', "import type { Options } from './index.js';", ''];
  for (const [name, s] of schemas)
    out.push(`${comment(s.description, '')}export type ${name} = ${type(s)}${name === 'Media' ? ' | Blob' : ''};`);
  out.push('', '/** The fields of every event, by its name. */', 'export interface Events {');
  for (const [name, s] of events) out.push(`${comment(doc.webhooks[name].post.summary, '  ')}  ${JSON.stringify(name)}: ${type(s, '  ')};`);
  out.push(
    '}',
    '',
    '/** An event of the live stream or of the list. `id` is null when the event is not stored. */',
    'export type Event = {',
    '  [K in keyof Events]: { id: number | null; event: K; device: string; at: number; data: Events[K]; ids?: Array<string> };',
    '}[keyof Events];',
    '',
    '/** What a webhook receives. */',
    'export type WebhookEvent = {',
    '  [K in keyof Events]: { event: K; device_id: string; device_jid?: string; timestamp: string; payload: Events[K] };',
    '}[keyof Events];',
    '',
    '/** Every operation, in the groups of the API. */',
    'export interface Api {',
  );
  for (const group of groups) {
    out.push(`  ${camel(group)}: {`);
    for (const op of operations.filter((o) => o.group === group)) {
      const parts = [Object.keys(op.params.properties).length && object(op.params, '    '), op.body && type(op.body, '    ')].filter(Boolean);
      const whole = op.body?.$ref ? doc.components.schemas[refName(op.body)] : op.body;
      const needed = op.params.required.length || whole?.required?.length || whole?.oneOf;
      const union = parts.map((p) => (parts.length > 1 && p.includes(' | ') && !p.startsWith('{') ? `(${p})` : p)).join(' & ');
      const input = `input${needed ? '' : '?'}: ${union || 'Record<string, never>'}`;
      out.push(`${comment(op.summary, '    ')}    ${camel(op.name)}(${input}, options?: Options): Promise<${op.file ? 'Response' : type(op.out, '    ')}>;`);
    }
    out.push('  };');
  }
  out.push('}', '', 'export const operations: Record<string, Record<string, [verb: string, path: string, file?: true]>> = {');
  for (const group of groups) {
    out.push(`  ${camel(group)}: {`);
    for (const op of operations.filter((o) => o.group === group))
      out.push(`    ${camel(op.name)}: ['${op.verb}', '${op.path}'${op.file ? ', true' : ''}],`);
    out.push('  },');
  }
  return { 'typescript/src/api.ts': [...out, '};', ''].join('\n') };
}

function python() {
  const reserved = new Set('False None True and as assert async await break class continue def del elif else except finally for from global if import in is lambda nonlocal not or pass raise return try while with yield'.split(' '));
  const text = (s) => JSON.stringify(oneLine(s));
  const literal = (values) => `Literal[${values.map((v) => (v === null ? 'None' : v === true ? 'True' : v === false ? 'False' : JSON.stringify(v))).join(', ')}]`;
  const safe = (name) => (reserved.has(name) ? `${name}_` : name);
  const lines = [];
  const used = new Set([...schemas.map(([name]) => name), 'Event', 'WebhookEvent', 'EventName', 'MediaFields']);
  const unique = (name) => {
    let free = name;
    for (let n = 2; used.has(free); n++) free = `${name}${n}`;
    used.add(free);
    return free;
  };

  // A field that may be missing needs a class of its own, because NotRequired came with Python 3.11.
  const typedDict = (name, s) => {
    const fields = Object.entries(s.properties).map(([field, f]) => ({ field, f, type: type(f, name + pascal(field)) }));
    const write = (title, some, parent, total) => {
      if (some.every(({ field }) => /^[a-z_]\w*$/i.test(field) && !reserved.has(field))) {
        lines.push(`class ${title}(${parent ?? 'TypedDict'}${total ? '' : ', total=False'}):`);
        if (title === name && s.description) lines.push(`    ${text(s.description)}`, '');
        for (const { field, f, type } of some) lines.push(`    ${field}: ${type}`, ...(f.description ? [`    ${text(f.description)}`] : []));
      } else {
        const inside = some.map(({ field, type }) => `${JSON.stringify(field)}: ${JSON.stringify(type)}`).join(', ');
        const base = parent ? unique(`_${title}Optional`) : title;
        lines.push(`${base} = TypedDict("${base}", {${inside}}${total ? '' : ', total=False'})`);
        if (parent) lines.push('', '', `class ${title}(${parent}, ${base}):`, '    pass');
      }
      lines.push('', '');
    };
    const must = fields.filter(({ field }) => s.required?.includes(field));
    const may = fields.filter(({ field }) => !s.required?.includes(field));
    if (must.length && may.length) {
      write(`_${name}Required`, must, null, true);
      write(name, may, `_${name}Required`, false);
    } else write(name, fields, null, !may.length);
  };

  const named = new Map();
  const object = (s, name) => {
    if (!Object.keys(s.properties ?? {}).length)
      return `Dict[str, ${typeof s.additionalProperties === 'object' ? type(s.additionalProperties, `${name}Value`) : 'Any'}]`;
    if (!named.has(s)) {
      const title = unique(name);
      named.set(s, title);
      typedDict(title, s);
    }
    return named.get(s);
  };
  // The word that tells one form of a union from the others, such as the "text" in {"type": "text"}.
  const label = (s, i) => {
    const fixed = Object.values(s.properties ?? {}).find((p) => p.const !== undefined);
    return pascal(String(fixed?.const ?? (s.required?.length === 1 ? s.required[0] : i + 1)));
  };
  const forms = (many, name) => [...new Set(many.map((m, i) => type(m, m.properties ? name + label(m, i) : name)))];
  // Written so that it also works at run time, where a class further down is not known yet.
  const union = (some) => (some.length === 1 ? some[0] : `Union[${some.map((one) => JSON.stringify(one)).join(', ')}]`);
  const type = (s, name) => {
    if (s === true || !s) return 'Any';
    if (s.$ref) return refName(s);
    if (s.const !== undefined) return literal([s.const]);
    if (s.enum) return literal(s.enum);
    const many = s.oneOf ?? s.anyOf;
    if (many) return forms(many, name).join(' | ');
    const names = { string: 'str', integer: 'int', number: 'float', boolean: 'bool', null: 'None' };
    const one = (t) => (t === 'array' ? `List[${type(s.items, `${name}Item`)}]` : t === 'object' ? object(s, name) : (names[t] ?? 'Any'));
    return [s.type].flat().map(one).join(' | ');
  };

  for (const [name, s] of schemas) {
    if (s.properties) {
      const title = name === 'Media' ? 'MediaFields' : name;
      named.set(s, title);
      typedDict(title, s);
      if (name === 'Media') lines.push(`Media: TypeAlias = ${union(['MediaFields', 'Path', 'bytes'])}`, '', '');
    } else lines.push(`${name}: TypeAlias = ${union(s.oneOf ?? s.anyOf ? forms(s.oneOf ?? s.anyOf, name) : [type(s, name)])}`, ...(s.description ? [text(s.description)] : []), '', '');
  }
  const live = [];
  const hooks = [];
  for (const [name, s] of events) {
    const payload = type(s, `${pascal(name)}Payload`);
    const base = pascal(name);
    live.push(unique(`${base}Event`));
    hooks.push(unique(`${base}Webhook`));
    typedDict(live.at(-1), {
      description: doc.webhooks[name].post.summary,
      properties: { id: { type: ['integer', 'null'] }, event: { const: name }, device: { type: 'string' }, at: { type: 'integer' }, data: { $ref: payload }, ids: { type: 'array', items: { type: 'string' } } },
      required: ['id', 'event', 'device', 'at', 'data'],
    });
    typedDict(hooks.at(-1), {
      description: doc.webhooks[name].post.summary,
      properties: { event: { const: name }, device_id: { type: 'string' }, device_jid: { type: 'string' }, timestamp: { type: 'string' }, payload: { $ref: payload } },
      required: ['event', 'device_id', 'timestamp', 'payload'],
    });
  }
  lines.push(
    `EventName: TypeAlias = ${literal(events.map(([name]) => name))}`, '', '',
    `Event: TypeAlias = ${union(live)}`, text('An event of the live stream or of the list. `id` is None when the event is not stored.'), '', '',
    `WebhookEvent: TypeAlias = ${union(hooks)}`, text('What a webhook receives.'), '',
  );

  const api = [];
  for (const group of groups) {
    api.push(`class ${pascal(group)}Api(Methods):`);
    for (const op of operations.filter((o) => o.group === group)) {
      const of = op.body?.$ref ? doc.components.schemas[refName(op.body)] : op.body;
      const several = of?.oneOf && type(op.body);
      const title = op.body?.$ref ? refName(op.body) : pascal(`${group}_${op.name}`);
      const all = [op.params, ...(of?.properties ? [of] : [])].flatMap((s) =>
        Object.entries(s.properties).map(([field, f]) => ({ field, f, must: s.required?.includes(field), type: type(f, title + pascal(field)) })),
      );
      const fields = [...all.filter((f) => f.must), ...all.filter((f) => !f.must)];
      const given = [
        ...fields.map(({ field, must, type }) => `${safe(field)}: ${type}${must ? '' : ' = UNSET'}`),
        ...(op.verb === 'GET' ? [] : ['idempotency_key: str | None = None']),
      ];
      const about = fields.filter(({ f }) => f.description).map(({ field, f }) => `        ${safe(field)}: ${oneLine(f.description)}`);
      const words = [op.summary, ...(about.length ? ['', ...about, '        '] : [])].join('\n').replaceAll('\\', '\\\\').replaceAll('"""', '\\"\\"\\"');
      const sent = several ? `{**message, ${[...fields.map(({ field }) => field), 'idempotency_key'].map((f) => `"${f}": ${safe(f)}`).join(', ')}}` : 'locals()';
      api.push(
        `    def ${safe(op.name)}(self${several ? `, message: ${several}` : ''}${given.length ? `, *, ${given.join(', ')}` : ''}) -> ${op.file ? 'HTTPResponse' : type(op.out, `${title}Answer`)}:`,
        `        """${words}"""`,
        `        return self._gateway.call("${op.verb}", "${op.path}", ${sent}${op.file ? ', file=True' : ''})`,
        '',
      );
    }
    api.push('');
  }
  api.push('class Api:', '    def __init__(self, gateway: Gateway) -> None:');
  for (const group of groups) api.push(`        self.${group} = ${pascal(group)}Api(gateway)`);

  const note = '# Made by clients/make.mjs from /v1/openapi.json. Do not change it by hand.';
  return {
    'python/wigwag/types.py': [note, 'from __future__ import annotations', '', 'from pathlib import Path', 'from typing import Any, Dict, List, Literal, TypeAlias, TypedDict, Union', '', '', ...lines].join('\n'),
    'python/wigwag/_api.py': [
      note, '# mypy: disable-error-code="no-any-return"', 'from __future__ import annotations', '',
      'from http.client import HTTPResponse', 'from typing import TYPE_CHECKING, Any, Dict, List, Literal', '',
      'from ._gateway import UNSET, Gateway, Methods', '', 'if TYPE_CHECKING:', '    from .types import *', '', '', ...api, '',
    ].join('\n'),
  };
}

const old = [];
for (const [name, text] of Object.entries({ ...typescript(), ...python() })) {
  const place = new URL(name, import.meta.url);
  let now = '';
  try {
    now = readFileSync(place, 'utf8');
  } catch {}
  if (now === text) continue;
  old.push(name);
  if (!check) writeFileSync(place, text);
}
console.log(`${operations.length} operations, ${events.length} events: ${old.length ? `${check ? 'out of date' : 'written'}: ${old.join(', ')}` : 'up to date'}`);
if (check && old.length) process.exitCode = 1;
