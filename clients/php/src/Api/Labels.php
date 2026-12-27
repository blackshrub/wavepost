<?php
// Made by clients/make.mjs from /v1/openapi.json. Do not change it by hand.

namespace WavePost\Api;

use WavePost\{File, Gateway, NotGiven, Types};

/**
 * @phpstan-import-type Done from Types
 * @phpstan-import-type Label from Types
 */
final class Labels
{
    public function __construct(private readonly Gateway $gateway)
    {
    }

    /**
     * Put a label on a chat.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $label The id of the label, from `labels.list`.
     * @param string $chat A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
     * @return Done
     */
    public function add(string $device, string $label, string $chat, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/labels/{label}/chats/{chat}', get_defined_vars());
    }

    /**
     * Put a label on one message.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $label The id of the label, from `labels.list`.
     * @param string $id The id of the message, from the answer to sending it or from an event.
     * @return Done
     */
    public function addMessage(string $device, string $label, string $id, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/labels/{label}/messages/{id}', get_defined_vars());
    }

    /**
     * Delete a label.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $label The id of the label, from `labels.list`.
     * @return Done
     */
    public function delete(string $device, string $label, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('DELETE', '/v1/devices/{device}/labels/{label}', get_defined_vars());
    }

    /**
     * List the labels and the chats that carry them.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @return list<Label>
     */
    public function list(string $device): array
    {
        return $this->gateway->call('GET', '/v1/devices/{device}/labels', get_defined_vars());
    }

    /**
     * Create a label, or change the one with this id.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $label The id of the label, from `labels.list`.
     * @param string $name The name of the label.
     * @param int|null|NotGiven $color One of WhatsApp's 20 colours, 0 to 19. Left out, a label keeps the one it has.
     * @return Done
     */
    public function save(string $device, string $label, string $name, int|null|NotGiven $color = NotGiven::Value, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('PUT', '/v1/devices/{device}/labels/{label}', get_defined_vars());
    }

    /**
     * Take a label off a chat.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $label The id of the label, from `labels.list`.
     * @param string $chat A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
     * @return Done
     */
    public function take(string $device, string $label, string $chat, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('DELETE', '/v1/devices/{device}/labels/{label}/chats/{chat}', get_defined_vars());
    }

    /**
     * Take a label off one message.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $label The id of the label, from `labels.list`.
     * @param string $id The id of the message, from the answer to sending it or from an event.
     * @return Done
     */
    public function takeMessage(string $device, string $label, string $id, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('DELETE', '/v1/devices/{device}/labels/{label}/messages/{id}', get_defined_vars());
    }
}
