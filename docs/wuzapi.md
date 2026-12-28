# WuzAPI parity

Change the address in your app and it goes on. There is nothing to put behind it: the `token` header tells WavePost that WuzAPI's form is meant.
72 routes of WuzAPI answer the way they do there, and webhooks arrive in its form.
A line is ticked when a test calls it and compares the answer with the source of WuzAPI.
[Every other route and what to use for it](switch/wuzapi.md). [Move your numbers without a new QR code](move.md).

## What stays the same

- The `token` header, or `?token=` in the address. A number you moved here keeps its token.
- Fields with or without capitals: `Phone` and `phone` are the same.
- Answers with `code`, `data` and `success`, and errors with the same status.
- Webhooks: a form with `jsonData`, `userID` and `instanceName`, signed with `x-hmac-signature`. Files come along as `base64`.

## What differs

- The admin token is a key of WavePost. Make one with the permission `admin` under API keys in the dashboard, and send it in `Authorization` as before.
- `WEBHOOK_FORMAT=json` works for new webhooks. A number you moved here keeps the form it had.
- The id of a message has the form WhatsApp gives it, `3EB0…`. With another in `Id` the answer holds the one that counts, and a repeated request goes out once.
- New chats go out at a limited pace. [Change the limit](keep-your-number.md) when your numbers are used to more.
- `PairSuccess`, `HistorySync` and `KeepAliveTimeout` are not sent. `Connected` tells you that a number is linked.
- Files stay on your server. WuzAPI's S3 routes have no counterpart: [set S3 once](settings.md#files-in-a-bucket) for all numbers.

## messages (15)

- [x] `POST /chat/send/text` Send a text
- [x] `POST /chat/send/image` Send a picture
- [x] `POST /chat/send/audio` Send a voice note, or sound with `PTT` off
- [x] `POST /chat/send/voice` Send a voice note
- [x] `POST /chat/send/document` Send a document
- [x] `POST /chat/send/video` Send a video
- [x] `POST /chat/send/sticker` Send a sticker
- [x] `POST /chat/send/location` Send a place
- [x] `POST /chat/send/contact` Send a contact
- [x] `POST /chat/send/list` Send a list
- [x] `POST /chat/send/buttons` Send buttons
- [x] `POST /chat/send/edit` Change a message you sent
- [x] `POST /chat/send/poll` Send a poll
- [x] `POST /chat/react` React to a message
- [x] `POST /chat/delete` Delete a message

## chats (5)

- [x] `POST /chat/markread` Mark messages as read
- [x] `POST /chat/markplayed` Mark voice notes as played
- [x] `POST /chat/presence` Show that you type or record
- [x] `POST /chat/archive` Archive a chat, or take it back
- [x] `GET /chat/history` Read a chat

## files (5)

- [x] `POST /chat/downloadimage` Get a picture
- [x] `POST /chat/downloadvideo` Get a video
- [x] `POST /chat/downloadaudio` Get sound
- [x] `POST /chat/downloaddocument` Get a document
- [x] `POST /chat/downloadsticker` Get a sticker

## people (11)

- [x] `POST /user/check` See whether numbers are on WhatsApp
- [x] `POST /user/info` Read about people
- [x] `POST /user/avatar` Get a picture
- [x] `GET /user/contacts` List the contacts
- [x] `GET /user/lid/{jid}` Get the LID of a number
- [x] `POST /user/presence` Be online or offline
- [x] `POST /user/block` Block somebody
- [x] `POST /user/unblock` Unblock somebody
- [x] `GET /user/blocklist` List who is blocked
- [x] `POST /status/set/text` Change the text below your name
- [x] `POST /call/reject` Reject a call

## groups (15)

- [x] `GET /group/list` List the groups
- [x] `GET /group/info` Read a group with its members
- [x] `GET /group/invitelink` Get the invite link
- [x] `POST /group/create` Make a group
- [x] `POST /group/inviteinfo` Look at a group behind an invite
- [x] `POST /group/join` Join with an invite
- [x] `POST /group/leave` Leave
- [x] `POST /group/name` Rename it
- [x] `POST /group/topic` Change the description
- [x] `POST /group/photo/remove` Remove the picture
- [x] `POST /group/announce` Let only admins write
- [x] `POST /group/locked` Let only admins change the group
- [x] `POST /group/ephemeral` Set disappearing messages
- [x] `POST /group/updateparticipants` Add, remove, promote or demote members
- [x] `POST /group/photo` Set the picture

## session (10)

- [x] `POST /session/connect` Start the number
- [x] `POST /session/disconnect` Stop it and keep the link
- [x] `POST /session/logout` Unlink the number
- [x] `GET /session/status` Read how it is doing
- [x] `GET /session/qr` Get the QR code
- [x] `POST /session/pairphone` Get a pairing code
- [x] `POST /session/proxy` Choose its proxy
- [x] `POST /session/hmac/config` Set the key that signs webhooks
- [x] `GET /session/hmac/config` See whether a key is set
- [x] `DELETE /session/hmac/config` Remove the key

## webhook (4)

- [x] `GET /webhook` Read the webhook
- [x] `POST /webhook` Set the webhook
- [x] `PUT /webhook` Change it
- [x] `DELETE /webhook` Remove it

## admin (7)

- [x] `GET /admin/users` List the users
- [x] `POST /admin/users` Make a user
- [x] `GET /admin/users/{id}` Read one user
- [x] `PUT /admin/users/{id}` Change its webhook, events or proxy
- [x] `DELETE /admin/users/{id}` Delete a user
- [x] `DELETE /admin/users/{id}/full` Delete a user with its files
- [x] `DELETE /admin/users/{id}/preserve-devices` Delete a user and leave the phone linked
