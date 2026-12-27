// Makes the typed parts of the clients from the description a running gateway gives of itself.
//   node clients/make.mjs http://127.0.0.1:3000           writes them
//   node clients/make.mjs http://127.0.0.1:3000 --check   changes nothing, and fails when they are out of date
// A file with the description does as well as an address.
import { readdirSync, readFileSync, unlinkSync, writeFileSync } from 'node:fs';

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
    'python/wavepost/types.py': [note, 'from __future__ import annotations', '', 'from pathlib import Path', 'from typing import Any, Dict, List, Literal, TypeAlias, TypedDict, Union', '', '', ...lines].join('\n'),
    'python/wavepost/_api.py': [
      note, '# mypy: disable-error-code="no-any-return"', 'from __future__ import annotations', '',
      'from http.client import HTTPResponse', 'from typing import TYPE_CHECKING, Any, Dict, List, Literal', '',
      'from ._gateway import UNSET, Gateway, Methods', '', 'if TYPE_CHECKING:', '    from .types import *', '', '', ...api, '',
    ].join('\n'),
  };
}

function go() {
  const capitals = /^(id|url|qr|jid|api)$/i;
  const title = (name) => name.split(/[^a-z0-9]+/i).filter(Boolean).map((w) => (capitals.test(w) ? w.toUpperCase() : w[0].toUpperCase() + w.slice(1))).join('').replace(/^\d/, 'N$&');
  const note = '// Made by clients/make.mjs from /v1/openapi.json. Do not change it by hand.';
  const real = (s) => (s?.$ref && refName(s) !== 'Event' ? real(doc.components.schemas[refName(s)]) : s);
  const comment = (text, pad = '') => (text ? [`${pad}// ${oneLine(text)}`] : []);
  const forms = (s) => (s.oneOf ?? s.anyOf ?? []).filter((m) => m.type !== 'null');
  const values = (s) => (s?.const !== undefined ? [s.const] : s?.enum ? s.enum.filter((v) => v !== null) : s?.type || !s ? [] : forms(real(s)).flatMap(values));
  const about = (s) => {
    const fixed = values(s);
    return [s?.description, fixed.length && `${s.$ref ? '' : fixed.length > 1 ? 'One of ' : 'Always '}${s.$ref ? '' : `${fixed.join(', ')}.`}`].filter(Boolean).join(' ');
  };
  const mayBeNull = (s) => [real(s)?.type].flat().includes('null') || !!s?.enum?.includes(null) || !!(real(s)?.oneOf ?? real(s)?.anyOf)?.some(mayBeNull);

  const lines = [];
  const used = new Set([...schemas.map(([name]) => name), 'API', 'Client', 'Error', 'Event', 'FollowOptions', 'Option', 'Ptr', 'New', 'WebhookEvent', ...groups.map((g) => `${title(g)}API`)]);
  const named = new Map(schemas.map(([name, s]) => [JSON.stringify(s), name]));
  const unique = (name) => {
    let free = name;
    for (let n = 2; used.has(free); n++) free = `${name}${n}`;
    used.add(free);
    return free;
  };
  // Go has no unions: a message of any kind is one struct with the fields of every kind.
  const merged = (some) => {
    const properties = {};
    for (const s of some) for (const [field, f] of Object.entries(s.properties)) (properties[field] ??= []).push(f);
    for (const [field, all] of Object.entries(properties)) {
      const kinds = [...new Map(all.map((f) => [JSON.stringify({ ...f, description: '' }), f])).values()];
      properties[field] = kinds.length === 1 ? kinds[0] : kinds.every((f) => f.const !== undefined) ? { enum: kinds.map((f) => f.const) } : { oneOf: kinds };
    }
    return { properties, required: Object.keys(properties).filter((field) => some.every((s) => s.required?.includes(field))) };
  };
  const struct = (name, s, extra = []) => {
    const at = lines.push('') - 1; // The types inside come after it.
    const fields = Object.entries(s.properties).map(([field, f]) => {
      const kind = type(f, name + title(field));
      const must = s.required?.includes(field);
      const pointer = (!must || mayBeNull(f)) && !/^(\[|map|any$)/.test(f.$ref ? type(real(f), kind) : kind);
      return [...comment(about(f), '\t'), `\t${title(field)} ${pointer ? '*' : ''}${kind} \`json:"${field}${must ? '' : ',omitempty'}"\``].join('\n');
    });
    lines[at] = [...comment(about(s)), `type ${name} struct {`, [...fields, ...extra].join('\n\n'), '}', ''].join('\n');
  };
  const inline = (s, name) => {
    const key = JSON.stringify(s);
    if (!named.has(key)) {
      const free = unique(name);
      named.set(key, free);
      struct(free, s);
    }
    return named.get(key);
  };
  const type = (s, name) => {
    if (s === true || !s) return 'any';
    if (s.$ref) return refName(s);
    if (values(s).length) return { string: 'string', boolean: 'bool', number: 'int64' }[typeof values(s)[0]];
    const some = forms(s);
    if (some.length === 1) return type(some[0], name);
    if (some.length) {
      if (some.every((m) => real(m).properties)) return inline(merged(some.map(real)), name);
      const kinds = new Set(some.map((m) => type(m, name)));
      return kinds.size === 1 ? [...kinds][0] : 'any';
    }
    const kinds = [s.type].flat().filter((t) => t !== 'null');
    if (kinds.length !== 1) return 'any';
    if (kinds[0] === 'array') return `[]${type(s.items, `${name}Item`)}`;
    if (kinds[0] !== 'object') return { string: 'string', integer: 'int64', number: 'float64', boolean: 'bool' }[kinds[0]] ?? 'any';
    if (Object.keys(s.properties ?? {}).length) return inline(s, name);
    const value = typeof s.additionalProperties === 'object' ? s.additionalProperties : null;
    return `map[string]${value && mayBeNull(value) ? '*' : ''}${type(value, `${name}Value`)}`;
  };

  for (const [name, s] of schemas) {
    const some = forms(s);
    if (s.properties) struct(name, s, name === 'Media' ? ['\t// A file of this computer. It is uploaded by itself.\n\tPath string `json:"-"`', '\t// The file itself. It is uploaded by itself.\n\tBytes []byte `json:"-"`'] : []);
    else if (some.length && some.every((m) => real(m).properties)) struct(name, { ...merged(some.map(real)), description: s.description });
    else lines.push(...comment(about(s) || `${name} is ${type(s, name)}.`), `type ${name} = ${type(s, name)}`, '');
  }
  const payloads = [];
  for (const [name, s] of events) {
    const kind = unique(`${title(name)}Payload`);
    payloads.push([name, kind]);
    if (s.properties) struct(kind, { ...s, description: doc.webhooks[name].post.summary });
    else lines.push(...comment(doc.webhooks[name].post.summary), `type ${kind} ${type(s, kind)}`, '');
  }

  const api = ['// API has every operation of the gateway, in groups.', 'type API struct {', groups.map((g) => `\t${title(g)} ${title(g)}API`).join('\n\n'), '}', '', 'func newAPI(c *Client) API {', '\treturn API{', ...groups.map((g) => `\t\t${title(g)}API{c},`), '\t}', '}', ''];
  for (const group of groups) {
    api.push(`// ${title(group)}API has the operations of the group ${group}.`, `type ${title(group)}API struct{ c *Client }`, '');
    for (const op of operations.filter((o) => o.group === group)) {
      const name = title(`${group}_${op.name}`);
      const body = op.body && real(op.body);
      const sent = body?.properties ? body : body && forms(body).length ? merged(forms(body).map(real)) : null;
      let input = '';
      if (sent && op.body.$ref && !Object.keys(op.params.properties).length) {
        input = unique(name);
        lines.push(`// ${input} is what ${title(group)}.${title(op.name)} takes.`, `type ${input} = ${refName(op.body)}`, '');
      } else if (sent || Object.keys(op.params.properties).length) {
        input = unique(name);
        struct(input, {
          description: `${input} is what ${title(group)}.${title(op.name)} takes.`,
          properties: { ...op.params.properties, ...sent?.properties },
          required: [...op.params.required, ...(sent?.required ?? [])],
        });
      }
      const answer = op.file ? '*http.Response' : type(op.out, `${name}Answer`);
      api.push(
        ...comment(op.summary),
        `func (g ${title(group)}API) ${title(op.name)}(ctx context.Context${input && `, in ${input}`}, options ...Option) (${answer}, error) {`,
        `\treturn ${op.file ? 'open' : `call[${answer}]`}(ctx, g.c, "${op.verb}", "${op.path}", ${input ? 'in' : 'nil'}, options)`,
        '}',
        '',
      );
    }
  }
  lines.push('var payloads = map[string]func() any{', ...payloads.map(([name, kind]) => `\t// ${kind}\n\t"${name}": func() any { return new(${kind}) },\n`), '}', '');
  return {
    'go/types.go': [note, '', 'package wavepost', '', ...lines].join('\n').replace(/\n\n+}/g, '\n}').trimEnd() + '\n',
    'go/api.go': [note, '', 'package wavepost', '', 'import (', '\t"context"', '\t"net/http"', ')', '', ...api].join('\n').trimEnd() + '\n',
  };
}

function php() {
  const note = '// Made by clients/make.mjs from /v1/openapi.json. Do not change it by hand.';
  const title = (name) => pascal(name);
  const safe = (text) => oneLine(text).replaceAll('*/', '* /');
  const refs = (s) => [...JSON.stringify(s ?? null).matchAll(/"#\/components\/schemas\/(\w+)"/g)].map(([, name]) => name);
  const reach = new Map();
  for (const [name] of schemas) {
    const all = new Set();
    const go = (one) => refs(doc.components.schemas[one]).forEach((next) => all.has(next) || (all.add(next), go(next)));
    go(name);
    reach.set(name, all);
  }
  const literal = (v) => (typeof v === 'string' ? `'${v.replaceAll("'", "\\'")}'` : String(v));
  // PHPStan does not know a type that holds itself, so there the inner one is open.
  const type = (s, inside) => {
    if (s === true || !s) return 'mixed';
    if (s.$ref) return reach.get(refName(s))?.has(inside) ? 'array<string, mixed>' : refName(s);
    if (s.const !== undefined) return literal(s.const);
    if (s.enum) return s.enum.map(literal).join('|');
    const many = s.oneOf ?? s.anyOf;
    if (many) return [...new Set(many.map((m) => type(m, inside)))].join('|');
    const names = { string: 'string', integer: 'int', number: 'float', boolean: 'bool', null: 'null', array: () => `list<${type(s.items, inside)}>`, object: () => object(s, inside) };
    return [s.type].flat().map((t) => (typeof names[t] === 'function' ? names[t]() : (names[t] ?? 'mixed'))).join('|');
  };
  const object = (s, inside) => {
    const fields = Object.entries(s.properties ?? {});
    if (!fields.length) return `array<string, ${typeof s.additionalProperties === 'object' ? type(s.additionalProperties, inside) : 'mixed'}>`;
    return `array{${fields.map(([name, f]) => `${/^\w+$/.test(name) ? name : literal(name)}${s.required?.includes(name) ? '' : '?'}: ${type(f, inside)}`).join(', ')}}`;
  };
  const native = (s) => {
    const kinds = (one) => {
      if (one === true || !one) return ['mixed'];
      if (one.$ref) return refName(one) === 'Media' ? ['array', 'File'] : refName(one) === 'Event' ? ['array'] : kinds(doc.components.schemas[refName(one)]);
      const fixed = one.const !== undefined ? [one.const] : one.enum;
      if (fixed) return fixed.map((v) => (v === null ? 'null' : { string: 'string', number: 'int', boolean: 'bool' }[typeof v]));
      if (one.oneOf ?? one.anyOf) return (one.oneOf ?? one.anyOf).flatMap(kinds);
      return [one.type].flat().map((t) => ({ string: 'string', integer: 'int', number: 'float', boolean: 'bool', null: 'null', array: 'array', object: 'array' })[t] ?? 'mixed');
    };
    const all = [...new Set(kinds(s))];
    return all.includes('mixed') ? ['mixed'] : all;
  };

  // An empty array of PHP is written as a list, so the gateway has to be told where names and values go.
  const isMap = (s) => {
    if (s?.$ref) return isMap(doc.components.schemas[refName(s)]);
    if (s?.oneOf ?? s?.anyOf) return (s.oneOf ?? s.anyOf).filter((one) => one.type !== 'null').every(isMap);
    return [s?.type].flat().includes('object') && !s.properties;
  };

  const files = {};
  const types = schemas.map(([name, s]) => ` * @phpstan-type ${name} ${type(s, name)}${name === 'Media' ? '|File' : ''}`);
  const event = (fields) => events.map(([name, s]) => `array{event: '${name}', ${fields(type(s))}}`).join('|');
  types.push(
    ` * @phpstan-type Event ${event((data) => `id: int|null, device: string, at: int, data: ${data}, ids?: list<string>`)}`,
    ` * @phpstan-type WebhookEvent ${event((data) => `device_id: string, device_jid?: string, timestamp: string, payload: ${data}`)}`,
  );
  files['php/src/Types.php'] = ['<?php', note, '', 'namespace WavePost;', '', '/**', ' * The shapes of what goes in and what comes back, for your editor and PHPStan.', ' *', ...types, ' */', 'final class Types', '{', '}', ''].join('\n');
  files['php/src/Api.php'] = [
    '<?php', note, '', 'namespace WavePost;', '', '/**', ' * Every operation of the gateway, in groups. A group is loaded when it is first used.', ' *',
    ...groups.map((g) => ` * @property-read Api\\${title(g)} $${camel(g)}`), ' */', 'abstract class Api', '{',
    `    private const GROUPS = [${groups.map((g) => `'${camel(g)}' => Api\\${title(g)}::class`).join(', ')}];`,
    '', '    /** @var array<string, object> */', '    private array $groups = [];', '',
    '    public function __construct(protected readonly Gateway $gateway)', '    {', '    }', '',
    '    public function __get(string $name): object', '    {',
    '        $group = self::GROUPS[$name] ?? throw new \\Error("There is no group $name");', '',
    '        return $this->groups[$name] ??= new $group($this->gateway);', '    }', '}', '',
  ].join('\n');
  for (const group of groups) {
    const body = [];
    const seen = new Set();
    // The live stream has no end, so it is only in WavePost::follow.
    for (const op of operations.filter((o) => o.group === group && o.path !== '/v1/events')) {
      const of = op.body?.$ref ? doc.components.schemas[refName(op.body)] : op.body;
      const several = !!of?.oneOf;
      const maps = Object.entries(of?.properties ?? {}).filter(([, f]) => isMap(f)).map(([field]) => field);
      const all = [op.params, ...(of?.properties ? [of] : [])].flatMap((s) => Object.entries(s.properties).map(([field, f]) => ({ field, f, must: s.required?.includes(field) })));
      const fields = [...all.filter((f) => f.must), ...all.filter((f) => !f.must)];
      const write = (s) => (refs(s).forEach((name) => seen.add(name)), type(s));
      const about = [safe(op.summary), ''];
      if (several) about.push(`@param ${write(op.body)} $message`);
      for (const { field, f, must } of fields) about.push(`@param ${write(f)}${must ? '' : '|NotGiven'} $${field} ${safe(f.description)}`.trimEnd());
      about.push(`@return ${op.file ? 'resource An open stream with the file' : write(op.out)}`);
      const given = [
        ...(several ? ['array $message'] : []),
        ...fields.map(({ field, f, must }) => {
          const kinds = native(f);
          return `${kinds[0] === 'mixed' || must ? kinds.join('|') : [...kinds, 'NotGiven'].join('|')} $${field}${must ? '' : ' = NotGiven::Value'}`;
        }),
        ...(op.verb === 'GET' ? [] : ['?string $idempotencyKey = null']),
      ];
      const sent = several ? `[...$message, ${[...fields.map(({ field }) => field), 'idempotencyKey'].map((f) => `'${f}' => $${f}`).join(', ')}]` : 'get_defined_vars()';
      const back = op.file ? '' : `: ${native(op.out).map((k) => (k === 'File' ? null : k)).filter(Boolean).join('|')}`;
      body.push('', '    /**', ...about.map((line) => `     * ${line}`.trimEnd()), '     */', `    public function ${camel(op.name)}(${given.join(', ')})${back}`, '    {', `        return $this->gateway->call('${op.verb}', '${op.path}', ${sent}${op.file ? ', file: true' : ''}${maps.length ? `, maps: [${maps.map((f) => `'${f}'`).join(', ')}]` : ''});`, '    }');
    }
    files[`php/src/Api/${title(group)}.php`] = [
      '<?php', note, '', 'namespace WavePost\\Api;', '', 'use WavePost\\{File, Gateway, NotGiven, Types};', '',
      ...(seen.size ? ['/**', ...[...seen].sort().map((name) => ` * @phpstan-import-type ${name} from Types`), ' */'] : []),
      `final class ${title(group)}`, '{', '    public function __construct(private readonly Gateway $gateway)', '    {', '    }', ...body, '}', '',
    ].join('\n');
  }
  return files;
}

const old = [];
const made = { ...typescript(), ...python(), ...go(), ...php() };
// The file of a group that is gone.
for (const name of readdirSync(new URL('php/src/Api/', import.meta.url)).map((name) => `php/src/Api/${name}`)) {
  if (made[name]) continue;
  old.push(name);
  if (!check) unlinkSync(new URL(name, import.meta.url));
}
for (const [name, text] of Object.entries(made)) {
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
