<?php
// Made by clients/make.mjs from /v1/openapi.json. Do not change it by hand.

namespace WavePost\Api;

use WavePost\{File, Gateway, NotGiven, Types};

/**
 * @phpstan-import-type Done from Types
 * @phpstan-import-type Key from Types
 * @phpstan-import-type Limits from Types
 * @phpstan-import-type NewKey from Types
 * @phpstan-import-type Scope from Types
 */
final class Keys
{
    public function __construct(private readonly Gateway $gateway)
    {
    }

    /**
     * Change the name, permissions, devices, end, limits, addresses or pace of an API key. Its secret stays.
     *
     * @param string $id The id of the key, from `keys.list`. It is not the key itself.
     * @param list<string>|null|NotGiven $addresses An empty list means all addresses.
     * @param list<string>|null|NotGiven $devices An empty list means all devices.
     * @param int|null|NotGiven $expires_at Unix time in seconds. 0 takes the end away.
     * @param array{approval?: bool, hours?: array{days?: list<int>, from: string, outside?: bool, timezone: string, until: string}|null, messages_per_day?: int|null, only_to?: list<string>}|null|NotGiven $limits An empty object takes the limits away.
     * @param string|null|NotGiven $name Everything that is left out stays as it is.
     * @param list<'read'|'send'|'manage'|'privacy'|'delete'|'session'|'admin'|'files'>|null|NotGiven $permissions What the key may do from now on.
     * @param int|null|NotGiven $requests_per_minute So many requests a minute at most. 0 takes the limit away.
     * @return Key
     */
    public function change(string $id, array|null|NotGiven $addresses = NotGiven::Value, array|null|NotGiven $devices = NotGiven::Value, int|null|NotGiven $expires_at = NotGiven::Value, array|null|NotGiven $limits = NotGiven::Value, string|null|NotGiven $name = NotGiven::Value, array|null|NotGiven $permissions = NotGiven::Value, int|null|NotGiven $requests_per_minute = NotGiven::Value, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('PATCH', '/v1/keys/{id}', get_defined_vars());
    }

    /**
     * Create an API key with its own permissions and devices.
     *
     * @param string $name What the key is for, so that you know it again.
     * @param list<Scope> $permissions What the key may do. Give each key only what it needs.
     * @param list<string>|NotGiven $addresses The only addresses it works from, such as `203.0.113.7` or `10.0.0.0/8`. All when left out.
     * @param list<string>|NotGiven $devices The only devices this key may use. All devices when left out.
     * @param int|null|NotGiven $expires_at Unix time in seconds. The key never expires when left out.
     * @param Limits|null|NotGiven $limits For a script or an AI agent: whom it may write to, how much, when, and whether a person approves each message.
     * @param int|null|NotGiven $requests_per_minute So many requests a minute at most. The next one gets 429 and how long to wait. No limit when left out.
     * @return NewKey
     */
    public function create(string $name, array $permissions, array|NotGiven $addresses = NotGiven::Value, array|NotGiven $devices = NotGiven::Value, int|null|NotGiven $expires_at = NotGiven::Value, array|null|NotGiven $limits = NotGiven::Value, int|null|NotGiven $requests_per_minute = NotGiven::Value, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/keys', get_defined_vars());
    }

    /**
     * List the API keys. Their secrets are not stored.
     *
     * @return list<Key>
     */
    public function list(): array
    {
        return $this->gateway->call('GET', '/v1/keys', get_defined_vars());
    }

    /**
     * Revoke an API key. It stops working at once.
     *
     * @param string $id The id of the key, from `keys.list`. It is not the key itself.
     * @return Done
     */
    public function revoke(string $id, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('DELETE', '/v1/keys/{id}', get_defined_vars());
    }
}
