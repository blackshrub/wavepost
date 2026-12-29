# Numbers on the official API

A device is a phone you linked, or a number on Meta's own WhatsApp Business Platform, which most people call the Cloud API. **Your program does not
see the difference.** It sends with the same routes, gets the same events and webhooks, and the queue, the bots, Chatwoot, blasts, templates of
your own and the dashboard work as before. One gateway can hold both kinds side by side.

[When a number belongs there](keep-your-number.md#when-to-use-the-official-cloud-api) is on the page about keeping your number.

Not sure which of the two you need? [Both ways, side by side](whatsapp-api.md).

## Connect a number

In the dashboard, press **Link a number**, then **Use Meta’s official API or your own program**. With the API it goes like this.

You need four things from [Meta's dashboard](https://developers.facebook.com/apps): the token of a system user with the rights
`whatsapp_business_messaging` and `whatsapp_business_management`, the id of the phone number, the id of the WhatsApp Business account, and the
secret of your app. Make a device, then give it the account:

```sh
curl -X POST http://localhost:3000/v1/devices -H "Authorization: Bearer $KEY" \
  -H 'Content-Type: application/json' -d '{"id": "support"}'

curl -X PUT http://localhost:3000/v1/devices/support/cloud -H "Authorization: Bearer $KEY" \
  -H 'Content-Type: application/json' -d '{
    "token": "EAAG...",
    "phone_number_id": "106540352242922",
    "account_id": "102290129340398",
    "app_secret": "...",
    "gateway": "https://whatsapp.example.com"
  }'
```

WavePost asks Meta about the number before it keeps anything, so a wrong token is refused at once. `gateway` is the address where Meta reaches this
gateway from the internet. With it, WavePost points the webhook of this one number here by itself. Without it, enter `webhook` and `verify_token` from
the answer in Meta's dashboard. The field `todo` in the answer says what is left to do, and `connection` of the device is `cloud`.

All numbers share one address, `/cloud/webhook`. Every call has to carry the signature made with your app secret, and Meta gets its 200 only when
the message is on the disk. When WavePost is down, Meta keeps the message and knocks again.

## Send

The routes are the ones you know. Two kinds of message exist only here:

- **A template** that Meta approved, with `POST /v1/devices/{device}/messages/template`. It is the only message that may begin a conversation, or go out more
  than 24 hours after the person wrote last.
- **A flow**, a form inside WhatsApp, with `POST /v1/devices/{device}/messages/flow`.

```sh
curl -X POST http://localhost:3000/v1/devices/support/messages/template -H "Authorization: Bearer $KEY" \
  -H 'Content-Type: application/json' -d '{
    "to": "+447700900123", "name": "order_ready", "language": "en",
    "components": [{"type": "body", "parameters": [{"type": "text", "text": "Ben"}]}]
  }'
```

**No message goes out twice.** WavePost writes down that it is about to ask Meta before it asks. When the connection breaks and nobody knows whether Meta
took the message, it ends as `CLOUD_NO_ANSWER` and is not sent again by itself. When Meta is only busy, it is.

Meta can also take a message and report later that it did not arrive. Then its state goes from `accepted` to `failed`, with the reason:

| Code | What happened |
| --- | --- |
| `CLOUD_WINDOW_CLOSED` | The person wrote more than 24 hours ago. Send a template |
| `CLOUD_TEMPLATE_WRONG` | The template does not exist in this language, is paused, or its fields do not fit |
| `CLOUD_HELD_BY_META` | Meta chose not to deliver this advertising to this person now |
| `CLOUD_OPTED_OUT` | The person asked for no more advertising from you |
| `CLOUD_PAYMENT_MISSING` | The account has no valid way to pay |
| `CLOUD_NO_ANSWER` | The connection broke. Look in the chat before you send it again |

Limits for new chats that protect a linked phone do not apply here, because Meta counts them itself. A limit you set on the device does.

## Everything around a number

Under `/v1/devices/{device}/cloud` you find templates, flows with their screens and figures, QR codes, media, the shop, the registration with its PIN, and
statistics. The names begin with `cloud.` in the [description](first-steps.md). What Meta says that is no message, such as a template that was
approved, comes as the event [`cloud.news`](events.md#cloudnews).

**Anything else Meta offers** goes through `POST /v1/devices/{device}/cloud/graph`. It takes any path of the Graph API, adds the token, and never shows it:

```json
{ "method": "GET", "path": "{account}/assigned_users", "query": { "business": "1234567890" } }
```

**Forms with their own server.** `PUT /v1/devices/{device}/cloud/flow-endpoint` makes the key, gives its public half to Meta, and opens and seals each question. Your
address gets plain JSON and answers with the next screen.

## What only a linked phone can do

On an official number WavePost sends no polls, status posts or messages in channels, takes no part in groups, makes no calls, and cannot edit a
message or take one back. Such a request gets status 422 with `NOT_ON_CLOUD_API` at once, and nothing waits in the queue.

## The WhatsApp Business app and the official API on one number

Meta calls this coexistence: the shop goes on writing in the app on its phone while programs use the official API. Two things follow for WavePost.

- **Connected as an official number**, what somebody writes in the app comes in as a message of your own and stands in the same chat. Tick
  `smb_message_echoes` in the webhook settings of your Meta app for that
- **Linked by QR code**, the number may be on both. When a number joins the official API, Meta
  [ends all its linked devices once](https://developers.facebook.com/documentation/business-messaging/whatsapp/embedded-signup/onboarding-business-app-users#linked-devices),
  and they can be linked again afterwards. WavePost tells you with `device.logged_out` that this happened. Scan a new code and it goes on with the
  same chats

We read this in Meta's documents and tried the messages from the app against a pretend Meta. We have no number of our own that is on both.
