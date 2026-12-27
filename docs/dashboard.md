# The dashboard

It is part of the program, at `/dashboard`. There is nothing else to install, and it works without the internet.

## Language

English, Spanish, Indonesian, Brazilian Portuguese and Simplified Chinese come with the program. Each person picks theirs in the menu with their name, and it goes with their key: they find it again in every browser they sign in with.

`WIGWAG_LANGUAGE` is what everybody sees who has not picked one, also the customers on the page where they link their number. `auto` follows each browser.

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
| `WIGWAG_BRAND_NAME` | Title, sign-in, texts, the app on a home screen, the page for customers, the description of the API |
| `WIGWAG_BRAND_LOGO` | Sign-in, the tab of the browser, notifications, the app on a home screen |
| `WIGWAG_BRAND_HELP` | The links to help in the dashboard, and `externalDocs` in the description of the API |

```yaml
environment:
  WIGWAG_BRAND_NAME: Kios
  WIGWAG_BRAND_LOGO: logo.svg   # in the data folder
  WIGWAG_BRAND_HELP: https://kios.example/help
```

What phones show under Linked devices is another setting, `WIGWAG_DEVICE_NAME`.

## What stays where

| | Kept |
| --- | --- |
| Settings of numbers, bots, webhooks and keys | On the server |
| Look, language, the number open last, the programming language of the examples | On the server, with the key |
| A message you are still writing | In the browser. It is not sent yet, so it is nobody else's business |
| Notifications | In the browser, because each browser asks for them itself |

Two people with one key share these choices. Give each their own key under Developers, Keys. Then you also see who did what.
