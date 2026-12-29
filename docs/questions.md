# Common questions

**Can my number be banned?**
Yes, that can happen with every program that links as a device, this one too. It breaks WhatsApp's terms. Write only to people who
expect it, start slowly with a new number, and use the official Cloud API for anything your business cannot lose. WavePost paces new
chats and stops them when WhatsApp restricts a number. It has no tricks for hiding automation and will not get any.
[Keep your number](keep-your-number.md) has the limits and what to do after a restriction.

**Which WhatsApp library is inside?**
[whatsapp-rust](https://github.com/oxidezap/whatsapp-rust), kept in `vendor/` with our changes. The protocol tables are renewed from the live
WhatsApp Web. [The libraries inside](libraries.md) tells how old ones and security notices are found before each release.

**What may my business do with it?**
Run it for your work, change it, and set it up for your customers, all without paying. An app that talks to WavePost stays yours, whatever
licence it has. Only whoever passes on a changed WavePost shares that change, under the same [LGPL v3](../LICENSE).

**Does it send anything to you?**
No. There is no telemetry and no server of ours that it needs. [What your server connects to](network.md) lists every host, for the rules
of your firewall, and a test compares that list with the source.

**Was it not called Wigwag?** <!-- former-name -->
Yes, up to version 1.2. [This page](former-name.md) says what to do when you come from there. Your data, your keys and your
links with the phones stay.

## What is not there yet

We would rather tell you here than let you find out later.

- **Meta's Cloud API and the relay met pretend servers only.** Our tests use a stand-in for Meta and programs of our own. Nobody has tried
  them with Meta itself yet.
- **The clients for TypeScript, Python, Go and PHP are on no package site.** You take them from [the repository](../clients).

Every line of the comparison with the other gateways is in [docs/comparison.md](comparison.md), also the ones where another one is ahead.
