# Google Sheets

Every WhatsApp message becomes a row in your sheet: the time, who wrote it, their phone number, the text and the name of the file.
A tab with phone numbers can also be the list of a blast. A small script of ours sits in your sheet and does the work there.

## Set it up

The dashboard takes you through it: open **Developers**, **Webhooks**, **Google Sheet**. It gives you the script with a key already in it
and sends a test row at the end.

By hand you need a Google account, about five minutes and a key: a long password that you make up, such as one from
`openssl rand -hex 24`.

1. Open your sheet. In the menu choose **Extensions**, then **Apps Script**. A page with an empty script opens.
2. Delete what stands there and paste [`wavepost.gs`](../integrations/google-sheets/wavepost.gs). Put your key between the quotes in
   the line `const KEY = "...";` and save.
3. Click **Deploy**, then **New deployment**. At the gear choose **Web app**.
4. At **Execute as** choose **Me**. At **Who has access** choose **Anyone**. WavePost has no Google account, so nothing else lets it
   in. The script refuses everybody who does not have your key.
5. Click **Deploy**, then **Authorize access**. Google warns that it has not verified this app. The app is the script you just pasted,
   and Google shows this for every script that a person adds by hand. Click **Advanced**, then **Go to** and the name of your project.
6. Copy the address of the web app. It ends in `/exec`.

Now make a webhook with that address, and with your key as the secret:

```sh
curl -X POST localhost:3000/v1/webhooks -H "Authorization: Bearer $KEY" -H 'Content-Type: application/json' \
  -d '{"form": "google_sheets", "url": "https://script.google.com/macros/s/AKfy.../exec", "secret": "your key"}'
```

Send yourself a message. The tab **Messages** appears with its first row.

Rows are written for messages that come in and for those you send. `"skip_own": true` leaves out yours, `"skip_groups": true` leaves
out groups, and `"device": "shop"` takes one number only. You may move the columns and add your own, such as Notes. Keep the names in
the first line, because the script finds its columns by them.

## Send a blast to a tab

Make a tab, for example Customers, with a column called `phone`. The other columns are words for your text, such as `name`. In the
request for the blast, `sheet` takes the place of the list:

```json
{ "sheet": { "webhook": "the id of your webhook", "tab": "Customers" } }
```

## When Google is away

The messages wait in WavePost and it tries again for about 23 hours, first after five seconds and then less and less often. With
`"pause_after_failures": 5` in the webhook they wait for up to a week. A message that was written already is not written twice.
The [list of deliveries](webhooks.md) shows what waits and why.

| What the list says | What to do |
| --- | --- |
| Google answered with a page and not with the script | Look at step 4 and at the address, which ends in `/exec` |
| The key is wrong | Put the same key into the script and the webhook |

After a change in the script, open **Deploy**, **Manage deployments**, the pencil, and choose **New version**. The address stays.

## Limits

- A sheet holds 10 million cells, about a million messages. Start a new sheet before that.
- Messages of one number are written one after the other. For busy numbers `"collect_seconds": 10` writes several of a chat at once.
- A text is cut after 49,000 characters. The sheet gets the name of a file, and the file itself stays in WavePost.
- A tab for a blast can have up to 5 MB, and Google gets 20 seconds to hand it over.
