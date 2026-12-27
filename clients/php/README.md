# WavePost for PHP

Every operation of the gateway as a method, with the types of what goes in and what comes back. It needs PHP 8.2 or later with the extensions curl and json, and no
other package.

## Install

The package is not on Packagist yet. Install it from the folder of this repository:

```sh
composer config repositories.wavepost path ~/wavepost/clients/php
composer require blackshrub/wavepost:@dev
```

You also need a running gateway, its key, and a linked number, here `shop`. [First steps](../../docs/first-steps.md) shows all three. With `--demo`
the examples work without a phone.

## Send a message

```php
<?php
use WavePost\WavePost;

require 'vendor/autoload.php';

$wavepost = new WavePost('http://localhost:3000', getenv('WAVEPOST_KEY'));

$message = $wavepost->messages->sendText(device: 'shop', to: '6281200000001', text: 'Hello');
echo $message['id'], ' ', $message['state'], "\n";
```

The groups and names are those of the API: `messages_send_text` is `$wavepost->messages->sendText`, and the arguments keep their names. Answers are
arrays, and PHPStan reads their fields from the comments. An argument you leave out keeps its value, and `null` empties a setting.

Give a `WavePost\File` wherever a file is asked for, also inside a list: `file: File::path('offer.pdf')` or `file: File::content($bytes)`. Methods that
answer with a file, such as `messages->file`, return an open stream: `stream_get_contents($wavepost->messages->file(...))`.

`idempotencyKey: 'order-1042'` makes a repeated request send the message once.

## Receive messages

`follow` stays open and needs no public address. After a lost connection it goes on where it stopped:

```php
<?php
use WavePost\WavePost;

require 'vendor/autoload.php';

$wavepost = new WavePost('http://localhost:3000', getenv('WAVEPOST_KEY'));

foreach ($wavepost->follow(device: 'shop', events: ['message']) as $event) {
    echo $event['data']['from'], ' ', $event['data']['body'] ?? '', "\n";
}
```

Keep the `id` of the last event you handled and give it as `after` when your program starts again.

With a [webhook](../../README.md#webhooks) the gateway calls you. `WavePost::readWebhook` returns the event, or `null` when the signature is wrong or
older than five minutes. It needs the body as it arrived, before anything parsed it:

```php
<?php
use WavePost\WavePost;

require 'vendor/autoload.php';

$event = WavePost::readWebhook(file_get_contents('php://input'), getallheaders(), 'a long secret');
http_response_code($event ? 200 : 401);
if ($event && $event['event'] === 'message') {
    error_log($event['payload']['from'] . ' ' . ($event['payload']['body'] ?? ''));
}
```

## Errors

```php
<?php
use WavePost\{WavePost, WavePostError};

require 'vendor/autoload.php';

$wavepost = new WavePost('http://localhost:3000', getenv('WAVEPOST_KEY'));

try {
    $wavepost->chats->list(device: 'none');
} catch (WavePostError $error) {
    echo $error->status, ' ', $error->code, ' ', $error->getMessage(), "\n"; // 404 DEVICE_NOT_FOUND ...
}
```

No answer at all is a `RuntimeException`. The gateway gets 120 seconds for an answer, and `new WavePost(..., timeout: 300)` changes that.

## Change it

`src/Api.php`, `src/Types.php` and the folder `src/Api` are made from the description of a running gateway: `node clients/make.mjs http://localhost:3000`.
`clients/try.sh PROGRAM` tests this client and the others.
