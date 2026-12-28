<?php
// Made by clients/make.mjs from /v1/openapi.json. Do not change it by hand.

namespace WavePost\Api;

use WavePost\{File, Gateway, NotGiven, Types};

/**
 * @phpstan-import-type Begin from Types
 * @phpstan-import-type Content from Types
 * @phpstan-import-type Destination from Types
 * @phpstan-import-type Extras from Types
 * @phpstan-import-type Repeat from Types
 * @phpstan-import-type Schedule from Types
 */
final class Schedules
{
    public function __construct(private readonly Gateway $gateway)
    {
    }

    /**
     * End a schedule for good.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $id The id of the schedule, from `schedules.list`.
     * @return Schedule
     */
    public function cancel(string $device, string $id, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/schedules/{id}/cancel', get_defined_vars());
    }

    /**
     * Send a message later, or let a bot begin, once or every hour, day, week or month.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param int $first_at The first time, in Unix seconds.
     * @param Destination $to
     * @param Begin|null|NotGiven $bot A bot begins a conversation at that time, in place of a message.
     * @param Content|null|NotGiven $content What to send. Leave it out when a bot begins instead.
     * @param int|null|NotGiven $day_of_month For a monthly repeat, 1 to 31. A shorter month uses its last day.
     * @param int|null|NotGiven $ends_at No more after this moment, in Unix seconds.
     * @param Extras|NotGiven $extras
     * @param int|null|NotGiven $most Stop after this many messages.
     * @param string|null|NotGiven $name Your own name for it.
     * @param Repeat|NotGiven $repeat How often it goes out again. Without it, once.
     * @param string|null|NotGiven $timezone The clock the repeats follow, such as `Europe/London`. Summer time is taken into account. UTC when left out.
     * @param list<int>|NotGiven $weekdays For a weekly repeat: 0 or 7 is Sunday, 6 is Saturday. The day of `first_at` when left out.
     * @return Schedule
     */
    public function create(string $device, int $first_at, string $to, array|null|NotGiven $bot = NotGiven::Value, array|null|NotGiven $content = NotGiven::Value, int|null|NotGiven $day_of_month = NotGiven::Value, int|null|NotGiven $ends_at = NotGiven::Value, array|NotGiven $extras = NotGiven::Value, int|null|NotGiven $most = NotGiven::Value, string|null|NotGiven $name = NotGiven::Value, string|NotGiven $repeat = NotGiven::Value, string|null|NotGiven $timezone = NotGiven::Value, array|NotGiven $weekdays = NotGiven::Value, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/schedules', get_defined_vars());
    }

    /**
     * Read one schedule.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $id The id of the schedule, from `schedules.list`.
     * @return Schedule
     */
    public function get(string $device, string $id): array
    {
        return $this->gateway->call('GET', '/v1/devices/{device}/schedules/{id}', get_defined_vars());
    }

    /**
     * List the messages planned for later, the next one first.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string|null|NotGiven $status Only schedules in this state.
     * @return list<Schedule>
     */
    public function list(string $device, string|null|NotGiven $status = NotGiven::Value): array
    {
        return $this->gateway->call('GET', '/v1/devices/{device}/schedules', get_defined_vars());
    }

    /**
     * Pause a schedule.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $id The id of the schedule, from `schedules.list`.
     * @return Schedule
     */
    public function pause(string $device, string $id, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/schedules/{id}/pause', get_defined_vars());
    }

    /**
     * Continue a paused schedule. What it missed is not sent afterwards.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $id The id of the schedule, from `schedules.list`.
     * @return Schedule
     */
    public function resume(string $device, string $id, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/schedules/{id}/resume', get_defined_vars());
    }
}
