# WAHA parity

Change the address in your app and it goes on: 79 routes of WAHA answer here the way version 2026.11.1 does, and webhooks arrive in its form.
A line is ticked when a test calls it and compares the answer with the source of WAHA.
[Every other route and what to use for it](switch/waha.md). [Move your numbers without a new QR code](move.md).

## What stays the same

- The `X-Api-Key` header, and the name of a session. It is the id of the device here.
- The form of ids: `447700900123@c.us` for a chat, `true_447700900123@c.us_3EB0…` for a message.
- Errors, with the same status and the same words. A session that is not connected answers 422 with its `status`.
- Webhooks: `message`, `message.any`, `session.status` and 20 others, several for one session, with `metadata`, `customHeaders`, `retries` and the same `X-Webhook-Hmac`.

## What differs

- Answers have the form of its engine NOWEB, with the `id` of the message in front whichever engine you used.
- A webhook can come twice, so look at `id`. Without `retries` it is tried for hours.
- New chats go out at a limited pace. [Change the limit](keep-your-number.md) when your numbers are used to more.
- The file of a message is fetched with your API key, from the address in `media.url`.
- The key of a webhook is not shown again after you saved it.
- The events `engine.event`, `event.response` and those of the parts of WAHA that have no counterpart here do not come.

## sending (20)

- [x] `GET /api/sendText` Send a text by an address alone
- [x] `POST /api/sendText` Send a text
- [x] `POST /api/reply` Answer a message
- [x] `POST /api/sendImage` Send a picture
- [x] `POST /api/sendFile` Send a document
- [x] `POST /api/sendVoice` Send a voice note
- [x] `POST /api/sendVideo` Send a video, also a round one
- [x] `POST /api/sendSticker` Send a sticker
- [x] `POST /api/sendLocation` Send a place
- [x] `POST /api/sendContactVcard` Send contact cards
- [x] `POST /api/sendPoll` Send a poll
- [x] `POST /api/sendList` Send a list
- [x] `POST /api/sendButtons` Send buttons
- [x] `POST /api/sendLinkPreview` Send a link with a title
- [x] `POST /api/forwardMessage` Forward a message
- [x] `POST /api/sendSeen` Mark messages as read
- [x] `POST /api/startTyping` Show that you type
- [x] `POST /api/stopTyping` Stop showing it
- [x] `PUT /api/reaction` React to a message
- [x] `PUT /api/star` Star a message or take the star off

## sessions (17)

- [x] `GET /api/sessions/` List the sessions
- [x] `POST /api/sessions` Make a session
- [x] `POST /api/sessions/start/` Start one by its name, the old way
- [x] `POST /api/sessions/stop/` Stop one by its name
- [x] `POST /api/sessions/logout/` Remove one by its name
- [x] `GET /api/sessions/{session}` Read a session
- [x] `PUT /api/sessions/{session}` Change its webhooks, metadata and proxy
- [x] `DELETE /api/sessions/{session}` Delete it
- [x] `GET /api/sessions/{session}/me` See which number it is
- [x] `POST /api/sessions/{session}/start` Start it
- [x] `POST /api/sessions/{session}/stop` Stop it and keep the link
- [x] `POST /api/sessions/{session}/restart` Connect again
- [x] `POST /api/sessions/{session}/logout` Unlink the number
- [x] `GET /api/screenshot` Get the QR code while it waits for one
- [x] `GET /api/{session}/auth/qr` Get the QR code
- [x] `POST /api/{session}/auth/request-code` Get a pairing code
- [x] `GET /api/{session}/profile` Read the own profile

## chats (14)

- [x] `GET /api/messages` Read the messages of a chat, the old way
- [x] `GET /api/{session}/chats` List the chats
- [x] `GET /api/{session}/chats/overview` List them with picture and last message
- [x] `POST /api/{session}/chats/overview` The same for the chats you name
- [x] `DELETE /api/{session}/chats/{chatId}` Delete a chat
- [x] `GET /api/{session}/chats/{chatId}/picture` Get its picture
- [x] `POST /api/{session}/chats/{chatId}/archive` Archive it
- [x] `POST /api/{session}/chats/{chatId}/unarchive` Take it out of the archive
- [x] `POST /api/{session}/chats/{chatId}/unread` Mark it as unread
- [x] `GET /api/{session}/chats/{chatId}/messages` Read its messages
- [x] `POST /api/{session}/chats/{chatId}/messages/read` Mark its messages as read
- [x] `GET /api/{session}/chats/{chatId}/messages/{messageId}` Read one message
- [x] `PUT /api/{session}/chats/{chatId}/messages/{messageId}` Change a message you sent
- [x] `DELETE /api/{session}/chats/{chatId}/messages/{messageId}` Delete it for everyone

## people (12)

- [x] `POST /api/{session}/presence` Be online, offline, typing or recording
- [x] `POST /api/{session}/presence/{chatId}/subscribe` Hear when somebody is online
- [x] `GET /api/contacts/` Read a contact
- [x] `GET /api/contacts/all` List the contacts
- [x] `GET /api/contacts/check-exists` See whether a number is on WhatsApp
- [x] `GET /api/checkNumberStatus` The same at its older address
- [x] `GET /api/contacts/about` Read the about text
- [x] `GET /api/contacts/profile-picture` Get the picture
- [x] `POST /api/contacts/block` Block somebody
- [x] `POST /api/contacts/unblock` Unblock them
- [x] `GET /api/{session}/lids/{lid}` Find the number behind a hidden id
- [x] `GET /api/{session}/lids/pn/{phoneNumber}` Find the hidden id of a number

## groups (13)

- [x] `GET /api/{session}/groups` List the groups
- [x] `POST /api/{session}/groups` Make a group
- [x] `GET /api/{session}/groups/{id}` Read a group
- [x] `POST /api/{session}/groups/{id}/leave` Leave it
- [x] `PUT /api/{session}/groups/{id}/subject` Rename it
- [x] `PUT /api/{session}/groups/{id}/description` Change its description
- [x] `GET /api/{session}/groups/{id}/invite-code` Get the code of its invite link
- [x] `GET /api/{session}/groups/{id}/participants/` List its members
- [x] `GET /api/{session}/groups/{id}/participants/v2` List them with number and role
- [x] `POST /api/{session}/groups/{id}/participants/add` Add members
- [x] `POST /api/{session}/groups/{id}/participants/remove` Remove members
- [x] `POST /api/{session}/groups/{id}/admin/promote` Make members admins
- [x] `POST /api/{session}/groups/{id}/admin/demote` Take that role from them

## server (3)

- [x] `GET /ping` See whether the server answers
- [x] `GET /api/version` Read the version
- [x] `GET /api/server/version` The same at its newer address
