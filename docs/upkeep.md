# Who keeps WavePost going

Read this before you build on WavePost: who works on it, what is checked, and what you still have if the work ever stops.

## Who does the work

The GitHub account [blackshrub](https://github.com/blackshrub) maintains WavePost and makes the releases. Anybody can send a change.
[CONTRIBUTING.md](../CONTRIBUTING.md) says how to start, and the tests need no phone.

## Releases so far

| Version | Day |
| --- | --- |
| [1.6.0](releases/1.6.0.md) | 29 December 2026 |
| [1.5.0](releases/1.5.0.md) | 28 December 2026 |
| [1.4.0](releases/1.4.0.md) | 28 December 2026 |
| [1.3.1](releases/1.3.1.md) | 28 December 2026 |
| [1.3.0](releases/1.3.0.md) | 28 December 2026 |
| [1.2.0](releases/1.2.0.md) | 27 December 2026 |
| [1.1.0](releases/1.1.0.md) | 26 December 2026 |
| [1.0.0](releases/1.0.0.md) | 26 December 2026 |
| [0.1.0](releases/0.1.0.md) | 26 December 2026 |

The project is young, so these dates say little about a year. `git tag` shows the list of today.

## What is checked before a release

[scripts/release.sh](../scripts/release.sh) stops at the first check that fails, and then nothing is published.

- The libraries inside are compared with their newest releases and with known security notices. [How that works](libraries.md).
- The programs for Intel, AMD and ARM, also 32-bit ARM, are built and tried. So is the Docker image, started as a stranger would start it.
- Docker builds the same commit from nothing, as somebody does who has only the code.
- The checksums are signed, and a list of every part inside lies beside them.

Before a release the whole set of tests runs three times in a row.

## How it follows WhatsApp

[scripts/watch-whatsapp.mjs](../scripts/watch-whatsapp.mjs) runs from a timer. Every run makes a real connection with the version WhatsApp
Web serves at that moment. Once a day it reads the protocol out of WhatsApp Web, makes the protocol tables again and tests them. Tables that
pass go into the main branch. A new release of the WhatsApp library is built and tested on a copy, and a person decides about it.

## When something is wrong

- **A fault or a question:** open an [issue](https://github.com/blackshrub/wavepost/issues) with your version and the steps that repeat it.
- **A security problem:** report it privately, as [SECURITY.md](../SECURITY.md) says. Fixes go into the newest version.

There is no support contract and no promised time for an answer.

## When WhatsApp changes, your gateway follows

Some releases do one thing only: they follow a change of WhatsApp. Your gateway installs those by itself.

1. Once a day it looks for a new version. It installs one within six hours, when nobody is on a call and no message is waiting to go out.
2. It checks our signature and lets the new version open a copy of your data. Then it switches.
3. Numbers that were connected have to connect again within five minutes. If one does not, the version before comes back, and the version
   that failed is not tried again. "This server" in the dashboard tells you about it. The button still installs it when you want that.

`WAVEPOST_AUTO_UPDATE=all` does the same with every update, and `no` leaves all of them to you. A version that changes the tables of the
database is tried on the copy only, because going back later would lose the messages that came since. Where the button cannot update, such as on
Windows and macOS, nothing installs itself either.

## If the work stops, this stays yours

- **The right to go on.** WavePost is under the [LGPL v3](../LICENSE), and nobody can take that back. You may run it, change it and publish your
  own version, which then stays under the same licence. Versions up to 1.5.0 stay under the MIT licence.
- **The whole source.** The WhatsApp library lies in [vendor/](../vendor/README.md), under the MIT licence. The script that renews the
  protocol tables is in the repository too, so somebody else can run it.
- **A program that needs no server of ours.** It talks to WhatsApp directly. Once a day it asks GitHub for a new version, and
  `WAVEPOST_UPDATE_CHECK=no` turns that off.
- **Your data in one folder.** `wavepost export` writes messages, chats and contacts as JSON Lines, for other programs. `wavepost backup`
  seals numbers, messages, settings and files with a password, and `wavepost restore` brings them back on a new server without a new QR code.
- **Your numbers.** Their keys lie in that folder on your machine, and nowhere with us. On the phone you can remove the linked device at any time.

One thing would need somebody: WhatsApp changes its protocol. A version that nobody renews can stop connecting one day, and the fix then has
to come from you or from another person who has the source.
