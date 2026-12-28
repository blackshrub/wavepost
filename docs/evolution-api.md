# Evolution API parity

Change the address in your app and it goes on: 38 of the 209 routes of Evolution API answer here the way version 2.3.8 does, and webhooks arrive in its form.
A line is ticked when a test calls it and compares the answer with the source of Evolution API.
[Every other route and what to use for it](switch/evolution-api.md). [Move your numbers without a new QR code](move.md).

## What stays the same

- The `apikey` header. The token of an instance opens that instance, and a WavePost key with every permission does what the global key did.
- The name of an instance. It is the id of the device here.
- Errors, with the same status and the same place for the message.
- Webhooks: `MESSAGES_UPSERT`, `CONNECTION_UPDATE` and 17 others, `webhookByEvents`, `webhookBase64`, your own headers, and `apikey` and `server_url` in every event.

## What differs

- A webhook is tried for hours, not ten times. It can come twice, so look at `data.key.id`.
- New chats go out at a limited pace. [Change the limit](keep-your-number.md) when your numbers are used to more.
- `POST /instance/create` makes numbers that are linked by QR code or pairing code. A number of the official API is added [this way](official-api.md).
- `jwt_key` among the headers is not used: [WavePost signs every event](webhooks.md) instead.
- An instance has one id, its name. `instanceId` holds that name too.

## message (10)

- [x] `POST /message/sendText/{instanceName}` Send a text
- [x] `POST /message/sendMedia/{instanceName}` Send a picture, video, sound or document
- [x] `POST /message/sendWhatsAppAudio/{instanceName}` Send a voice note
- [x] `POST /message/sendSticker/{instanceName}` Send a sticker
- [x] `POST /message/sendLocation/{instanceName}` Send a place
- [x] `POST /message/sendContact/{instanceName}` Send contact cards
- [x] `POST /message/sendReaction/{instanceName}` React to a message
- [x] `POST /message/sendPoll/{instanceName}` Send a poll
- [x] `POST /message/sendList/{instanceName}` Send a list
- [x] `POST /message/sendButtons/{instanceName}` Send buttons, also Pix

## instance (8)

- [x] `POST /instance/create` Make an instance
- [x] `GET /instance/connect/{instanceName}` Get the QR code or the pairing code
- [x] `GET /instance/connectionState/{instanceName}` See whether a number is connected
- [x] `GET /instance/fetchInstances` List the instances
- [x] `POST /instance/restart/{instanceName}` Connect again
- [x] `DELETE /instance/logout/{instanceName}` Unlink the number
- [x] `DELETE /instance/delete/{instanceName}` Delete the instance
- [x] `POST /instance/setPresence/{instanceName}` Be online or offline

## webhook (2)

- [x] `POST /webhook/set/{instanceName}` Set the webhook
- [x] `GET /webhook/find/{instanceName}` Read the webhook

## settings (2)

- [x] `POST /settings/set/{instanceName}` Change how the number behaves
- [x] `GET /settings/find/{instanceName}` Read how the number behaves

## chat (10)

- [x] `POST /chat/whatsappNumbers/{instanceName}` See which numbers are on WhatsApp
- [x] `POST /chat/findChats/{instanceName}` List the chats
- [x] `POST /chat/findMessages/{instanceName}` Search the messages
- [x] `POST /chat/findContacts/{instanceName}` List the contacts
- [x] `POST /chat/markMessageAsRead/{instanceName}` Mark messages as read
- [x] `POST /chat/sendPresence/{instanceName}` Show that you are typing or recording
- [x] `POST /chat/getBase64FromMediaMessage/{instanceName}` Get the file of a message
- [x] `DELETE /chat/deleteMessageForEveryone/{instanceName}` Delete a message for everyone
- [x] `POST /chat/updateMessage/{instanceName}` Change a message that was sent
- [x] `POST /chat/fetchProfilePictureUrl/{instanceName}` Get the profile picture

## group (5)

- [x] `POST /group/create/{instanceName}` Make a group
- [x] `GET /group/fetchAllGroups/{instanceName}` List the groups
- [x] `GET /group/participants/{instanceName}` List the people in a group
- [x] `GET /group/findGroupInfos/{instanceName}` Read a group
- [x] `POST /group/updateParticipant/{instanceName}` Add, remove, promote or demote people

## server (1)

- [x] `GET /` See that the server works
