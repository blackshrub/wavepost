<?php

namespace WavePost;

/**
 * Client for WavePost, the self-hosted WhatsApp gateway: `$wavepost->messages->sendText(...)`.
 *
 * @phpstan-import-type Event from Types
 * @phpstan-import-type WebhookEvent from Types
 */
final class WavePost extends Api
{
    public function __construct(string $url, string $key, int $timeout = 120)
    {
        parent::__construct(new Gateway($url, $key, $timeout));
    }

    /**
     * Every event as it happens. After a lost connection it goes on where it stopped.
     *
     * @param list<string>|null $events Names such as `message`, or `message.*` for all that begin with it. Everything when left out.
     * @param string|null $device One device. All that the key may use when left out.
     * @param int|null $after The `id` of the last event you have. What came after it is sent first.
     * @return \Generator<int, Event>
     */
    public function follow(?array $events = null, ?string $device = null, ?int $after = null): \Generator
    {
        $isOpen = false;
        $wait = 1;
        while (true) {
            $line = curl_init();
            // The gateway says something every 15 seconds. A minute of silence is a dead connection.
            $this->gateway->prepare($line, 'GET', '/v1/events' . Gateway::query(compact('events', 'device', 'after')), [], 60);
            $came = '';
            curl_setopt($line, CURLOPT_WRITEFUNCTION, function ($_, $bytes) use (&$came) {
                $came .= $bytes;

                return strlen($bytes);
            });
            $many = curl_multi_init();
            curl_multi_add_handle($many, $line);
            do {
                curl_multi_exec($many, $running);
                $status = curl_getinfo($line, CURLINFO_RESPONSE_CODE);
                if ($status === 200) {
                    [$isOpen, $wait] = [true, 1];
                    while (($end = strpos($came, "\n")) !== false) {
                        $text = substr($came, 0, $end);
                        $came = substr($came, $end + 1);
                        if (str_starts_with($text, 'data:')) {
                            $event = json_decode(substr($text, 5), true, flags: JSON_THROW_ON_ERROR);
                            $after = $event['id'] ?? $after;
                            yield $event;
                        }
                    }
                }
                if ($running) {
                    curl_multi_select($many, 1);
                }
            } while ($running);
            if ($status >= 300 && (!$isOpen || $status < 500)) {
                throw Gateway::error($status, $came);
            }
            if (!$isOpen) {
                throw new \RuntimeException('No answer from the gateway: ' . curl_strerror(curl_multi_info_read($many)['result'] ?? 0));
            }
            sleep($wait);
            $wait = min($wait * 2, 30);
        }
    }

    /**
     * The event in a request to your webhook, or null when the signature is wrong or older than five minutes.
     *
     * @param string $body The body as it arrived, before anything parsed it: `file_get_contents('php://input')`.
     * @param array<string, string> $headers As `getallheaders()` gives them.
     * @return WebhookEvent|null
     */
    public static function readWebhook(string $body, array $headers, string $secret): ?array
    {
        $given = array_change_key_case($headers);
        $at = $given['x-webhook-timestamp'] ?? '';
        $right = 'sha256=' . hash_hmac('sha256', "$at.$body", $secret);
        if (!hash_equals($right, $given['x-webhook-signature-256'] ?? '') || abs(time() - (int) $at) > 300) {
            return null;
        }

        return json_decode($body, true, flags: JSON_THROW_ON_ERROR);
    }
}
