# OpenWA 0.42.0 (commit e16fa52), read from the source

Paths are in src/. `wd` = modules/webhook/webhook-delivery.service.ts, `ws` = modules/webhook/webhook.service.ts, `once` = modules/webhook/utils/deliver-once.ts, `sc` = modules/session/session-engine-controls.ts, `wi` = engine/interfaces/whatsapp-engine.interface.ts. "openapi" = openapi.json in the root of the project. The shapes in contract.json come from openapi.

## Key
- Header `X-API-Key: <key>`, or `Authorization: Bearer <key>`; X-API-Key wins (common/security/bearer-token.ts:24-27).
- No key: 401 `API key is required` (modules/auth/guards/api-key.guard.ts:118). Wrong key: 401 `Invalid API key` (modules/auth/auth.service.ts:776).
- A key with too low a role: 403 `Insufficient permissions. Required: <role>` (api-key.guard.ts:169). Keys may also be limited to sessions or chats, each with a 403 (api-key.guard.ts:246,315).

## Errors
Form of NestJS: `{"message":"...","error":"Not Found","statusCode":404}`; some add `code`.
- `message` is a list of texts when the body fails the check of its fields, else one text.
- An unknown field in a body is refused with 400, not ignored (config/app-validation.ts:27-30).
- Unknown session: 404 `Session with id '<id>' not found`; when the value is no UUID the text goes on `; session routes take the session id, not its name` (modules/session/session-id.pipe.ts:30-33).
- Id with other signs than letters, digits and hyphens: 400 (session-id.pipe.ts:18-22).
- Name in use: 409 `Session with name '<name>' already exists` (modules/session/session.service.ts:684,712).
- Session never started, or stopped: 400, not 409. Sending: `Session '<id>' is not active. Start the session first.` (modules/message/message.service.ts:1011). Session routes: `Session is not started. Call POST /sessions/:sessionId/start first.` (session.service.ts:1892,1928, sc:1076,1241).
- Started but not connected: 409 `Session is not connected. The WhatsApp client is not ready.` (common/errors/engine-not-ready.error.ts:14-21).
- Start twice: 400 `Session is already started` or `Session is already starting` (sc:527,552,597).
- Number without WhatsApp: 400 `WhatsApp could not resolve the recipient <chatId>. ...` (common/errors/recipient-unreachable.error.ts:23-32).
- Message not found: 404 `Message <id> not found in chat <chatId>` (common/errors/message-not-found.error.ts:14-18).
- Webhook not found: 404 `Webhook with id '<id>' not found` (ws:342,374).
- QR code not there yet, or already linked: 400 (openapi).
- Pace of sending exceeded: 429 (modules/message/send-pacing.service.ts:1537-1546); openapi does not list it.

## Session
- Paths take the `id` of the answer (a UUID), never the name. Ids kept by a restored backup may be other words (session-id.pipe.ts:8-13).
- Name: 3 to 50 of letters, digits, hyphen (modules/session/dto/create-session.dto.ts:22-25).
- Status words: created, initializing, qr_ready, authenticating, ready, disconnected, action_required, failed (openapi). Connected is `ready`.
- The status stands in GET /api/sessions/{sessionId}. GET /api/sessions/{sessionId}/status is something else: the status posts (stories) of contacts (openapi).
- There is no restart path; stop and start. `logout` unlinks the phone, `stop` does not.
- Create does not start. All paths begin with /api (config/app-validation.ts:116).

## Ids
- chatId needs the form `local@host` (modules/message/dto/send-message.dto.ts:67-68): a bare number is a 400. contacts/check/{number} and pairing-code take the bare number.
- Answers and events use the neutral form: `<digits>@c.us`, `<id>@g.us`, and `<id>@lid` when the number is not known (engine/identity/wa-id.ts:230-235).
- Message ids depend on the engine. whatsapp-web.js, the default (config/configuration.ts:260): `true_628123456789@c.us_3EB0123`, `false_` for received ones. Baileys (ENGINE_TYPE=baileys): the bare id, `3EB0...` (examples in openapi). Treat them as opaque.
- `waMessageId` in GET .../messages is the id of WhatsApp; `id` there is the key of the row.

## Sending
- 201 with `{messageId, timestamp}`; react, delete, edit, read and typing answer 200 (openapi).
- Header `Idempotency-Key` on the send paths: 422 `IDEMPOTENCY_KEY_REUSED` with another body, 409 `IDEMPOTENCY_KEY_IN_PROGRESS` while the first one runs (modules/message/idempotency/run-idempotent-send.ts:70-85).

## Webhooks
- Envelope: `{event, timestamp, sessionId, idempotencyKey, deliveryId, data}` (wd:60-67).
- Headers: X-OpenWA-Event, X-OpenWA-Idempotency-Key, X-OpenWA-Delivery-Id, X-OpenWA-Retry-Count (once:63-87).
- Signature: `X-OpenWA-Signature: sha256=<hex>`, HMAC-SHA256 of the raw body with the secret of the webhook, no timestamp in it (once:51-56). Without a secret the header is missing.
- idempotencyKey ends in `_<webhook id>`, so two webhooks get two keys for one event (wd:925).
- retryCount 0 to 5, 3 when left out (ws:248); first wait 5 s, then doubled (wd:2374-2383); limit of an answer 10 s (config/configuration.ts:301-302).
- events is `["message.received"]` when left out (ws:244); `*` means all.
- An address the server guards against (private networks): 400 (ws:215). Too many webhooks for one session: 400 (ws:236).
