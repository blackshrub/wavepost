# OpenWA parity

Change the address in your app and it goes on: put `/openwa` behind the one of WavePost, such as `https://gateway.example.com/openwa`.
45 routes of OpenWA answer there the way version 0.42.0 does, and webhooks arrive in its form.
A line is ticked when a test calls it and compares the answer with the source of OpenWA.
[Every other route and what to use for it](switch/openwa.md). [Move your numbers without a new QR code](move.md).

## What stays the same

- The `X-API-Key` header, or `Authorization: Bearer`.
- The id of a session. A number you moved here keeps the one it had. A new one is called by its name.
- The form of ids: `447700900123@c.us` for a person, `…@g.us` for a group.
- Errors, with the same status and the same words.
- Webhooks: `message.received`, `message.ack`, `session.status` and 22 others, with `X-OpenWA-Signature`, your own headers and `idempotencyKey`.

## What differs

- The address has `/openwa` in front of `/api`, because WAHA uses the same paths with other answers.
- API keys are new. OpenWA keeps only a print of the old ones.
- The id of a message is the one of WhatsApp, `3EB0…`, as with its engine Baileys. The longer form is taken too.
- New chats go out at a limited pace. [Change the limit](keep-your-number.md) when your numbers are used to more.
- `filters` of a webhook are refused. [Choose chats and kinds](webhooks.md) in WavePost instead.
- A field that OpenWA does not know is left aside, not refused.

## messages (16)

- [x] `POST /api/sessions/{sessionId}/messages/send-text` Send a text
- [x] `POST /api/sessions/{sessionId}/messages/send-image` Send a picture
- [x] `POST /api/sessions/{sessionId}/messages/send-video` Send a video
- [x] `POST /api/sessions/{sessionId}/messages/send-audio` Send sound, or a voice note with `ptt`
- [x] `POST /api/sessions/{sessionId}/messages/send-document` Send a document
- [x] `POST /api/sessions/{sessionId}/messages/send-sticker` Send a sticker
- [x] `POST /api/sessions/{sessionId}/messages/send-location` Send a place
- [x] `POST /api/sessions/{sessionId}/messages/send-contact` Send a contact
- [x] `POST /api/sessions/{sessionId}/messages/send-poll` Send a poll
- [x] `POST /api/sessions/{sessionId}/messages/reply` Answer a message
- [x] `POST /api/sessions/{sessionId}/messages/forward` Forward a message
- [x] `POST /api/sessions/{sessionId}/messages/react` React to a message
- [x] `POST /api/sessions/{sessionId}/messages/delete` Delete a message
- [x] `POST /api/sessions/{sessionId}/messages/edit` Change a message you sent
- [x] `GET /api/sessions/{sessionId}/messages` Search the messages
- [x] `GET /api/sessions/{sessionId}/messages/{chatId}/history` Read a chat

## sessions (10)

- [x] `GET /api/health` See whether the server answers
- [x] `POST /api/sessions` Make a session
- [x] `GET /api/sessions` List the sessions
- [x] `GET /api/sessions/{sessionId}` Read a session and its status
- [x] `DELETE /api/sessions/{sessionId}` Delete it
- [x] `POST /api/sessions/{sessionId}/start` Start it
- [x] `POST /api/sessions/{sessionId}/stop` Stop it and keep the link
- [x] `POST /api/sessions/{sessionId}/logout` Unlink the number
- [x] `GET /api/sessions/{sessionId}/qr` Get the QR code
- [x] `POST /api/sessions/{sessionId}/pairing-code` Get a pairing code

## webhooks (6)

- [x] `POST /api/sessions/{sessionId}/webhooks` Add a webhook
- [x] `GET /api/sessions/{sessionId}/webhooks` List the webhooks
- [x] `GET /api/sessions/{sessionId}/webhooks/{id}` Read one
- [x] `PUT /api/sessions/{sessionId}/webhooks/{id}` Change it
- [x] `DELETE /api/sessions/{sessionId}/webhooks/{id}` Delete it
- [x] `POST /api/sessions/{sessionId}/webhooks/{id}/test` Send a sample to it

## chats (3)

- [x] `GET /api/sessions/{sessionId}/chats` List the chats
- [x] `POST /api/sessions/{sessionId}/chats/read` Mark a chat as read
- [x] `POST /api/sessions/{sessionId}/chats/typing` Show that you type

## contacts (3)

- [x] `GET /api/sessions/{sessionId}/contacts` List the contacts
- [x] `GET /api/sessions/{sessionId}/contacts/check/{number}` See whether a number is on WhatsApp
- [x] `GET /api/sessions/{sessionId}/contacts/{contactId}/profile-picture` Get the picture

## groups (7)

- [x] `GET /api/sessions/{sessionId}/groups` List the groups
- [x] `GET /api/sessions/{sessionId}/groups/{groupId}` Read a group with its members
- [x] `POST /api/sessions/{sessionId}/groups` Make a group
- [x] `POST /api/sessions/{sessionId}/groups/{groupId}/participants` Add members
- [x] `DELETE /api/sessions/{sessionId}/groups/{groupId}/participants` Remove members
- [x] `POST /api/sessions/{sessionId}/groups/{groupId}/participants/promote` Make members admins
- [x] `POST /api/sessions/{sessionId}/groups/{groupId}/participants/demote` Take that role from them
