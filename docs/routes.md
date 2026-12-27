<!-- Made by scripts/routes.mjs from docs/switch/routes. Change the table there and run the script. -->

# Every route of other gateways, and what does the same in WavePost

You use another gateway and want to know what a switch means for your code? Pick yours. Its page lists each of its routes and the one to call in WavePost.

| Gateway | Routes | An operation | Another way | WhatsApp forbids it | No counterpart | Read in |
| --- | --- | --- | --- | --- | --- | --- |
| [Evolution API](switch/evolution-api.md) | 209 | 183 | 8 | 0 | 18 | version 2.4.0, commit 43079e4 of 2026-12-18 |
| [Evolution Go](switch/evolution-go.md) | 91 | 88 | 0 | 0 | 3 | version 0.7.3, commit 80d7c72 of 2026-11-12 |
| [OpenWA](switch/openwa.md) | 208 | 169 | 11 | 0 | 28 | version 0.42.0, commit e16fa52 of 2026-12-25 |
| [WAHA](switch/waha.md) | 197 | 186 | 4 | 0 | 7 | version 2026.11.1, commit 985aa2d of 2026-12-02 |
| [waxum](switch/waxum.md) | 323 | 297 | 14 | 0 | 12 | version 0.19.0, commit cc08112 of 2026-12-24 |
| [WPPConnect server](switch/wppconnect.md) | 159 | 149 | 6 | 1 | 3 | version 2.10.117, commit 00a0e57 of 2026-12-25 |
| [WuzAPI](switch/wuzapi.md) | 131 | 130 | 1 | 0 | 0 | commit a44a408 of 2026-12-22 |

That is 1,318 routes. GOWA is not in this table: WavePost answers [its routes](parity.md) as they are, so your code can stay.

## How it was counted

We read the source of each gateway at the commit in the table, and took every route it declares. A route counts once for each verb and path. No gateway was run for this, so a line says what a route is for, not how well it works there.

- **An operation**: one or more operations of WavePost give you the same result. Fields and answers have other names.
- **Another way**: an address such as `/metrics`, a setting or a command does it.
- **WhatsApp forbids it**: a linked device cannot do this any more.
- **No counterpart**: WavePost has nothing like it. Most of these belong to the way that gateway is built, such as the files of its console. OpenWA and WAHA also load plugins, code of others that runs inside the gateway. WavePost does not.

`node scripts/routes.mjs --check` compares these pages with [the tables](switch/routes), and looks up each operation in the list of the API and in the tests.

## Something wrong or out of date?

[Open an issue](https://github.com/blackshrub/wavepost/issues/new) with the gateway and the route, or send a correction of its table. The other projects keep moving, and we would like to be told.
