<?php
// Made by clients/make.mjs from /v1/openapi.json. Do not change it by hand.

namespace WavePost\Api;

use WavePost\{File, Gateway, NotGiven, Types};

/**
 * @phpstan-import-type Blast from Types
 * @phpstan-import-type Content from Types
 * @phpstan-import-type Person from Types
 * @phpstan-import-type Preview from Types
 * @phpstan-import-type Recipient from Types
 * @phpstan-import-type SheetTab from Types
 */
final class Blasts
{
    public function __construct(private readonly Gateway $gateway)
    {
    }

    /**
     * End a blast. Nobody else gets it.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $id The id of the blast, from the answer to `blasts.create`.
     * @return Blast
     */
    public function cancel(string $device, string $id, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/blasts/{id}/cancel', get_defined_vars());
    }

    /**
     * Send one message to many people with a pause between them. Only write to people who agreed to it.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param Content $content Every text in it may hold places such as `{{name}}`. `{{phone}}` always works.
     * @param string $name What you call the blast in lists.
     * @param bool|NotGiven $check_numbers Leave out numbers that are not on WhatsApp instead of trying them.
     * @param string|null|NotGiven $csv A table with a header line. The column `phone` is needed, every other column fills the place of its name.
     * @param string|null|NotGiven $follow_up The follow-up that starts for each person who got the message. Its first wait begins then.
     * @param int|null|NotGiven $interval_seconds The pause between two people, 1 to 86400. 5 when left out. Some variation is added.
     * @param list<string>|NotGiven $labels Everyone in the chats with one of these labels, by id or name, beside the people named here. `{{name}}` is the name you know them by.
     * @param list<Person>|NotGiven $recipients The people, or use `csv`.
     * @param SheetTab|null|NotGiven $sheet Or a tab of a Google Sheet that is connected with a webhook. It is read once, now.
     * @param list<string>|NotGiven $skip_blasts Ids of earlier blasts. Whoever got one of them, or is still in its line, is left out of this one.
     * @param int|null|NotGiven $starts_at Unix time in seconds. Starts now when left out.
     * @return Blast
     */
    public function create(string $device, array $content, string $name, bool|NotGiven $check_numbers = NotGiven::Value, string|null|NotGiven $csv = NotGiven::Value, string|null|NotGiven $follow_up = NotGiven::Value, int|null|NotGiven $interval_seconds = NotGiven::Value, array|NotGiven $labels = NotGiven::Value, array|NotGiven $recipients = NotGiven::Value, array|null|NotGiven $sheet = NotGiven::Value, array|NotGiven $skip_blasts = NotGiven::Value, int|null|NotGiven $starts_at = NotGiven::Value, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/blasts', get_defined_vars());
    }

    /**
     * Read how far a blast got.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $id The id of the blast, from the answer to `blasts.create`.
     * @return Blast
     */
    public function get(string $device, string $id): array
    {
        return $this->gateway->call('GET', '/v1/devices/{device}/blasts/{id}', get_defined_vars());
    }

    /**
     * List the blasts with how far they got, newest first.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string|null|NotGiven $status Only blasts in this state.
     * @return list<Blast>
     */
    public function list(string $device, string|null|NotGiven $status = NotGiven::Value): array
    {
        return $this->gateway->call('GET', '/v1/devices/{device}/blasts', get_defined_vars());
    }

    /**
     * Pause a blast.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $id The id of the blast, from the answer to `blasts.create`.
     * @return Blast
     */
    public function pause(string $device, string $id, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/blasts/{id}/pause', get_defined_vars());
    }

    /**
     * Check a list of people and see the first messages, without sending anything.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param Content $content Every text in it may hold places such as `{{name}}`. `{{phone}}` always works.
     * @param string $name What you call the blast in lists.
     * @param bool|NotGiven $check_numbers Leave out numbers that are not on WhatsApp instead of trying them.
     * @param string|null|NotGiven $csv A table with a header line. The column `phone` is needed, every other column fills the place of its name.
     * @param string|null|NotGiven $follow_up The follow-up that starts for each person who got the message. Its first wait begins then.
     * @param int|null|NotGiven $interval_seconds The pause between two people, 1 to 86400. 5 when left out. Some variation is added.
     * @param list<string>|NotGiven $labels Everyone in the chats with one of these labels, by id or name, beside the people named here. `{{name}}` is the name you know them by.
     * @param list<Person>|NotGiven $recipients The people, or use `csv`.
     * @param SheetTab|null|NotGiven $sheet Or a tab of a Google Sheet that is connected with a webhook. It is read once, now.
     * @param list<string>|NotGiven $skip_blasts Ids of earlier blasts. Whoever got one of them, or is still in its line, is left out of this one.
     * @param int|null|NotGiven $starts_at Unix time in seconds. Starts now when left out.
     * @return Preview
     */
    public function preview(string $device, array $content, string $name, bool|NotGiven $check_numbers = NotGiven::Value, string|null|NotGiven $csv = NotGiven::Value, string|null|NotGiven $follow_up = NotGiven::Value, int|null|NotGiven $interval_seconds = NotGiven::Value, array|NotGiven $labels = NotGiven::Value, array|NotGiven $recipients = NotGiven::Value, array|null|NotGiven $sheet = NotGiven::Value, array|NotGiven $skip_blasts = NotGiven::Value, int|null|NotGiven $starts_at = NotGiven::Value, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/blasts/preview', get_defined_vars());
    }

    /**
     * List the people of a blast and what happened to each message.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $id The id of the blast, from the answer to `blasts.create`.
     * @param int|NotGiven $after Continue after the `n` of the last one you have.
     * @param int|null|NotGiven $limit 1 to 1000, 100 when left out.
     * @param string|null|NotGiven $status Only people whose message is in this state.
     * @return list<Recipient>
     */
    public function recipients(string $device, string $id, int|NotGiven $after = NotGiven::Value, int|null|NotGiven $limit = NotGiven::Value, string|null|NotGiven $status = NotGiven::Value): array
    {
        return $this->gateway->call('GET', '/v1/devices/{device}/blasts/{id}/recipients', get_defined_vars());
    }

    /**
     * Continue a paused blast.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $id The id of the blast, from the answer to `blasts.create`.
     * @return Blast
     */
    public function resume(string $device, string $id, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/blasts/{id}/resume', get_defined_vars());
    }

    /**
     * Send a blast once more to everyone it failed for. Nobody who got it gets it twice.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $id The id of the blast, from the answer to `blasts.create`.
     * @return Blast
     */
    public function retry(string $device, string $id, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/blasts/{id}/retry', get_defined_vars());
    }
}
