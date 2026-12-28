# Buttons and lists

Each request goes to `/v1/devices/shop/messages/...` with your key, like the ones in [First steps](first-steps.md).

## Buttons

`POST .../messages/buttons`

```json
{
  "to": "6281200000001",
  "text": "Your table for four is free at 19:00.",
  "footer": "Warung Sari",
  "buttons": [
    { "type": "reply", "id": "yes", "text": "Book it" },
    { "type": "reply", "id": "no", "text": "Another time" },
    { "type": "url", "text": "See the menu", "url": "https://example.com/menu" }
  ]
}
```

| `type` | What a tap does | Needs |
| --- | --- | --- |
| `reply` | Sends an answer to you | `id`, `text` |
| `url` | Opens a page | `text`, `url` |
| `call` | Calls a number | `text`, `phone` |
| `copy` | Copies a code, such as a voucher | `text`, `code` |

1 to 10 buttons with up to 25 letters each. `title` and `file` put a headline or a picture, video or document above the text.

A message without a file takes one `copy` button. Phones show it as a card with the code, and WhatsApp on a computer as a button. In a
group everybody gets the card, so WavePost also writes the code under the text when it is not in there yet.

## A list

`POST .../messages/list`

```json
{
  "to": "6281200000001",
  "text": "What would you like to eat?",
  "button": "See the menu",
  "sections": [
    {
      "title": "Rice",
      "rows": [
        { "id": "nasgor", "title": "Fried rice", "description": "With egg, Rp 25.000" },
        { "id": "uduk", "title": "Coconut rice" }
      ]
    }
  ]
}
```

Up to 10 rows in all. A row has up to 24 letters, the button that opens the list up to 20.

## Cards side by side

`POST .../messages/carousel`

```json
{
  "to": "6281200000001",
  "text": "New this week",
  "cards": [
    {
      "file": { "url": "https://wavepost.dev/og.png" },
      "text": "Batik shirt",
      "buttons": [{ "type": "url", "text": "Order", "url": "https://example.com/1" }]
    },
    {
      "file": { "url": "https://wavepost.dev/og.png" },
      "text": "Batik scarf",
      "buttons": [{ "type": "url", "text": "Order", "url": "https://example.com/2" }]
    }
  ]
}
```

2 to 10 cards, each with an image or a video.

## The answer

A tap on a `reply` button or a row comes back as a message of the kind `choice`. It has the `id` you gave and the text people saw, and names the
message it belongs to. Compare the `id`, because the text changes with your wording.

## When every phone has to show it

WhatsApp gives buttons and lists to businesses on its official API first. It decides for each version of its app whether it draws them for
a linked device, and changes that without notice. On an iPhone with the WhatsApp of December 2026 we saw reply, link, call and copy buttons
and lists, also in a group, and a carousel. A Pix button did not show there; the number was not in Brazil. Three ways do not depend on it:

- **Numbers in the text.** "Reply 1 to book, 2 for another time." WavePost's bots do this by themselves.
- **A poll.** `POST .../messages/poll` with one choice. Every phone shows it, and `message.poll_vote` brings the answer.
- **A link** in a plain text.
