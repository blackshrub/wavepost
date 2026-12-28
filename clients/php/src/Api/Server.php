<?php
// Made by clients/make.mjs from /v1/openapi.json. Do not change it by hand.

namespace WavePost\Api;

use WavePost\{File, Gateway, NotGiven, Types};

/**
 * @phpstan-import-type Active from Types
 * @phpstan-import-type Condition from Types
 * @phpstan-import-type Done from Types
 * @phpstan-import-type Line from Types
 * @phpstan-import-type Metrics from Types
 * @phpstan-import-type Page from Types
 * @phpstan-import-type Release from Types
 * @phpstan-import-type ServerInfo from Types
 * @phpstan-import-type Stats from Types
 */
final class Server
{
    public function __construct(private readonly Gateway $gateway)
    {
    }

    /**
     * Read who did what in the last 90 days: each request that changed something, its key, its address and how it ended.
     *
     * @param int|null|NotGiven $before Continue from `next_before` of the page you have.
     * @param string|null|NotGiven $device Only what was done on this device.
     * @param bool|NotGiven $failed Only what was refused or failed.
     * @param string|null|NotGiven $key The id of an API key, or `owner`.
     * @param int|null|NotGiven $limit 1 to 1000, 100 when left out.
     * @param string|null|NotGiven $operation Such as `messages.send`, or `messages` for all of that area.
     * @param int|null|NotGiven $since Unix seconds.
     * @param int|null|NotGiven $until Unix seconds.
     * @return Page
     */
    public function audit(int|null|NotGiven $before = NotGiven::Value, string|null|NotGiven $device = NotGiven::Value, bool|NotGiven $failed = NotGiven::Value, string|null|NotGiven $key = NotGiven::Value, int|null|NotGiven $limit = NotGiven::Value, string|null|NotGiven $operation = NotGiven::Value, int|null|NotGiven $since = NotGiven::Value, int|null|NotGiven $until = NotGiven::Value): array
    {
        return $this->gateway->call('GET', '/v1/server/audit', get_defined_vars());
    }

    /**
     * Change settings of the server. They are checked, kept in `settings.env` in its data folder, and count from its next start on. The answer shows every setting as it will be.
     *
     * @param array<string, string|null> $settings Such as `{"WAVEPOST_KEEP_FILES_DAYS": "90"}`. `null` takes a setting away. docs/settings.md lists all of them.
     * @return list<Active>
     */
    public function changeSettings(array $settings, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('PATCH', '/v1/server/settings', get_defined_vars(), maps: ['settings']);
    }

    /**
     * Read how the server is doing, in words: the disk, memory, faults, the bucket, the live copy and its version, and what to do about each.
     *
     * @return Condition
     */
    public function health(): array
    {
        return $this->gateway->call('GET', '/v1/server/health', get_defined_vars());
    }

    /**
     * Read the version and the limits of this server, and whether a newer version is out.
     *
     * @return ServerInfo
     */
    public function info(): array
    {
        return $this->gateway->call('GET', '/v1/server', get_defined_vars());
    }

    /**
     * Read the last 300 warnings and errors of this server, newest first. They are kept until it ends.
     *
     * @return list<Line>
     */
    public function log(): array
    {
        return $this->gateway->call('GET', '/v1/server/log', get_defined_vars());
    }

    /**
     * Read what the server handled since its start, and the memory and disk it uses.
     *
     * @return Metrics
     */
    public function metrics(): array
    {
        return $this->gateway->call('GET', '/v1/server/metrics', get_defined_vars());
    }

    /**
     * End the program in order and start it again at once. Numbers are back within seconds, and nothing that waits is lost.
     *
     * @return Done
     */
    public function restart(?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/server/restart', get_defined_vars());
    }

    /**
     * Read which settings the server was started with. A secret is only named.
     *
     * @return list<Active>
     */
    public function settings(): array
    {
        return $this->gateway->call('GET', '/v1/server/settings', get_defined_vars());
    }

    /**
     * Count the messages of all your devices: by day or hour, by kind, by hour of the day, and the busiest chats.
     *
     * @param string|null|NotGiven $chat Only this chat. For a group the answer also says who wrote most.
     * @param int|null|NotGiven $days This many days, today included: 1 to 366, 30 when left out.
     * @param 'day'|'hour'|NotGiven $each One number per day, or per hour for at most 31 days.
     * @param string|null|NotGiven $time_zone Such as `Europe/London`. Where a day begins depends on it. UTC when left out.
     * @return Stats
     */
    public function stats(string|null|NotGiven $chat = NotGiven::Value, int|null|NotGiven $days = NotGiven::Value, string|NotGiven $each = NotGiven::Value, string|null|NotGiven $time_zone = NotGiven::Value): array
    {
        return $this->gateway->call('GET', '/v1/server/stats', get_defined_vars());
    }

    /**
     * Install the newest version and start it. It is fetched from our releases, its signature is checked, and it first opens a copy of your data. If it does not start, the version before goes on. Takes up to a few minutes, and numbers are away for seconds.
     *
     * @return Release
     */
    public function update(?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/server/update', get_defined_vars());
    }
}
