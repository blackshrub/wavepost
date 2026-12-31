# Follow-ups

You sent a quote and hear nothing. Two days later a friendly question goes out by itself. When the person answers, the rest stays
unsent.

## In the dashboard

Open **Blasts**, then **Follow-ups**, and choose **New follow-up**. Write the first message, then the next one, and say how long to
wait between them. **Start for people** takes phone numbers or chats you pick.

You can also start one from two other places:

- a blast, under **And then**: it begins for each person who got the message
- an automatic reply, under **And then**: whoever asks for a price gets a reminder three days later

## Through the API

```sh
curl -X POST localhost:3000/v1/devices/main/follow-ups -H "Authorization: Bearer $KEY" -H 'Content-Type: application/json' -d '{
  "name": "After a quote",
  "steps": [
    { "after_seconds": 0, "content": { "type": "text", "text": "Hi {{name|there}}, here is your quote." } },
    { "after_seconds": 172800, "content": { "type": "text", "text": "Did you have a chance to look at it?" } }
  ]
}'
curl -X POST localhost:3000/v1/devices/main/follow-ups/ID/start -H "Authorization: Bearer $KEY" -H 'Content-Type: application/json' \
  -d '{ "people": [{ "to": "447700900123" }] }'
```

A step can be a picture, a file or anything else you can send. `{{name}}` is the name you know the person by, and `{{name|there}}`
says “there” when you know none. Give a person values of their own with `variables`.

`"follow_up": "ID"` in a [blast](features.md#what-you-can-build-with-it) or a rule starts it there.

## When it ends

| What happens | The state of the person |
| --- | --- |
| They write, react, vote or answer an event | `answered` |
| WhatsApp accepted the last message | `completed`, and `answered` when they still answer within 30 days |
| They ask for no more messages, such as with STOP | `opted_out` |
| You stop it for them | `stopped` |
| A message could not be sent | `failed`, with the reason |

Your program hears of it with the events [`follow_up.answered` and `follow_up.ended`](events.md).

## Good to know

- Messages wait for the [sending hours](settings.md) of the number, and go out with a few seconds between two people.
- While WhatsApp has yet to confirm a message, the person stays `waiting` with no `next_at`. Confirmation increases `sent` and starts the wait for the next step.
- Somebody who is in the middle of a follow-up does not get it twice. After it ended you can start it again.
- A change of the text counts for everyone who has not got that message yet.
- One follow-up has up to 20 messages, with a minute to a year between two.
