# Bots

Bring the bot you have. WavePost talks to it in its own form, and it answers the people who write to your number.

| Your bot | How it connects |
| --- | --- |
| [Typebot](https://typebot.io), [Dify](https://dify.ai), [Flowise](https://flowiseai.com), [Langflow](https://www.langflow.org), [n8n](https://n8n.io) | The address of the flow and its key |
| OpenAI and every service that speaks like it, such as Ollama, vLLM, Groq or OpenRouter | A model, your instructions, and tools that call your own system |
| Dialogflow, Voiceflow, Botpress, Rasa, Copilot Studio and Bot Framework over Direct Line, agents that speak A2A | The key or address that the service gives you |
| Your own program | One address. It gets the message as JSON and answers with text, files, choices or any other message |

<p align="center">
  <img src="images/bots.webp" width="100%" alt="The settings of a bakery's bot, and next to them a chat where somebody tries it: the bot offers three cakes and names the price">
</p>

**Try it before a customer does.** The dashboard has a chat with your bot. It follows the words, hours and choices you set, also the ones you
have not saved yet, and nothing goes out over WhatsApp.

**A person writes, and the bot stops.** An answer from the phone, the dashboard, Chatwoot or your program keeps the bot quiet in that chat for an
hour, or for as long as you choose. An answer the bot was still working on is not sent. The customer can ask for a person with a word, and
the bot can hand over by itself.

**Nobody is left waiting.** The first message gets an answer too, a flow that waits goes on by itself, and a message that came just before a
restart is answered after it. Voice messages become text, pictures reach the bot, and several short messages get one answer. When the
service fails, you see why, and the customer gets the words you wrote for that.

```sh
curl -X POST localhost:3000/v1/devices/main/bots -H "Authorization: Bearer $KEY" -H 'Content-Type: application/json' \
  -d '{"name": "Bakery", "service": {"type": "typebot", "url": "https://typebot.example.com", "typebot": "bakery"},
       "person_words": ["person"], "quiet_minutes_after_person": 60}'
```

`bots.start` begins a conversation from your side, and a schedule can do it every Monday at nine. Webhooks get `bot.started`, `bot.paused`,
`bot.resumed`, `bot.ended` and `bot.failed`.
