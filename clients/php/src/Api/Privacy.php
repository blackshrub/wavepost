<?php
// Made by clients/make.mjs from /v1/openapi.json. Do not change it by hand.

namespace WavePost\Api;

use WavePost\{File, Gateway, NotGiven, Types};

/**
 * @phpstan-import-type Done from Types
 * @phpstan-import-type Privacy from Types
 */
final class Privacy
{
    public function __construct(private readonly Gateway $gateway)
    {
    }

    /**
     * Change who can see or do one thing.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param 'last_seen'|'online'|'picture'|'about'|'group_add'|'read_receipts'|'calls'|'messages'|'stickers'|'defense' $setting What it is about, such as the last time online or the picture.
     * @param 'everyone'|'contacts'|'nobody'|'contacts_except'|'chosen_contacts'|'chosen_list'|'same_as_last_seen'|'known'|'off'|'on' $value Who may see it.
     * @return Done
     */
    public function change(string $device, string $setting, string $value, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('PUT', '/v1/devices/{device}/privacy/{setting}', get_defined_vars());
    }

    /**
     * Read who can see what of this number.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @return Privacy
     */
    public function get(string $device): array
    {
        return $this->gateway->call('GET', '/v1/devices/{device}/privacy', get_defined_vars());
    }

    /**
     * Choose whether the phone and all linked devices of this number make previews of links.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param bool $on `true` makes previews, `false` stops them.
     * @return Done
     */
    public function linkPreviews(string $device, bool $on, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('PUT', '/v1/devices/{device}/privacy/link-previews', get_defined_vars());
    }

    /**
     * Set the timer that new chats begin with. 0 lets messages stay.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param int $seconds 0, 86400, 604800 or 7776000.
     * @return Done
     */
    public function newChatsDisappear(string $device, int $seconds, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('PUT', '/v1/devices/{device}/privacy/new-chats-disappear', get_defined_vars());
    }
}
