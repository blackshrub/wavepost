<?php
// Made by clients/make.mjs from /v1/openapi.json. Do not change it by hand.

namespace WavePost\Api;

use WavePost\{File, Gateway, NotGiven, Types};

/**
 * @phpstan-import-type Done from Types
 * @phpstan-import-type OptOut from Types
 */
final class OptOuts
{
    public function __construct(private readonly Gateway $gateway)
    {
    }

    /**
     * Leave a person out of every blast.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $contact A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
     * @return Done
     */
    public function add(string $device, string $contact, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('PUT', '/v1/devices/{device}/opt-outs/{contact}', get_defined_vars());
    }

    /**
     * List the people who get no blasts.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @return list<OptOut>
     */
    public function list(string $device): array
    {
        return $this->gateway->call('GET', '/v1/devices/{device}/opt-outs', get_defined_vars());
    }

    /**
     * Let a person get blasts again. Only do this when they agreed.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $contact A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
     * @return Done
     */
    public function remove(string $device, string $contact, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('DELETE', '/v1/devices/{device}/opt-outs/{contact}', get_defined_vars());
    }
}
