<?php

// Runs against a practice gateway: clients/try.sh starts one and sets WAVEPOST_URL and WAVEPOST_KEY.
use WavePost\{File, WavePost, WavePostError};

spl_autoload_register(fn ($name) => require __DIR__ . '/../src/' . strtr(substr($name, 9), '\\', '/') . '.php');

const DEVICE = 'php';
const TO = '447700900001';
$url = getenv('WAVEPOST_URL');
$wavepost = new WavePost($url, getenv('WAVEPOST_KEY'));

function same(mixed $right, mixed $is): void
{
    if ($right !== $is) {
        throw new Exception('expected ' . json_encode($right) . ', got ' . json_encode($is));
    }
}

function until(callable $right): void
{
    for ($end = time() + 20; !$right(); usleep(100_000)) {
        same(true, time() < $end);
    }
}

function refused(callable $do): array
{
    try {
        $do();
    } catch (WavePostError $error) {
        return [$error->status, $error->code];
    }

    return [];
}

/** Starts server.php on a free port and gives its address and the folder with the requests. */
function listen(): array
{
    $folder = sys_get_temp_dir() . '/requests-' . bin2hex(random_bytes(6));
    mkdir($folder);
    // The server takes a free port itself and says which. A port looked up before it starts can go to another program.
    $said = "$folder.log";
    $server = proc_open([PHP_BINARY, '-S', '127.0.0.1:0', __DIR__ . '/server.php'], [2 => ['file', $said, 'w']], $pipes, null, ['REQUESTS' => $folder]);
    register_shutdown_function(function () use ($server, $folder, $said) {
        proc_terminate($server);
        unlink($said);
        array_map(unlink(...), glob("$folder/*"));
        rmdir($folder);
    });
    until(function () use ($said, &$at) {
        return preg_match('~\((http://127\.0\.0\.1:[1-9]\d*)\) started~', file_get_contents($said), $found) && $at = $found[1];
    });

    return [$at, $folder];
}

$tests = [
    'a text is sent once and read' => function () use ($wavepost) {
        $first = $wavepost->messages->sendText(device: DEVICE, to: TO, text: 'Hello', idempotencyKey: 'order-1');
        $again = $wavepost->messages->sendText(device: DEVICE, to: TO, text: 'Hello', idempotencyKey: 'order-1');
        same($first['id'], $again['id']);
        until(fn () => in_array($wavepost->messages->get(device: DEVICE, id: $first['id'])['state'], ['delivered', 'read']));
        same(true, in_array(TO . '@s.whatsapp.net', array_column($wavepost->chats->list(device: DEVICE, limit: 5)['chats'], 'id')));
    },
    'any kind of message' => function () use ($wavepost) {
        same('text', $wavepost->messages->send(['type' => 'text', 'to' => TO, 'text' => 'Any'], device: DEVICE)['kind']);
    },
    'a file arrives as it was sent' => function () use ($wavepost) {
        $offer = tempnam(sys_get_temp_dir(), 'offer');
        file_put_contents($offer, 'The offer');
        foreach ([File::path($offer), File::content('The offer')] as $file) {
            $sent = $wavepost->messages->sendDocument(device: DEVICE, to: TO, file: $file, caption: 'For you');
            same('document', $sent['kind']);
            same('The offer', stream_get_contents($wavepost->messages->file(device: DEVICE, id: $sent['id'])));
            same(9, $wavepost->media->upload(file: $file)['size']);
        }
        unlink($offer);
    },
    'an error has its status and code' => function () use ($wavepost, $url) {
        same([404, 'DEVICE_NOT_FOUND'], refused(fn () => $wavepost->chats->list(device: 'none')));
        same([401, 'UNKNOWN_KEY'], refused(fn () => (new WavePost($url, 'wrong'))->follow()->current()));
    },
    'live events arrive' => function () use ($wavepost) {
        $wavepost->messages->sendText(device: DEVICE, to: TO, text: 'Live');
        $event = $wavepost->follow(device: DEVICE, events: ['message'])->current();
        same('message', $event['event']);
        same(true, str_starts_with($event['data']['body'], 'I read: '));
    },
    'a lost stream goes on after the last event' => function () {
        [$at, $folder] = listen();
        $live = (new WavePost($at, 'key'))->follow(events: ['message', 'call.*']);
        same(1, $live->current()['id']);
        $live->next();
        same(2, $live->current()['id']);
        $asked = array_map(fn ($n) => json_decode(file_get_contents("$folder/$n"), true)['path'], [1, 2]);
        same(['/v1/events?events=message%2Ccall.%2A', '/v1/events?events=message%2Ccall.%2A&after=1'], $asked);
    },
    'an empty list, an empty map and a cleared field are sent' => function () {
        [$at, $folder] = listen();
        (new WavePost($at, 'key'))->bots->update(device: DEVICE, id: '1', hours: null, pause_words: []);
        same('{"hours":null,"pause_words":[]}', json_decode(file_get_contents("$folder/1"), true)['body']);
        (new WavePost($at, 'key'))->webhooks->update(id: '1', chats: [], headers: []);
        same('{"chats":[],"headers":{}}', json_decode(file_get_contents("$folder/2"), true)['body']);
    },
    'a webhook is believed only with the right signature' => function () use ($wavepost) {
        [$at, $folder] = listen();
        $wavepost->webhooks->create(url: $at, device: DEVICE, events: ['message'], secret: 'a long secret');
        $wavepost->messages->sendText(device: DEVICE, to: TO, text: 'Hook');
        until(fn () => file_exists("$folder/1"));
        ['body' => $body, 'headers' => $headers] = json_decode(file_get_contents("$folder/1"), true);
        $event = WavePost::readWebhook($body, $headers, 'a long secret');
        same('message', $event['event']);
        same(true, $event['payload']['from'] !== '');
        same(null, WavePost::readWebhook($body, $headers, 'another secret'));
        same(null, WavePost::readWebhook("$body ", $headers, 'a long secret'));
        same(null, WavePost::readWebhook($body, ['x-webhook-timestamp' => '1700000000'] + array_change_key_case($headers), 'a long secret'));
    },
];

$wavepost->devices->create(id: DEVICE);
$wavepost->devices->qr(device: DEVICE);
until(fn () => $wavepost->devices->get(device: DEVICE)['state'] === 'logged_in');
$failed = 0;
foreach ($tests as $name => $test) {
    try {
        $test();
        echo "ok      $name\n";
    } catch (Throwable $error) {
        $failed++;
        echo "FAILED  $name: {$error->getMessage()} (line {$error->getLine()})\n";
    }
}
echo count($tests) - $failed, ' of ', count($tests), " tests passed\n";
exit($failed ? 1 : 0);
