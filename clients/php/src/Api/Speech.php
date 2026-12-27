<?php
// Made by clients/make.mjs from /v1/openapi.json. Do not change it by hand.

namespace WavePost\Api;

use WavePost\{File, Gateway, NotGiven, Types};

/**
 * @phpstan-import-type Ready from Types
 * @phpstan-import-type Voice from Types
 */
final class Speech
{
    public function __construct(private readonly Gateway $gateway)
    {
    }

    /**
     * Speak a text into a file, to send as a voice message or to play in a call. It needs a speech server in the settings.
     *
     * @param string $text At most 4096 characters.
     * @param float|null|NotGiven $speed From 0.25 to 4. 1 is normal.
     * @param string|null|NotGiven $voice One of `speech.voices`. The one of the server's settings when left out.
     * @return Ready
     */
    public function say(string $text, float|null|NotGiven $speed = NotGiven::Value, string|null|NotGiven $voice = NotGiven::Value, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/speech', get_defined_vars());
    }

    /**
     * List the voices of the speech server.
     *
     * @return list<Voice>
     */
    public function voices(): array
    {
        return $this->gateway->call('GET', '/v1/speech/voices', get_defined_vars());
    }
}
