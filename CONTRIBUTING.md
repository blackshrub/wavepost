# Help build WavePost

You need no phone and no WhatsApp number. The tests bring their own pretend WhatsApp.

## Start

```sh
cargo test -p wavepost                          # about three minutes the first time, seconds after that
./scripts/build.sh quick                      # a program to try things with
./target/release/wavepost --demo                # the gateway with a pretend WhatsApp
cargo fmt && cargo clippy --all-targets -- -D warnings
```

`ffmpeg` has to be installed for the tests that convert sound and video.

Ten of the tests open the dashboard in a real browser: every screen and every sheet, on a desktop and a phone, light and dark. They need Node
22 or later, a Chrome or Chromium, and a program that was built after `pnpm build` in `web/`. Without these they say so and pass. To look at a running
gateway by hand:

```sh
node web/scripts/screens.mjs http://127.0.0.1:3000 $KEY "phone dark" pictures/    # errors, pale or tiny words, things that stick out
node web/scripts/flows.mjs http://127.0.0.1:3000 $KEY                             # a group, new messages, the list of numbers
```

A test that fails now and then is a fault like any other. Before a release the whole set runs three times in a row. On 27 December 2026 that was
310 tests of flows and 177 of single parts, on a machine that was busy with other work, and none failed in any round.

## Where things are

| Folder | What is in it |
| --- | --- |
| `src/ops/` | The operations. One description makes the route, the OpenAPI line and the MCP tool |
| `src/engine/` | The side that talks to WhatsApp, and the pretend one in `fake.rs`. Only these files know the library |
| `src/gowa/` | GOWA's routes and fields, translated to our operations |
| `src/moves/` | Readers for the folders of other gateways |
| `tests/it/` | Tests of whole flows: a message, a crash, a blast, a call |
| `bench/` | The measurements behind every claim about speed |
| `vendor/` | The WhatsApp library, with tables made by `scripts/protocol-tables.mjs`. A change of ours in it also goes into `scripts/patches/`. [Why it is here](docs/libraries.md) |
| `libraries/` | The library for certificates, with one change of ours. [Why it is here](docs/libraries.md) |

## Good places to start

- **You want a task that is ready to take.** Look at the issues for [newcomers](https://github.com/blackshrub/wavepost/labels/good%20first%20issue)
  and at those where we [ask for help](https://github.com/blackshrub/wavepost/labels/help%20wanted). None of them is on [our roadmap](docs/roadmap.md), so
  nobody here works on it at the same time.
- **You run another gateway.** Write a reader in `src/moves/` for its folder. `src/moves/gowa.rs` is the example.
- **You have a spare number.** Link it and tell us what differs from `--demo`.
- **You like interfaces.** The dashboard is in `web/`. Say where you got stuck in it.
- **You speak another client library.** Run its examples against `--demo` and report what breaks.
- **You doubt a number.** Run the scripts in `bench/` on your machine and send the result, also when we lose.

## What we ask

- One subject per pull request, with a test that fails without it.
- A claim about speed comes with the command that measured it.
- A route that GOWA has keeps GOWA's fields and codes.
- Made-up phone numbers only, in tests, issues and logs.
- Nothing that hides automation from WhatsApp, and no cryptography of our own.
- Plain English in the interface, the errors and the documents.
- Your change stays yours. By sending it you let blackshrub publish it under the [LGPL v3](LICENSE) and under other licences too, such as a
  commercial one.

Big changes are easier when we talk first, so open an issue with what you want to do. Security problems go
through [SECURITY.md](SECURITY.md).
