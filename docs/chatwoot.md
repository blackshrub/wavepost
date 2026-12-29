# Chatwoot

Your team can answer from [Chatwoot](https://www.chatwoot.com). Open a number in the dashboard and choose **Connect Chatwoot**, or send
this:

```sh
curl -X PATCH localhost:3000/v1/devices/main/chatwoot -H "Authorization: Bearer $KEY" -H 'Content-Type: application/json' \
  -d '{"url": "https://chat.example.com", "account_id": 1, "token": "your access token", "gateway": "https://whatsapp.example.com"}'
```

WavePost makes the inbox and points it at `gateway`, the address where Chatwoot reaches this server. Chatwoot refuses addresses in a private
network unless its own setting `SAFE_FETCH_ALLOW_PRIVATE_NETWORK` is `true`.

- Every person and every group becomes one conversation, with files, replies, edits and deleted messages.
- What an agent writes goes out once, also when Chatwoot asks twice. When WhatsApp refuses it, the agent sees why at that message.
- The ticks of WhatsApp show up in Chatwoot.
- When Chatwoot is away, messages wait and arrive in order.
- `POST /v1/devices/main/chatwoot/history` brings the messages of up to 365 days, with a line above each day.
- Contacts come with their name, number and picture, and keep up when those change. Brazilian, Mexican and Argentine numbers that are
  written in two ways stay one contact.
- Quotes, forwarded messages, missed calls, pinned messages and the ad a customer came from are all in the conversation.
- An answer marks the chat as read on the phone. When the number is offline, the agent gets a private note that the answer waits.
- When WhatsApp has ended the link of a number, that note can hold a link to link it again, and the agent hears when that worked. You turn
  this on, because everybody who reads the note can use it.
- You choose whether answers carry the name of the agent, links get a preview, and messages from the phone come in as private notes.
- In a group, agents read names instead of numbers, and `@Ana` in an answer mentions Ana on WhatsApp.
- An answer from the phone marks the conversation as read in Chatwoot.
- `language` chooses what the agents read from the gateway itself, such as "This message was deleted on WhatsApp": English, Indonesian,
  Portuguese or Spanish.
- Every message webhook has `chatwoot.conversation_id`, so your bot knows which conversation it is in.

The `CHATWOOT_` settings of GOWA work here too, so an `.env` that you already have can stay as it is.
