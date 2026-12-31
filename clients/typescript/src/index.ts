import { type Api, type Event, type Events, operations, type WebhookEvent } from './api.js';

export type * from './api.js';

export interface Options {
  /** Repeat a request with the same key and the message goes out once. */
  idempotencyKey?: string;
  signal?: AbortSignal;
}

export interface Follow {
  /** Names such as `message`, or `message.*` for all that begin with it. Everything when left out. */
  events?: Array<keyof Events | (string & {})>;
  /** One device. All that the key may use when left out. */
  device?: string;
  /** The `id` of the last event you have. What came after it is sent first. */
  after?: number;
  /** Ends the loop. */
  signal?: AbortSignal;
}

/** The gateway refused or failed. `code` is a fixed word such as `DEVICE_NOT_FOUND`. */
export class WavePostError extends Error {
  override name = 'WavePostError';
  readonly status: number;
  readonly code: string;
  constructor(status: number, code: string, message: string) {
    super(message);
    this.status = status;
    this.code = code;
  }
}

type Fields = Record<string, unknown>;

// The groups and their methods are put on the object from the list of operations, and `Api` holds their types.
export interface WavePost extends Api {}
export class WavePost {
  #url: string;
  #key: string;

  constructor({ url, key }: { url: string; key: string }) {
    this.#url = url.replace(/\/+$/, '');
    this.#key = key;
    for (const [group, methods] of Object.entries(operations)) {
      const made = Object.entries(methods).map(([name, [verb, path, file]]) => [
        name,
        async (input?: Fields, options?: Options) => {
          const answer = await this.#call(verb, path, { ...input }, options);
          return file || !(answer instanceof Response) ? answer : answer.json();
        },
      ]);
      Object.assign(this, { [group]: Object.fromEntries(made) });
    }
  }

  /** Every event as it happens. After a lost connection it goes on where it stopped. */
  async *follow({ events, device, after, signal }: Follow = {}): AsyncGenerator<Event, void> {
    let open = false;
    for (let wait = 1000; ; wait = Math.min(wait * 2, 30_000)) {
      // The gateway says something every 15 seconds. A minute of silence is a dead connection.
      const dead = new AbortController();
      let timer = setTimeout(() => dead.abort(), 60_000);
      try {
        const either = AbortSignal.any(signal ? [signal, dead.signal] : [dead.signal]);
        const answer = await this.#send('GET', `/v1/events${query({ events, device, after })}`, { signal: either });
        open = true;
        wait = 1000;
        const reader = answer.body!.getReader();
        const decoder = new TextDecoder();
        let rest = '';
        for (let part = await reader.read(); !part.done; part = await reader.read()) {
          clearTimeout(timer);
          timer = setTimeout(() => dead.abort(), 60_000);
          const lines = (rest + decoder.decode(part.value, { stream: true })).split('\n');
          rest = lines.pop()!;
          for (const line of lines) {
            if (!line.startsWith('data:')) continue;
            const event: Event = JSON.parse(line.slice(5));
            after = event.id ?? after;
            yield event;
          }
        }
      } catch (error) {
        if (signal?.aborted) return;
        if (!open || (error instanceof WavePostError && error.status < 500)) throw error;
      } finally {
        clearTimeout(timer);
        dead.abort();
      }
      if (signal?.aborted) return;
      await new Promise<void>((done) => {
        const finish = () => {
          clearTimeout(timer);
          signal?.removeEventListener('abort', finish);
          done();
        };
        timer = setTimeout(finish, wait);
        signal?.addEventListener('abort', finish, { once: true });
      });
      if (signal?.aborted) return;
    }
  }

  async #call(verb: string, path: string, fields: Fields, options: Options = {}): Promise<unknown> {
    if (path === '/v1/media' && fields.file instanceof Blob) return this.#upload(fields.file, options.signal);
    const address = path.replace(/\{(\w+)\}/g, (_, name: string) => {
      const value = encodeURIComponent(String(fields[name]));
      delete fields[name];
      return value;
    });
    const headers: Record<string, string> = options.idempotencyKey ? { 'idempotency-key': options.idempotencyKey } : {};
    if (verb === 'GET' || verb === 'DELETE') return this.#send(verb, address + query(fields), { headers, signal: options.signal });
    const body = JSON.stringify(await this.#stored(fields, options.signal));
    headers['content-type'] = 'application/json';
    return this.#send(verb, address, { headers, body, signal: options.signal });
  }

  /** Uploads every file in the input and puts its id in its place. */
  async #stored(value: unknown, signal?: AbortSignal): Promise<unknown> {
    if (value instanceof Blob) {
      const { id } = await this.#upload(value, signal);
      return value instanceof File ? { id, name: value.name } : { id };
    }
    if (Array.isArray(value)) return Promise.all(value.map((v) => this.#stored(v, signal)));
    if (value === null || typeof value !== 'object') return value;
    const fields = Object.entries(value).map(async ([name, v]) => [name, await this.#stored(v, signal)] as const);
    return Object.fromEntries(await Promise.all(fields));
  }

  async #upload(file: Blob, signal?: AbortSignal): Promise<{ id: string }> {
    const body = new FormData();
    body.set('file', file);
    return (await this.#send('POST', '/v1/media', { body, signal })).json();
  }

  async #send(method: string, path: string, { headers, body, signal }: { headers?: Record<string, string>; body?: BodyInit; signal?: AbortSignal }): Promise<Response> {
    const answer = await fetch(this.#url + path, {
      method,
      headers: { ...headers, authorization: `Bearer ${this.#key}` },
      body: body ?? null,
      signal: signal ?? null,
    });
    if (answer.ok) return answer;
    const text = await answer.text();
    let error: { code?: string; message?: string } = {};
    try {
      error = JSON.parse(text).error ?? {};
    } catch {
      // A proxy in front of the gateway answers with a page of its own.
    }
    throw new WavePostError(answer.status, error.code ?? `HTTP_${answer.status}`, error.message ?? (text.slice(0, 200) || answer.statusText));
  }
}

function query(fields: Fields): string {
  const given = Object.entries(fields).filter(([, v]) => v !== undefined && v !== null);
  return given.length ? `?${new URLSearchParams(given.map(([name, v]) => [name, String(v)]))}` : '';
}

/**
 * The event in a request to your webhook, or null when the signature is wrong or older than five minutes.
 * `body` has to be the body as it arrived, before anything parsed it.
 */
export async function readWebhook(
  body: string | Uint8Array,
  headers: Headers | Record<string, string | string[] | undefined>,
  secret: string,
): Promise<WebhookEvent | null> {
  const header = (name: string) => String((headers instanceof Headers ? headers.get(name) : headers[name]) ?? '');
  const bytes = (text: string) => new TextEncoder().encode(text);
  const at = header('x-webhook-timestamp');
  const hex = /^sha256=((?:[0-9a-f]{2}){32})$/.exec(header('x-webhook-signature-256'))?.[1];
  if (!hex || !at || !(Math.abs(Date.now() / 1000 - Number(at)) <= 300)) return null;
  const content = typeof body === 'string' ? bytes(body) : body;
  const signed = new Uint8Array(at.length + 1 + content.length);
  signed.set(bytes(`${at}.`));
  signed.set(content, at.length + 1);
  const key = await crypto.subtle.importKey('raw', bytes(secret), { name: 'HMAC', hash: 'SHA-256' }, false, ['verify']);
  const given = Uint8Array.from(hex.match(/../g)!, (pair) => Number.parseInt(pair, 16));
  if (!(await crypto.subtle.verify('HMAC', key, given, signed))) return null;
  return JSON.parse(new TextDecoder().decode(content));
}
