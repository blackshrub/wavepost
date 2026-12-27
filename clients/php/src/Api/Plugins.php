<?php
// Made by clients/make.mjs from /v1/openapi.json. Do not change it by hand.

namespace WavePost\Api;

use WavePost\{File, Gateway, NotGiven, Types};

/**
 * @phpstan-import-type Done from Types
 * @phpstan-import-type Plugin from Types
 * @phpstan-import-type PluginHead from Types
 * @phpstan-import-type PluginLog from Types
 * @phpstan-import-type Scope from Types
 * @phpstan-import-type WithSource from Types
 */
final class Plugins
{
    public function __construct(private readonly Gateway $gateway)
    {
    }

    /**
     * List the plugins that come with WavePost, with the settings each one has.
     *
     * @return list<PluginHead>
     */
    public function catalog(): array
    {
        return $this->gateway->call('GET', '/v1/plugins/catalog', get_defined_vars());
    }

    /**
     * Remove a plugin with everything it kept.
     *
     * @param string $id The id of the plugin, from `plugins.list`.
     * @return Done
     */
    public function delete(string $id, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('DELETE', '/v1/plugins/{id}', get_defined_vars());
    }

    /**
     * Read one plugin with its source.
     *
     * @param string $id The id of the plugin, from `plugins.list`.
     * @return WithSource
     */
    public function get(string $id): array
    {
        return $this->gateway->call('GET', '/v1/plugins/{id}', get_defined_vars());
    }

    /**
     * Install a plugin from the catalog or from its source. An id that is there already gets the new source and keeps its settings.
     *
     * @param string|null|NotGiven $device The only device it hears and uses. `*`, or nothing, for all of them.
     * @param string|null|NotGiven $from The id of a plugin from `plugins.catalog`.
     * @param list<Scope>|null|NotGiven $permissions What it may do. `read` and `send` when you leave this out.
     * @param array<string, mixed>|NotGiven $settings Values for its fields, by name.
     * @param string|null|NotGiven $source Or the plugin itself: one JavaScript file.
     * @return Plugin
     */
    public function install(string|null|NotGiven $device = NotGiven::Value, string|null|NotGiven $from = NotGiven::Value, array|null|NotGiven $permissions = NotGiven::Value, array|NotGiven $settings = NotGiven::Value, string|null|NotGiven $source = NotGiven::Value, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/plugins', get_defined_vars(), maps: ['settings']);
    }

    /**
     * List the plugins, and how each one does.
     *
     * @return list<Plugin>
     */
    public function list(): array
    {
        return $this->gateway->call('GET', '/v1/plugins', get_defined_vars());
    }

    /**
     * Read the last lines a plugin wrote, and how many events it missed.
     *
     * @param string $id The id of the plugin, from `plugins.list`.
     * @return PluginLog
     */
    public function log(string $id): array
    {
        return $this->gateway->call('GET', '/v1/plugins/{id}/log', get_defined_vars());
    }

    /**
     * Change the settings, the permissions or the device of a plugin, pause it, or let it go on.
     *
     * @param string $id The id of the plugin, from `plugins.list`.
     * @param string|null|NotGiven $device The only device it hears and uses. `*` for all of them.
     * @param bool|null|NotGiven $paused The webhook stays and gets nothing.
     * @param list<'read'|'send'|'manage'|'privacy'|'delete'|'session'|'admin'|'files'>|null|NotGiven $permissions What it may do from now on. Left out, this stays as it is.
     * @param array<string, mixed>|NotGiven $settings Only the settings you send change. `null` takes one away.
     * @return Plugin
     */
    public function update(string $id, string|null|NotGiven $device = NotGiven::Value, bool|null|NotGiven $paused = NotGiven::Value, array|null|NotGiven $permissions = NotGiven::Value, array|NotGiven $settings = NotGiven::Value, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('PATCH', '/v1/plugins/{id}', get_defined_vars(), maps: ['settings']);
    }
}
