<?php
// Made by clients/make.mjs from /v1/openapi.json. Do not change it by hand.

namespace WavePost\Api;

use WavePost\{File, Gateway, NotGiven, Types};

/**
 * @phpstan-import-type Address from Types
 * @phpstan-import-type Content from Types
 * @phpstan-import-type Done from Types
 * @phpstan-import-type Relay from Types
 * @phpstan-import-type RelayState from Types
 * @phpstan-import-type RelayTaken from Types
 */
final class Relay
{
    public function __construct(private readonly Gateway $gateway)
    {
    }

    /**
     * Hand the messages of a device to a program of yours in place of a linked phone, for a web chat, SMS or any other way to people.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param Address $number The phone number that this device stands for, with country code.
     * @param string $url Where your program takes messages. Each one arrives as a POST with a JSON body.
     * @param string|null|NotGiven $gateway Where your program reaches this gateway, such as `https://wavepost.example.com`. It stands in front of the links to files.
     * @param string|null|NotGiven $name The name of the device as others see it.
     * @param string|null|NotGiven $secret Signs every request in the header `X-Hub-Signature-256`, as webhooks are signed. WavePost makes one when you give none.
     * @return Relay
     */
    public function connect(string $device, string $number, string $url, string|null|NotGiven $gateway = NotGiven::Value, string|null|NotGiven $name = NotGiven::Value, string|null|NotGiven $secret = NotGiven::Value, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('PUT', '/v1/devices/{device}/relay', get_defined_vars());
    }

    /**
     * Stop handing the messages of a device to a program. Its chats stay, and it can be linked to a phone afterwards.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @return Done
     */
    public function disconnect(string $device, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('DELETE', '/v1/devices/{device}/relay', get_defined_vars());
    }

    /**
     * Read which program carries the messages of a device.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @return Relay
     */
    public function get(string $device): array
    {
        return $this->gateway->call('GET', '/v1/devices/{device}/relay', get_defined_vars());
    }

    /**
     * Your program hands in a message that somebody wrote. Webhooks, bots and Chatwoot get it like one from WhatsApp.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param Content $content What it says, in the form that messages have everywhere here, such as `{"type": "text", "text": "Hi"}`.
     * @param Address $from Who wrote it: a phone number with country code.
     * @param int|null|NotGiven $at When it was written, in unix seconds. Now when left out.
     * @param Address|null|NotGiven $group The address of the group it was written in. Left out for a message to this device alone.
     * @param string|null|NotGiven $id Your own id of the message, up to 128 characters. The same id is taken once, so you can safely send it again.
     * @param string|null|NotGiven $name The name of the person who wrote it.
     * @param string|null|NotGiven $reply_to The id of the message it answers.
     * @return RelayTaken
     */
    public function receive(string $device, array $content, string $from, int|null|NotGiven $at = NotGiven::Value, string|null|NotGiven $group = NotGiven::Value, string|null|NotGiven $id = NotGiven::Value, string|null|NotGiven $name = NotGiven::Value, string|null|NotGiven $reply_to = NotGiven::Value, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/relay/messages', get_defined_vars());
    }

    /**
     * Your program tells that messages were delivered, read or played, or that they failed.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param list<string> $ids The ids that WavePost gave with the messages, up to 100.
     * @param RelayState $state What became of them.
     * @param int|null|NotGiven $at When it happened, in unix seconds. Now when left out.
     * @param Address|null|NotGiven $from Who got or read it. Needed for a message in a group.
     * @param string|null|NotGiven $reason Why a message failed, in a sentence.
     * @return Done
     */
    public function status(string $device, array $ids, string $state, int|null|NotGiven $at = NotGiven::Value, string|null|NotGiven $from = NotGiven::Value, string|null|NotGiven $reason = NotGiven::Value, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/relay/status', get_defined_vars());
    }
}
