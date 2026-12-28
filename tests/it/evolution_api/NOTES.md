# Evolution API 2.3.8, read from the source

Baileys is 7.0.0-rc.9 (package.json:81). `wbs` = src/api/integrations/channel/whatsapp/whatsapp.baileys.service.ts, `ic` = src/api/controllers/instance.controller.ts. Paths without a folder are unique in src/.

## Who may ask
- The key comes in the header `apikey` only; without it: 401 (auth.guard.ts:12-16).
- The global key opens everything (auth.guard.ts:19). The token of an instance opens only paths with that name (auth.guard.ts:29-33).
- fetchInstances also takes an instance token and then lists only the instances with that token (auth.guard.ts:37, ic:405-417). instance/create needs the global key (auth.guard.ts:50).
- The existence of the instance is checked before the key (index.router.ts, `guards`): an unknown name answers 404 with any key.

## Errors
Shape: `{"status":400,"error":"Bad Request","response":{"message":[...]}}` (main.ts:110-116). `message` is a list when the source gives a text, else a string.
- Wrong or missing key: `{"status":401,"error":"Unauthorized","response":{"message":"Unauthorized"}}` (401.exception.ts:8)
- Unknown instance: `{"status":404,"error":"Not Found","response":{"message":["The \"x\" instance does not exist"]}}` (instance.guard.ts:36)
- fetchInstances with an unknown name: 404, `Instance "x" not found` (monitor.service.ts:91)
- Name in use: `{"status":403,"error":"Forbidden","response":{"message":["This name \"x\" is already in use."]}}` (instance.guard.ts:46)
- Number without WhatsApp: `{"status":400,"error":"Bad Request","response":{"message":[{"jid":"5511999999999@s.whatsapp.net","exists":false,"number":"5511999999999"}]}}` (wbs:2297-2298)
- Body refused by the schema: a list in a list, `"message":[["instance requires property \"text\""]]` (abstract.router.ts:59). Group paths give a flat list (abstract.router.ts:90,140). The words come from the package jsonschema, or from `description` in the schema.
- Unknown path: 404, `"message":["Cannot GET /x"]` (main.ts:124-130)
- Logout when not connected: 400, `The "x" instance is not connected` (ic:439-440)
- Sending when not connected: no check of its own. An error while the number is looked up (wbs:2295, outside the try) becomes 500 `Internal Server Error` with the text of the error as a string; an error while sending becomes 400 with `["Error: ..."]` (wbs:2558-2560). The text comes from Baileys: not found here.

## Numbers (createJid.ts)
- `:12` (device part) goes (36). With `@g.us`, `@s.whatsapp.net`, `@lid` or `@broadcast` the rest stays as it is (38-44).
- Spaces, `+`, `(`, `)` and all other non-digits go (46-59). With `-` and 24 characters or more, or with 18 digits or more, it is a group: `@g.us` (54-64).
- Mexico and Argentina (52, 54): with 13 digits the third digit goes (5-9).
- Brazil: 55 + area + one digit + 8 digits loses that one digit when the area is 31 or higher and the first of the 8 is 7 or higher; else it stays (18-27).
- Then WhatsApp is asked, and the answer decides: for Brazil with and without the 9, for Mexico with and without 1, for Argentina with and without 9 (wbs:3600-3640). `number` in the answer is what the caller wrote (wbs:3514-3522, 3645).

## Words
- Status: 0 ERROR, 1 PENDING, 2 SERVER_ACK, 3 DELIVERY_ACK, 4 READ, 5 PLAYED (renderStatus.ts:3-10), DELETED on deleting (wbs:1656, 3786). A received message without a status gets DELIVERY_ACK (wbs:4674). An unknown status in messages.update becomes SERVER_ACK (wbs:1618).
- messageType is the field name of the WhatsApp message (wbs:4653). Named in the source: imageMessage, documentMessage, audioMessage, videoMessage, stickerMessage, ptvMessage (wa.types.ts:137-144). `extendedTextMessage` becomes `conversation`, `documentWithCaptionMessage` becomes `documentMessage`, also inside a quoted message (wbs:4678-4699). Without a type: `unknown`. The full list is in Baileys: not found here.
- pushName of an own message without a name is `Você` (wbs:4658-4661).

## Options when sending (flat in the body, no `options` object)
- `delay`: milliseconds; shows "composing" and waits before sending, in steps of 20 s; the HTTP answer waits as well (wbs:2306-2337).
- `quoted`: `key.id` is required (message.schema.ts:50). Without `message` it is read from the database; when it is not there, the message goes out without a quote and without an error (wbs:2345-2351).
- `mentioned`: numbers, turned into jids; works in groups only (wbs:2360-2384). `mentionsEveryOne` wins over it (wbs:2375).
- `linkPreview`: only `false` changes something, it turns the preview off (wbs:2341).

## Surprises
- The schema names `everyOne` (message.schema.ts:80), the code reads `mentionsEveryOne` (wbs:2375): `everyOne` does nothing.
- An own error thrown inside a try and caught again reads `[object Object]`, as the exceptions are plain objects (400.exception.ts:5): sendPresence to an unknown number (wbs:2572, 2612), a missing group (wbs:2368, 2560), restart when closed (ic:355, 389).
- connect and restart answer 200 also when they fail: `{"error":true,"message":"..."}` (ic:342, 389). create with `qrcode` waits 5 s, connect 2 s (ic:155, 329).
- `destination` in a webhook never has the event name (webhook.controller.ts:98).
- The list of events has GROUP_UPDATE, the event is `groups.update`, looked up as GROUPS_UPDATE: an instance webhook never gets it (webhook.controller.ts:88,106, event.controller.ts `events`).
- With webhookBase64 the HTTP answer of a sent media message holds `message.base64` too: it is the same object (wbs:2524, 2545, 2557).
- markMessageAsRead skips `@lid` chats and still answers success (wbs:3680-3685).
- updateMessage compares seconds with milliseconds, so its limit of 15 minutes never applies (wbs:4176).
- The schema of create has flat webhook fields (`webhookUrl`), the answer reads `webhook.url` (instance.schema.ts, ic:173).

## Numbers of 64 bits
`fileLength` has the type `number|Long` in the source, and is text over HTTP: `"35561"`. Tried on 28 December 2026 with WAProto of Baileys 7.0.0-rc.9: `JSON.stringify` of a decoded `Message` gives `"fileLength":"35561"` and `mediaKey` as base64, also after the spread in `prepareMessage`.
