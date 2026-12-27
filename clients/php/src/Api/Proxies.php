<?php
// Made by clients/make.mjs from /v1/openapi.json. Do not change it by hand.

namespace WavePost\Api;

use WavePost\{File, Gateway, NotGiven, Types};

/**
 * @phpstan-import-type Done from Types
 * @phpstan-import-type Listed from Types
 * @phpstan-import-type ProxyTried from Types
 */
final class Proxies
{
    public function __construct(private readonly Gateway $gateway)
    {
    }

    /**
     * Add a proxy to the shared list. Some numbers move to it, and all others keep theirs.
     *
     * @param string $address Such as `socks5://user:password@host:1080`.
     * @param int|null|NotGiven $most So many numbers go through it at most, for a provider that allows only some.
     * @return Listed
     */
    public function add(string $address, int|null|NotGiven $most = NotGiven::Value, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/proxies', get_defined_vars());
    }

    /**
     * Give a proxy of the shared list another address.
     *
     * @param string $proxy The id of the proxy, from `proxies.list`.
     * @param string $address The new address. The numbers of the old one move here.
     * @param int|null|NotGiven $most So many numbers go through it at most. Left out, there is no limit.
     * @return Listed
     */
    public function change(string $proxy, string $address, int|null|NotGiven $most = NotGiven::Value, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('PUT', '/v1/proxies/{proxy}', get_defined_vars());
    }

    /**
     * List the proxies your numbers share, and which number goes through which.
     *
     * @return list<Listed>
     */
    public function list(): array
    {
        return $this->gateway->call('GET', '/v1/proxies', get_defined_vars());
    }

    /**
     * Take a proxy off the shared list. Its numbers move to the others.
     *
     * @param string $proxy The id of the proxy, from `proxies.list`.
     * @return Done
     */
    public function remove(string $proxy, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('DELETE', '/v1/proxies/{proxy}', get_defined_vars());
    }

    /**
     * Try a proxy: whether WhatsApp can be reached through it, from which address it leaves, and in which country.
     *
     * @param string $proxy The id of the proxy, from `proxies.list`.
     * @return ProxyTried
     */
    public function test(string $proxy, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/proxies/{proxy}/test', get_defined_vars());
    }
}
