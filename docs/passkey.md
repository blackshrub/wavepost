# When WhatsApp asks for a passkey

WhatsApp asks some numbers for a passkey after the code was scanned. A browser uses that passkey only on a page of WhatsApp, so a gateway
cannot ask for it on its own page. The passkey helper is a small browser extension that does this step on `https://web.whatsapp.com`.

**What was tried:** the whole step runs in the tests, in Chrome, with a practice number and a test passkey that signs for `whatsapp.com`. It
has not been tried yet with an account that WhatsApp asked for a passkey. If you have one, please [tell us how it
went](https://github.com/blackshrub/wavepost/issues).

## Get the helper

It works in Chrome and Edge on a computer. It is not in their stores, so you add it from a folder, once for each browser:

1. Take the folder [`integrations/passkey-helper`](../integrations/passkey-helper/manifest.json) from the source of WavePost.
2. Open `chrome://extensions`, or `edge://extensions` in Edge.
3. Turn on **Developer mode**.
4. Choose **Load unpacked** and pick the folder.

## Link the number

1. Scan the code as usual, in the dashboard or on the page behind a link you sent.
2. When WhatsApp asks for a passkey, that page says so. Press **Open WhatsApp Web**.
3. A panel on WhatsApp Web shows who asks and which gateway it is. Press **Use my passkey**. The browser asks for your fingerprint, face or
   PIN, or shows a code for the phone that holds the passkey.
4. If WhatsApp wants it, compare the code in the panel with the one on your phone and press **The codes match**.

WhatsApp gives little time for this. If it ran out, get a new code and begin again.

## What the helper can reach

- It runs on `https://web.whatsapp.com` only, asks the browser for no other permission and loads no code from elsewhere.
- It does nothing until that page is opened with the address from the gateway. It takes the link out of the address at once, before WhatsApp's
  own page runs, and stores nothing.
- It talks only to the gateway named in that address. Read the name in the panel: whoever finishes this step can read your chats and send
  messages as you.
- The gateway must have an `https` address, or run on the same computer. Chrome may ask whether WhatsApp Web may reach devices on your network
  when the gateway is on it.

## For your own page

The link of [a link page](../README.md) is all it needs. Open
`https://web.whatsapp.com/#wavepost=` followed by `{"page": "https://gateway.example.com/link#CODE"}` in base64url. The gateway takes three
calls from that page, each a `POST` with `{"code": "CODE"}`:

| Address | What it does |
| --- | --- |
| `/link/now` | Tells how linking stands. `passkey` is `null`, or has a `status`, and with it `public_key`, `code` or `error` |
| `/link/passkey` | Takes what the browser signed, as `answer` |
| `/link/passkey/confirm` | Says that the codes match. Without a `code` there is nothing to compare |

They end with the link: once the number is linked, they answer `LINK_ENDED`. With a key, a program can do the same with
`GET` and `POST /v1/devices/{device}/passkey` and `POST /v1/devices/{device}/passkey/confirm`.
