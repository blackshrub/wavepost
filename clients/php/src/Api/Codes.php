<?php
// Made by clients/make.mjs from /v1/openapi.json. Do not change it by hand.

namespace WavePost\Api;

use WavePost\{File, Gateway, NotGiven, Types};

/**
 * @phpstan-import-type Address from Types
 * @phpstan-import-type CodeChecked from Types
 * @phpstan-import-type CodeSent from Types
 */
final class Codes
{
    public function __construct(private readonly Gateway $gateway)
    {
    }

    /**
     * Ask whether a person typed the right login code. It works once, and five wrong tries end it.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $code What the person typed. Spaces do not matter.
     * @param Address $to The phone number the code went to.
     * @return CodeChecked
     */
    public function check(string $device, string $code, string $to, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/codes/check', get_defined_vars());
    }

    /**
     * Send a login code. WavePost makes it, and your app never has to keep it.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param Address $to The phone number with its country code.
     * @param string|null|NotGiven $app The name of your app, for the text.
     * @param int|null|NotGiven $digits How many digits, 4 to 8. 6 when left out.
     * @param int|null|NotGiven $minutes How long it works, 1 to 60 minutes. 5 when left out.
     * @param string|null|NotGiven $text Your own text, in any language, with `{{code}}` in it. `{{app}}` and `{{minutes}}` are filled in too. From a number on the official API people get the words of Meta's template in its place.
     * @return CodeSent
     */
    public function send(string $device, string $to, string|null|NotGiven $app = NotGiven::Value, int|null|NotGiven $digits = NotGiven::Value, int|null|NotGiven $minutes = NotGiven::Value, string|null|NotGiven $text = NotGiven::Value, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/codes', get_defined_vars());
    }
}
