# AI agents

WavePost is an MCP server. Point any MCP client at it:

```json
{
  "mcpServers": {
    "wavepost": {
      "url": "http://localhost:3000/mcp",
      "headers": { "Authorization": "Bearer YOUR_KEY" }
    }
  }
}
```

A program that asks for a sign-in, as most chat programs with connectors do, needs only the address `https://wa.example.com/mcp`. It sends
you to the dashboard of your gateway. There you see who asks, choose the numbers and what it may do, and press Allow. It gets a key of its
own, which stands with the others under API keys and stops working the moment you take it away. This is OAuth 2.1 with PKCE, and the gateway
does all of it by itself.

A program that only starts others on the same computer gets the tools with a command. It takes the address and the key of
this installation, or `WAVEPOST_KEY` and the address of another one:

```json
{ "mcpServers": { "wavepost": { "command": "wavepost", "args": ["mcp", "https://wa.example.com"], "env": { "WAVEPOST_KEY": "YOUR_KEY" } } } }
```

Behind the address you choose what the agent gets: `/mcp?areas=messages,contacts` gives it fewer tools, and `&timezone=Europe/London` writes
every time the way people there read it. It looks at pictures and listens to voice notes with `messages_file`, and `events_list` with
`wait_seconds` waits for the next message. An answer that is too long for a model is cut, and says so.

An agent does not have to get your main key. This one can read and send on a single device, and nothing else:

```sh
curl -X POST localhost:3000/v1/keys -H "Authorization: Bearer $KEY" -H 'Content-Type: application/json' \
  -d '{"name": "agent", "permissions": ["read", "send"], "devices": ["main"]}'
```

Add `limits` when you do not want to trust it with the whole number:

```json
{
  "name": "agent",
  "permissions": ["read", "send"],
  "limits": {
    "only_to": ["+44 7700 900001", "120363025246125486@g.us"],
    "messages_per_day": 50,
    "hours": { "timezone": "Europe/London", "days": [1, 2, 3, 4, 5], "from": "08:00", "until": "17:00" },
    "approval": true
  }
}
```

`addresses` limits a key to where it may come from, such as `["203.0.113.7", "10.0.0.0/8"]`, and a key with the permission `files` downloads
files and does nothing else. `PATCH /v1/keys/{id}` changes a key that is in use, and its secret stays.

**Who did what?** `GET /v1/server/audit` lists each request that changed something in the last 90 days: when, with which key, from which
address, on which device, and whether it was refused.

With `approval`, each message waits until a person looks at it. Your webhook gets `message.needs_approval`, `GET /v1/approvals` lists what
waits, and `approve` or `refuse` on the message decides. Such a key cannot approve its own messages, start blasts or make calls, and an agent
does not even see those tools.
