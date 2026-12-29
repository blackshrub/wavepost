# Login codes

Your app sends a login code over WhatsApp with two requests. WavePost makes the code, sends it and checks what the person typed. Your
app keeps nothing.

```sh
curl -X POST localhost:3000/v1/devices/main/codes -H "Authorization: Bearer $KEY" -H 'Content-Type: application/json' \
  -d '{ "to": "447700900123", "app": "Bakery" }'
# "482913 is your code for Bakery. It works for 5 minutes. Do not share it with anybody."

curl -X POST localhost:3000/v1/devices/main/codes/check -H "Authorization: Bearer $KEY" -H 'Content-Type: application/json' \
  -d '{ "to": "447700900123", "code": "482913" }'
# {"ok": true, "tries_left": 0}
```

`text` takes your own words in any language, with `{{code}}` in them: `"Kode masuk {{app}}: {{code}}"`. `digits` is 4 to 8 and
`minutes` 1 to 60.

## What keeps it safe

- A code works once. Five wrong tries end it.
- One person gets a code every 30 seconds at most, and five in an hour. After that the answer is `429 CODE_TOO_SOON`.
- The code is not in the answer to your app. The table of codes has only a fingerprint of it.
- It goes out at night too. While WhatsApp restricts the number, it goes through the one you named in
  [`important_via`](keep-your-number.md#important-messages-go-another-way).

The message itself stands in the chat like any other one. With [`WAVEPOST_KEEP_CONTENT=no`](settings.md) its text is erased ten
minutes later.

## When somebody has no WhatsApp

The answer is `422 NOT_ON_WHATSAPP` at once, so your app can send an SMS in its place.

| `reason` of a check | What it means |
| --- | --- |
| `wrong` | Not this code. `tries_left` says how often the person can still try |
| `expired` | Its minutes are over |
| `too_many_tries` | Five were wrong. Send a new one |
| `no_code` | There is none, or it was used |

## Supabase

Supabase makes its own codes and hands them to a hook. WavePost can be that hook.

1. In the dashboard open **Developers**, **Incoming webhooks**, **New**. At **What calls it** choose **Supabase** and save. Copy the
   address.
2. In Supabase open **Authentication**, **Hooks**, and add a **Send SMS hook** of the kind **HTTPS**. Paste the address. Supabase makes a
   secret that begins with `v1,whsec_`.
3. Back in WavePost choose **Change**, **Signature**, and paste the secret. From then on only Supabase can use the address.

Turn on the phone login in Supabase, and `signInWithOtp({ phone })` arrives on WhatsApp.

Clerk and other services that sign with a `whsec_` secret work the same way.

## Is this the right number for it?

A linked phone is fine for a small app. For thousands of codes a day use a number on [Meta's Cloud API](official-api.md), where Meta
has message templates for login codes.
