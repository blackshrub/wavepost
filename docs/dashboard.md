# The dashboard

It is part of the program, at `/dashboard`. There is nothing else to install, and it works without the internet.

## Language

A page to start with, in your language: [Bahasa Indonesia](start/id.md) · [Español](start/es.md) · [Português](start/pt.md) · [简体中文](start/zh.md)

English, Spanish, Indonesian, Brazilian Portuguese and Simplified Chinese come with the program. Each person picks theirs in the menu with their name, and it goes with their key: they find it again in every browser they sign in with.

`WAVEPOST_LANGUAGE` is what everybody sees who has not picked one, also the customers on the page where they link their number. `auto` follows each browser.

| Setting | A Spanish browser sees | A Japanese browser sees |
| --- | --- | --- |
| none, or `en` | English | English |
| `es` | Spanish | Spanish |
| `auto` | Spanish | English |

The answers of the API stay English in every language. Programs and search engines read them.

### Another language, or other words

Put a file into the folder `words` in the data folder and start again. Its name is the code of the language, such as `nl.json`:

```json
{
  "Inbox": "Postvak",
  "{0} of {1} are connected": "{0} van {1} zijn verbonden"
}
```

- The list of every text is at `/dashboard/words/en.json`. Copy it and fill in the right side.
- `{0}` and `{1}` are gaps for numbers, names and buttons. They may stand in another order.
- A text you leave out stays English, so you can begin with ten of them.
- A file with the name of a language that is there already, such as `es.json` or `en.json`, only replaces the texts in it.

## Your own name and logo

| Setting | Where it shows |
| --- | --- |
| `WAVEPOST_BRAND_NAME` | Title, sign-in, texts, the app on a home screen, the page for customers, the description of the API |
| `WAVEPOST_BRAND_LOGO` | Sign-in, the tab of the browser, notifications, the app on a home screen |
| `WAVEPOST_BRAND_HELP` | The links to help in the dashboard, and `externalDocs` in the description of the API |

```yaml
environment:
  WAVEPOST_BRAND_NAME: Kios
  WAVEPOST_BRAND_LOGO: logo.svg   # in the data folder
  WAVEPOST_BRAND_HELP: https://kios.example/help
```

What phones show under Linked devices is another setting, `WAVEPOST_DEVICE_NAME`.

## On a server of its own

`wavepost dashboard <folder>` writes the dashboard into a folder, with your name, logo and language in it. Any web server can give out these
files, for example one your team reaches while the gateway stays in a private network. That server passes everything else on to the gateway:

```sh
docker compose exec wavepost wavepost dashboard /data/panel    # or without Docker: wavepost dashboard panel
```

```nginx
server {
    server_name panel.example.com;
    root /srv/panel;                              # the folder, with "dashboard" in it

    location /dashboard/ {
        try_files $uri /dashboard/index.html;
    }
    location / {
        proxy_pass http://10.0.0.5:3000;          # the gateway
        proxy_http_version 1.1;
        proxy_set_header Host $host;
        proxy_set_header X-Forwarded-Proto $scheme;
        proxy_buffering off;                      # new messages show at once
        proxy_read_timeout 1h;
        client_max_body_size 2g;
    }
}
```

Write the files again after an update. The language is the one in `WAVEPOST_LANGUAGE`, so the menu has no choice of languages there.

## What stays where

| | Kept |
| --- | --- |
| Settings of numbers, bots, webhooks and keys | On the server |
| Look, language, the number open last, the programming language of the examples | On the server, with the key |
| A message you are still writing | In the browser. It is not sent yet, so it is nobody else's business |
| Notifications | In the browser, because each browser asks for them itself |

Two people with one key share these choices. Give each their own key under Developers, Keys. Then you also see who did what.
