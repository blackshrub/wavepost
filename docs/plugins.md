# Plugins

A plugin is one JavaScript file that runs inside WavePost. It hears the events it names, and it can use the operations you allow. You need no Node and no second server.

Install one from the catalog with `POST /v1/plugins`:

```json
{ "from": "forward-to-group", "settings": { "words": "refund, broken", "group": "120363000000000001@g.us" } }
```

`GET /v1/plugins/catalog` lists the plugins that come with WavePost and their settings. For your own plugin, send the file as text in `source` instead of `from`.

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

export async function on(event, wavepost) {
  if (event.data.is_from_me || !event.data.new_chat) return;
  await wavepost.call("messages.send_text", { to: event.data.chat_id, text: wavepost.settings.text });
}
```

`event` has the form of the [live events](events.md): `event.event` is the name, `event.device` the number, and `event.data` holds the fields. While a field with `must` is empty, the plugin does nothing.

The `kind` of a field says which values fit. WavePost refuses the others when somebody installs the plugin or changes its settings, and the dashboard shows the reason beside the field.

| Kind | What your plugin gets |
| --- | --- |
| `text` | Any text |
| `secret` | A text that nobody can read again after it is saved |
| `number` | A number |
| `yes_no` | `true` or `false` |
| `choice` | One of the texts in `choices` |
| `zone` | A time zone, such as `Europe/London` |
| `days` | Days of the week in one text, such as `mon, tue, fri` |
| `dates` | Dates in one text, such as `2027-01-01, 2027-03-10` |
| `time` | A time of day, such as `08:30` |
| `group` | The address of a group, which ends in `@g.us` |
| `url` | A web address that starts with `https://` or `http://` |

| In your plugin | What it does |
| --- | --- |
| `wavepost.settings` | The values of your fields |
| `await wavepost.call(operation, input)` | Runs any operation of the API, such as `messages.send_text`. Without a `device` it uses the one of the event |
| `await wavepost.fetch(url, { method, headers, body })` | Asks another server. The answer has `ok`, `status`, `headers`, `body`, `text()` and `json()` |
| `await wavepost.keep(name, value)` | Keeps a value for later. `null` removes it |
| `await wavepost.kept(name)` | Gives it back, or `null` |
| `await wavepost.time("Europe/London")` | The time there, such as `2026-12-27T14:05:00` |
| `console.log(...)` | Writes a line that `GET /v1/plugins/{id}/log` shows. The last 50 lines stay until WavePost restarts |

Every event starts the file again, so variables do not last. Use `wavepost.keep` for that. There are no timers, no imports, no files and no `Intl`.

## What it may do

A new plugin can read and send. Give it other `permissions`, the same ones as an API key has, or limit it to one `device`. The log of who did what names the plugin.

`WAVEPOST_CALL_INSIDE=no` keeps `wavepost.fetch` out of your own network too.

## Limits

One event may use 5 seconds of the processor, 32 MB of memory and a minute in all. A request to another server may take 20 seconds and bring 2 MB. A plugin can keep 1 MB.

A plugin works on one event at a time, and 200 more can wait. Further events are dropped, and the log says how many. When a run fails, `last_error` says why. It becomes empty when somebody saves the settings, or when a later run ends well after it used `wavepost`. `sent` counts the messages the plugin has sent.

After 20 failures in a row WavePost pauses the plugin, and `paused_because` tells you why. Let it go on with `PATCH /v1/plugins/{id}` and `{ "paused": false }`.

To install a newer version, send it with the same `id`. The settings stay.
