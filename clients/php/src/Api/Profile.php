<?php
// Made by clients/make.mjs from /v1/openapi.json. Do not change it by hand.

namespace WavePost\Api;

use WavePost\{File, Gateway, NotGiven, Types};

/**
 * @phpstan-import-type Done from Types
 * @phpstan-import-type LinkedDevice from Types
 * @phpstan-import-type Media from Types
 * @phpstan-import-type Presence from Types
 */
final class Profile
{
    public function __construct(private readonly Gateway $gateway)
    {
    }

    /**
     * List the phone and the programs that are linked to this number. WhatsApp tells their numbers, not their names.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @return list<LinkedDevice>
     */
    public function devices(string $device): array
    {
        return $this->gateway->call('GET', '/v1/devices/{device}/profile/devices', get_defined_vars());
    }

    /**
     * Show this number as online or offline. While it is online, its phone stays silent for new messages.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param Presence $presence Whether people see this number as online.
     * @return Done
     */
    public function presence(string $device, string $presence, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('PUT', '/v1/devices/{device}/profile/presence', get_defined_vars());
    }

    /**
     * Remove the short text status.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @return Done
     */
    public function removeNote(string $device, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('DELETE', '/v1/devices/{device}/profile/note', get_defined_vars());
    }

    /**
     * Remove the profile picture.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @return Done
     */
    public function removePicture(string $device, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('DELETE', '/v1/devices/{device}/profile/picture', get_defined_vars());
    }

    /**
     * Change the about text.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string|NotGiven $about The line under the name. Empty takes it away.
     * @return Done
     */
    public function setAbout(string $device, string|NotGiven $about = NotGiven::Value, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('PUT', '/v1/devices/{device}/profile/about', get_defined_vars());
    }

    /**
     * Change the name other people see.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $name The name people see who have not saved this number.
     * @return Done
     */
    public function setName(string $device, string $name, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('PUT', '/v1/devices/{device}/profile/name', get_defined_vars());
    }

    /**
     * Set a short text status with an emoji that can end by itself.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $text The note people see at the picture of this number.
     * @param string|null|NotGiven $emoji One emoji beside the note.
     * @param int|null|NotGiven $ends_after_seconds How long the note stays. Without it, until you remove it.
     * @return Done
     */
    public function setNote(string $device, string $text, string|null|NotGiven $emoji = NotGiven::Value, int|null|NotGiven $ends_after_seconds = NotGiven::Value, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('PUT', '/v1/devices/{device}/profile/note', get_defined_vars());
    }

    /**
     * Change the profile picture.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param Media $picture
     * @return Done
     */
    public function setPicture(string $device, array|File $picture, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('PUT', '/v1/devices/{device}/profile/picture', get_defined_vars());
    }
}
