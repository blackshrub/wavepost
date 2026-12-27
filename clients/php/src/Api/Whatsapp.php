<?php
// Made by clients/make.mjs from /v1/openapi.json. Do not change it by hand.

namespace WavePost\Api;

use WavePost\{File, Gateway, NotGiven, Types};

/**
 * @phpstan-import-type Node from Types
 * @phpstan-import-type NodeAnswer from Types
 * @phpstan-import-type WhatsAppBot from Types
 */
final class Whatsapp
{
    public function __construct(private readonly Gateway $gateway)
    {
    }

    /**
     * List the AI bots that WhatsApp itself offers.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @return list<WhatsAppBot>
     */
    public function bots(string $device): array
    {
        return $this->gateway->call('GET', '/v1/devices/{device}/whatsapp/bots', get_defined_vars());
    }

    /**
     * Send a piece of WhatsApp's own protocol. For an `iq` the answer comes back.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param Node $node
     * @return NodeAnswer
     */
    public function node(string $device, array $node, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/whatsapp/node', get_defined_vars());
    }

    /**
     * Ask WhatsApp a question by the number of its document, or change something with it.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $document The number of the document, such as `9926858900719341`.
     * @param string|null|NotGiven $name What the document is called.
     * @param mixed|NotGiven $variables What the document asks for, as JSON.
     * @return mixed
     */
    public function query(string $device, string $document, string|null|NotGiven $name = NotGiven::Value, mixed $variables = NotGiven::Value, ?string $idempotencyKey = null): mixed
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/whatsapp/query', get_defined_vars());
    }
}
