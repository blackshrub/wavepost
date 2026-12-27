<?php
// Made by clients/make.mjs from /v1/openapi.json. Do not change it by hand.

namespace WavePost\Api;

use WavePost\{File, Gateway, NotGiven, Types};

/**
 * @phpstan-import-type Address from Types
 * @phpstan-import-type Font from Types
 * @phpstan-import-type Media from Types
 * @phpstan-import-type Message from Types
 * @phpstan-import-type Sent from Types
 */
final class Status
{
    public function __construct(private readonly Gateway $gateway)
    {
    }

    /**
     * Delete a status update for everyone who can see it.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $id The id of the message, from the answer to sending it or from an event.
     * @return Sent
     */
    public function delete(string $device, string $id, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('DELETE', '/v1/devices/{device}/status/{id}', get_defined_vars());
    }

    /**
     * List the status updates of the last 24 hours, your own and those of contacts, newest first.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string|null|NotGiven $contact Only the updates of this person.
     * @return list<Message>
     */
    public function list(string $device, string|null|NotGiven $contact = NotGiven::Value): array
    {
        return $this->gateway->call('GET', '/v1/devices/{device}/status', get_defined_vars());
    }

    /**
     * Post an image as a status update.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param Media $file
     * @param list<Address>|NotGiven $audience Who can see it. Everyone in the address book when left out.
     * @param string|null|NotGiven $caption The words under the file. The marks for bold and italic work here too.
     * @param Address|null|NotGiven $group Post it in the status of this group. Its members see it, and `audience` stays empty.
     * @param bool|NotGiven $reshare Let the people who see it share it further.
     * @param int|null|NotGiven $send_at Unix time in seconds to post it at. It is posted at once when left out.
     * @param int|NotGiven $wait_seconds Wait up to this many seconds for WhatsApp's answer.
     * @return Message
     */
    public function postImage(string $device, array|File $file, array|NotGiven $audience = NotGiven::Value, string|null|NotGiven $caption = NotGiven::Value, string|null|NotGiven $group = NotGiven::Value, bool|NotGiven $reshare = NotGiven::Value, int|null|NotGiven $send_at = NotGiven::Value, int|NotGiven $wait_seconds = NotGiven::Value, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/status/image', get_defined_vars());
    }

    /**
     * Post a text as a status update.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $text The words of the status.
     * @param list<Address>|NotGiven $audience Who can see it. Everyone in the address book when left out.
     * @param string|null|NotGiven $background The colour behind the text, such as `#1F7A5C`.
     * @param string|null|NotGiven $color The colour of the text. White when left out.
     * @param Font|NotGiven $font The letters of the status.
     * @param Address|null|NotGiven $group Post it in the status of this group. Its members see it, and `audience` stays empty.
     * @param bool|NotGiven $link_preview Show the page behind the first link in the text, with its picture.
     * @param bool|NotGiven $reshare Let the people who see it share it further.
     * @param int|null|NotGiven $send_at Unix time in seconds to post it at. It is posted at once when left out.
     * @param int|NotGiven $wait_seconds Wait up to this many seconds for WhatsApp's answer.
     * @return Message
     */
    public function postText(string $device, string $text, array|NotGiven $audience = NotGiven::Value, string|null|NotGiven $background = NotGiven::Value, string|null|NotGiven $color = NotGiven::Value, string|NotGiven $font = NotGiven::Value, string|null|NotGiven $group = NotGiven::Value, bool|NotGiven $link_preview = NotGiven::Value, bool|NotGiven $reshare = NotGiven::Value, int|null|NotGiven $send_at = NotGiven::Value, int|NotGiven $wait_seconds = NotGiven::Value, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/status/text', get_defined_vars());
    }

    /**
     * Post a video as a status update.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param Media $file
     * @param list<Address>|NotGiven $audience Who can see it. Everyone in the address book when left out.
     * @param string|null|NotGiven $caption The words under the file. The marks for bold and italic work here too.
     * @param Address|null|NotGiven $group Post it in the status of this group. Its members see it, and `audience` stays empty.
     * @param bool|NotGiven $reshare Let the people who see it share it further.
     * @param int|null|NotGiven $send_at Unix time in seconds to post it at. It is posted at once when left out.
     * @param int|NotGiven $wait_seconds Wait up to this many seconds for WhatsApp's answer.
     * @return Message
     */
    public function postVideo(string $device, array|File $file, array|NotGiven $audience = NotGiven::Value, string|null|NotGiven $caption = NotGiven::Value, string|null|NotGiven $group = NotGiven::Value, bool|NotGiven $reshare = NotGiven::Value, int|null|NotGiven $send_at = NotGiven::Value, int|NotGiven $wait_seconds = NotGiven::Value, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/status/video', get_defined_vars());
    }

    /**
     * Post a voice note as a status update. Any audio file is converted.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param Media $file
     * @param list<Address>|NotGiven $audience Who can hear it. Everyone in the address book when left out.
     * @param Address|null|NotGiven $group Post it in the status of this group. Its members see it, and `audience` stays empty.
     * @param bool|NotGiven $reshare Let the people who see it share it further.
     * @param int|null|NotGiven $send_at Unix time in seconds to post it at. It is posted at once when left out.
     * @param int|NotGiven $wait_seconds Wait up to this many seconds for WhatsApp's answer.
     * @return Message
     */
    public function postVoice(string $device, array|File $file, array|NotGiven $audience = NotGiven::Value, string|null|NotGiven $group = NotGiven::Value, bool|NotGiven $reshare = NotGiven::Value, int|null|NotGiven $send_at = NotGiven::Value, int|NotGiven $wait_seconds = NotGiven::Value, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/status/voice', get_defined_vars());
    }

    /**
     * Show a status that is out already to more people, for the rest of its 24 hours.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $id The id of the message, from the answer to sending it or from an event.
     * @param list<string> $audience The people who should see the status too, by phone number.
     * @return Message
     */
    public function sendMore(string $device, string $id, array $audience, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/status/{id}/audience', get_defined_vars());
    }
}
