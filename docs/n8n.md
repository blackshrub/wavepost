# WhatsApp in n8n without a business account

The WhatsApp node that comes with n8n speaks to Meta's Cloud API, so it wants a business account and approved templates. The nodes of WavePost use
the phone you have: scan a QR code once, and your workflows send and receive. Personal numbers and groups work too.

## Set it up

1. **Run WavePost** next to n8n: [install it](install.md) and link a number. To try it without a phone, start it with `--demo`.
2. **Add the nodes.** In n8n open **Settings**, **Community nodes**, **Install**, and enter `n8n-nodes-wavepost`.
3. **Connect them.** In WavePost make a key under **Keys** with `read`, `send` and `manage`. In n8n add a credential of the type **WavePost API**
   with the address of WavePost and that key.

Both in Docker? Then `localhost` is n8n itself. Put them in one network and use the name of the container, such as `http://wavepost:3000`.
For the trigger, `WEBHOOK_URL` of n8n has to be an address that WavePost can open.

## Answer a message

Copy this and paste it onto the canvas of n8n. It answers everybody who asks for the opening hours. Choose your credential in both nodes of WavePost.

```json
{
  "nodes": [
    {
      "id": "c0a7d9e2-3b51-4f6c-8e14-6d2f90b7a5c1", "name": "Message comes in", "type": "n8n-nodes-wavepost.wavepostTrigger", "typeVersion": 1, "position": [0, 0],
      "webhookId": "5f0c2b1e-7a43-4c58-9d3e-2b6f1a8c4e70",
      "parameters": { "events": ["message"], "options": { "skip_own": true, "skip_groups": true } }
    },
    {
      "id": "7e4b1f38-92cd-4a07-b6f5-1c83e5d0a942", "name": "Asks for the hours", "type": "n8n-nodes-base.if", "typeVersion": 2, "position": [220, 0],
      "parameters": {
        "conditions": {
          "options": { "caseSensitive": false, "leftValue": "", "typeValidation": "loose" },
          "combinator": "and",
          "conditions": [
            { "id": "c1", "leftValue": "={{ $json.payload.body }}", "rightValue": "open", "operator": { "type": "string", "operation": "contains" } }
          ]
        }
      }
    },
    {
      "id": "e93d5c60-1f7a-4b28-a4d9-58b0c6e2f713", "name": "Answer", "type": "n8n-nodes-wavepost.wavepost", "typeVersion": 1, "position": [440, 0],
      "parameters": {
        "resource": "messages", "operation": "messages_send_text",
        "device": { "__rl": true, "mode": "id", "value": "={{ $json.device_id }}" },
        "to": "={{ $json.payload.from }}", "text": "Monday to Saturday, from 9 to 5."
      }
    }
  ],
  "connections": {
    "Message comes in": { "main": [[{ "node": "Asks for the hours", "type": "main", "index": 0 }]] },
    "Asks for the hours": { "main": [[{ "node": "Answer", "type": "main", "index": 0 }]] }
  }
}
```

## Ask, and wait for the answer

**Send and Wait for the Answer** is a step of the WavePost node. It asks a person something and holds the workflow until they write back or pick one of
your choices, for minutes or for days. The next step gets `answered`, `text` and `picked`. Good for "Can you come on Friday?" and for a yes before
something is paid.

## Let an AI agent use WhatsApp

The WavePost node can be a tool of the AI Agent node, so the agent looks up a chat or sends a message by itself. To read each message before it
goes out, give the key `approval` ([AI agents](ai-agents.md)).

## Good to know

- Never let an answer hold the word that starts it. Two bots that write to each other would go on for ever.
- When n8n runs a step again, the message still goes out once.
- The trigger registers itself in WavePost and leaves when you turn the workflow off. A request without the right signature is refused.
- **File** takes the name of a binary field such as `data`, or an address on the web.
- New chats are held back at first, so that the number is not taken for spam. [How that works](keep-your-number.md).
- Coming from the nodes of Evolution API or WAHA? [Every route of theirs and the one to call here](routes.md).
- Tested with n8n 3.7. The source is in [`integrations/n8n`](../integrations/n8n).
