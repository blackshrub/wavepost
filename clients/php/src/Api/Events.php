<?php
// Made by clients/make.mjs from /v1/openapi.json. Do not change it by hand.

namespace WavePost\Api;

use WavePost\{File, Gateway, NotGiven, Types};

/**
 * @phpstan-import-type Event from Types
 */
final class Events
{
    public function __construct(private readonly Gateway $gateway)
    {
    }

    /**
     * Read what happened since the last event you know, or wait for the next one. The live stream is at `/v1/events`.
     *
     * @param int|null|NotGiven $after The `id` of the last event you have. 0 starts at the oldest that is kept, and so does leaving it out, except together with `wait_seconds`: that starts now.
     * @param string|null|NotGiven $device Only what happens on this device.
     * @param string|null|NotGiven $events Only these, with commas between them: `message`, or `message.*` for a group of them. `message` is one that came in.
     * @param int|null|NotGiven $limit 1 to 1000, 100 when left out.
     * @param int|NotGiven $wait_seconds Wait up to this long, 1 to 50 seconds, when nothing has happened yet. The answer comes with the first event.
     * @return list<Event>
     */
    public function list(int|null|NotGiven $after = NotGiven::Value, string|null|NotGiven $device = NotGiven::Value, string|null|NotGiven $events = NotGiven::Value, int|null|NotGiven $limit = NotGiven::Value, int|NotGiven $wait_seconds = NotGiven::Value): array
    {
        return $this->gateway->call('GET', '/v1/events/log', get_defined_vars());
    }
}
