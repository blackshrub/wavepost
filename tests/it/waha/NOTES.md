# WAHA 2026.11.1, read from the source

contract.json holds the paths and the answers, events.json the webhooks. Both follow the engine NOWEB, whose answers
hold the message as WhatsApp's web client knows it. `name?` is a field that can be missing or null.

- Sending answers with the message itself. `id` (`true_447700900123@c.us_3EB0…`) and `_data` stand at its top, so a
  client that reads `id` finds it whichever engine it was written for.
- Without a connection every path that needs WhatsApp answers 422 with `status` and `expected`.
- An unknown session is 422 when something is sent, and 404 under `/api/sessions/{session}`.
- Pictures (`/auth/qr`, `/screenshot`) come as PNG. With `Accept: application/json` they come as `{mimetype, data}`.
- `hmac` of a webhook is never told, because a key that has been saved is not shown again.
- `X-Webhook-Hmac` is the SHA-512 of the body with the key, in hex. `X-Webhook-Timestamp` counts in milliseconds.
