<?php
// Made by clients/make.mjs from /v1/openapi.json. Do not change it by hand.

namespace WavePost\Api;

use WavePost\{File, Gateway, NotGiven, Types};

/**
 * @phpstan-import-type Done from Types
 */
final class QuickReplies
{
    public function __construct(private readonly Gateway $gateway)
    {
    }

    /**
     * Delete a quick reply.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $id The id of the quick reply, from `quick_replies.list`.
     * @return Done
     */
    public function delete(string $device, string $id, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('DELETE', '/v1/devices/{device}/quick-replies/{id}', get_defined_vars());
    }

    /**
     * Save a quick reply that also appears in WhatsApp Business.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $id The id of the quick reply, from `quick_replies.list`.
     * @param string $message The words it writes.
     * @param string $shortcut What you type after `/`.
     * @param list<string>|NotGiven $keywords Other words that find it in the app.
     * @return Done
     */
    public function save(string $device, string $id, string $message, string $shortcut, array|NotGiven $keywords = NotGiven::Value, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('PUT', '/v1/devices/{device}/quick-replies/{id}', get_defined_vars());
    }
}
