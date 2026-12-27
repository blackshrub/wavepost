# Plugins

A plugin is one JavaScript file that runs inside Wigwag. It hears the events it names, and it can use the operations you allow. You need no Node and no second server.

Install one from the catalog with `POST /v1/plugins`:

```json
{ "from": "forward-to-group", "settings": { "words": "refund, broken", "group": "120363000000000001@g.us" } }
```

`GET /v1/plugins/catalog` lists the plugins that come with Wigwag and their settings. For your own plugin, send the file as text in `source` instead of `from`.

## Write one

```js
export const plugin = {
  id: "greeter",
  name: "Greeter",
  about: "Greets everybody who writes for the first time.",
  version: "1.0.0",
  events: ["message"],
  fields: [{ name: "text", label: "Greeting", kind: "text", must: true }],
};

export async function on(event, wigwag) {
  if (event.data.is_from_me || !event.data.new_chat) return;
  await wigwag.call("messages.send_text", { to: event.data.chat_id, text: wigwag.settings.text });
}
```

`event` has the form of the [live events](events.md): `event.event` is the name, `event.device` the number, and `event.data` holds the fields. A field has the kind `text`, `secret`, `number`, `yes_no` or `choice`, and a choice lists its `choices`. While a field with `must` is empty, the plugin does nothing.

| In your plugin | What it does |
| --- | --- |
| `wigwag.settings` | The values of your fields |
| `await wigwag.call(operation, input)` | Runs any operation of the API, such as `messages.send_text`. Without a `device` it uses the one of the event |
| `await wigwag.fetch(url, { method, headers, body })` | Asks another server. The answer has `ok`, `status`, `headers`, `body`, `text()` and `json()` |
| `await wigwag.keep(name, value)` | Keeps a value for later. `null` removes it |
| `await wigwag.kept(name)` | Gives it back, or `null` |
| `await wigwag.time("Asia/Jakarta")` | The time there, such as `2026-12-27T14:05:00` |
| `console.log(...)` | Writes a line that `GET /v1/plugins/{id}/log` shows. The last 50 lines stay until Wigwag restarts |

Every event starts the file again, so variables do not last. Use `wigwag.keep` for that. There are no timers, no imports, no files and no `Intl`.

## What it may do

A new plugin can read and send. Give it other `permissions`, the same ones as an API key has, or limit it to one `device`. The log of who did what names the plugin.

`WIGWAG_CALL_INSIDE=no` keeps `wigwag.fetch` out of your own network too.

## Limits

One event may use 5 seconds of the processor, 32 MB of memory and a minute in all. A request to another server may take 20 seconds and bring 2 MB. A plugin can keep 1 MB.

A plugin works on one event at a time, and 200 more can wait. Further events are dropped, and the log says how many. After 20 failures in a row Wigwag pauses the plugin, and `paused_because` tells you why. Let it go on with `PATCH /v1/plugins/{id}` and `{ "paused": false }`.

To install a newer version, send it with the same `id`. The settings stay.
