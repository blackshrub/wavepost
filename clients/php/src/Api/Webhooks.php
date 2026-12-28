<?php
// Made by clients/make.mjs from /v1/openapi.json. Do not change it by hand.

namespace WavePost\Api;

use WavePost\{File, Gateway, NotGiven, Types};

/**
 * @phpstan-import-type Address from Types
 * @phpstan-import-type Delivery from Types
 * @phpstan-import-type Done from Types
 * @phpstan-import-type Form from Types
 * @phpstan-import-type Resent from Types
 * @phpstan-import-type SheetScript from Types
 * @phpstan-import-type Tested from Types
 * @phpstan-import-type Webhook from Types
 */
final class Webhooks
{
    public function __construct(private readonly Gateway $gateway)
    {
    }

    /**
     * Send events to an address of yours, of one device or of all.
     *
     * @param bool|NotGiven $accept_invalid_certificate Accept a certificate that cannot be verified. Only for a receiver on your own network.
     * @param list<Address>|NotGiven $chats Only events of these chats. Empty means every chat.
     * @param int|NotGiven $collect_seconds Wait this many seconds after a message for more of the same chat, and give them in one event. Its `payload` is the first message, and `payload.messages` holds all of them. After a minute the event goes out in any case.
     * @param string|NotGiven $device The device to listen to. Every device when left out.
     * @param int|NotGiven $embed_files_mb Put the file of a message into its event as base64 when it is at most this many megabytes. Zero puts in none.
     * @param bool|NotGiven $embed_raw Put the message as WhatsApp sent it into its event as `payload.raw`, in the same JSON that `messages.raw` gives, where bytes are base64. Missing when `messages.raw` has nothing for it either.
     * @param bool|NotGiven $event_in_address Put the name of the event behind the address, such as `/messages-upsert`. Only with the form of Evolution API.
     * @param list<string>|NotGiven $events Event names, or `message.*` for a group of them. Empty means every event but `message.sent`, so that a bot that answers everything never answers itself.
     * @param Form|NotGiven $form Whose form the events have. With `evolution_api` a receiver that was written for Evolution API goes on without a change, and `events` takes its names, such as `MESSAGES_UPSERT`. With `waha` the same goes for WAHA and names such as `message.any`, with `openwa` for OpenWA and names such as `message.received`, and with `wuzapi` or `wuzapi_json` for WuzAPI and names such as `ReadReceipt`. With `google_sheets` every message that came or went is a row in your Google Sheet: `url` is the address of the script in it and `secret` the key in that script.
     * @param array<string, string>|NotGiven $headers Extra headers for the receiver, such as an authorization.
     * @param list<string>|NotGiven $kinds Only messages of these kinds, such as `text` or `image`. Empty means every kind. Other events are not affected.
     * @param bool|NotGiven $once Take one event and no more, for a program that asks something and waits for the answer. The webhook is gone when that event was delivered or given up.
     * @param int|NotGiven $pause_after_failures Pause this webhook by itself when this many events in a row could not be delivered. Zero never does. What comes meanwhile waits for up to a week, and one event is tried again at least every five minutes. When it is taken, all go on in their order. Saving the webhook, for example with `paused: false`, lets them go on at once.
     * @param bool|NotGiven $paused The webhook stays and gets nothing.
     * @param int|null|NotGiven $retries How many times an event is sent again when the receiver does not take it. Zero means one try and no more. Left out, it is ten times within about a day.
     * @param bool|NotGiven $retry_same_wait Wait equally long before every new try: `retry_wait_seconds`, or five seconds without it.
     * @param int|null|NotGiven $retry_wait_seconds Seconds before the second try. Each later wait is twice as long as the one before, up to eight hours. Left out, the waits go from five seconds to eight hours.
     * @param string|null|NotGiven $secret Signs every request. The server's own secret is used when you leave it out.
     * @param bool|NotGiven $skip_channels Nothing from channels.
     * @param bool|NotGiven $skip_direct Leave out chats with one person.
     * @param bool|NotGiven $skip_groups Nothing from groups.
     * @param bool|NotGiven $skip_own Leave out what this number sent itself.
     * @param bool|NotGiven $skip_statuses No statuses of contacts.
     * @param int|null|NotGiven $until Gone after this moment, in Unix seconds.
     * @param string|NotGiven $url Where to send the events. Several addresses are separated by commas. A queue server can stand here too: `amqp://user:password@host/vhost?queue=name` for RabbitMQ, `nats://host/subject`, `kafka://host/topic`, `sqs://key:secret@sqs.region.amazonaws.com/account/queue` or `pusher://key:secret@host/app`. Its password is shown as `***`, and stays as it is when you save it that way.
     * @return Webhook
     */
    public function create(bool|NotGiven $accept_invalid_certificate = NotGiven::Value, array|NotGiven $chats = NotGiven::Value, int|NotGiven $collect_seconds = NotGiven::Value, string|NotGiven $device = NotGiven::Value, int|NotGiven $embed_files_mb = NotGiven::Value, bool|NotGiven $embed_raw = NotGiven::Value, bool|NotGiven $event_in_address = NotGiven::Value, array|NotGiven $events = NotGiven::Value, string|NotGiven $form = NotGiven::Value, array|NotGiven $headers = NotGiven::Value, array|NotGiven $kinds = NotGiven::Value, bool|NotGiven $once = NotGiven::Value, int|NotGiven $pause_after_failures = NotGiven::Value, bool|NotGiven $paused = NotGiven::Value, int|null|NotGiven $retries = NotGiven::Value, bool|NotGiven $retry_same_wait = NotGiven::Value, int|null|NotGiven $retry_wait_seconds = NotGiven::Value, string|null|NotGiven $secret = NotGiven::Value, bool|NotGiven $skip_channels = NotGiven::Value, bool|NotGiven $skip_direct = NotGiven::Value, bool|NotGiven $skip_groups = NotGiven::Value, bool|NotGiven $skip_own = NotGiven::Value, bool|NotGiven $skip_statuses = NotGiven::Value, int|null|NotGiven $until = NotGiven::Value, string|NotGiven $url = NotGiven::Value, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/webhooks', get_defined_vars(), maps: ['headers']);
    }

    /**
     * Remove a webhook.
     *
     * @param string $id The id of the webhook, from `webhooks.list`.
     * @return Done
     */
    public function delete(string $id, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('DELETE', '/v1/webhooks/{id}', get_defined_vars());
    }

    /**
     * List what was sent to a webhook and how the receiver answered, newest first.
     *
     * @param string $id The id of the webhook, from `webhooks.list`.
     * @param int|null|NotGiven $before Continue before the `id` of the last one you have.
     * @param int|null|NotGiven $delivery Only the delivery with this `id`, and with it its tries.
     * @param int|null|NotGiven $limit 1 to 200, 50 when left out.
     * @param string|null|NotGiven $state `delivered`, `waiting` or `failed`.
     * @return list<Delivery>
     */
    public function deliveries(string $id, int|null|NotGiven $before = NotGiven::Value, int|null|NotGiven $delivery = NotGiven::Value, int|null|NotGiven $limit = NotGiven::Value, string|null|NotGiven $state = NotGiven::Value): array
    {
        return $this->gateway->call('GET', '/v1/webhooks/{id}/deliveries', get_defined_vars());
    }

    /**
     * Read one webhook.
     *
     * @param string $id The id of the webhook, from `webhooks.list`.
     * @return Webhook
     */
    public function get(string $id): array
    {
        return $this->gateway->call('GET', '/v1/webhooks/{id}', get_defined_vars());
    }

    /**
     * List the webhooks.
     *
     * @param string|null|NotGiven $device Only the webhooks of this device.
     * @return list<Webhook>
     */
    public function list(string|null|NotGiven $device = NotGiven::Value): array
    {
        return $this->gateway->call('GET', '/v1/webhooks', get_defined_vars());
    }

    /**
     * Send one delivery again.
     *
     * @param int $id The id of the webhook that should get the events again.
     * @return Resent
     */
    public function resend(int $id, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/deliveries/{id}/resend', get_defined_vars());
    }

    /**
     * Send everything again that a webhook did not accept yet, or everything that happened since a moment.
     *
     * @param string $id The id of the webhook, from `webhooks.list`.
     * @param list<string>|NotGiven $events Only these events, such as `message`.
     * @param int|null|NotGiven $since Unix seconds. Everything since then goes out once more, also what was accepted. Without it, only what failed.
     * @param int|null|NotGiven $until Unix seconds. Now, when it is left out.
     * @return Resent
     */
    public function resendFailed(string $id, array|NotGiven $events = NotGiven::Value, int|null|NotGiven $since = NotGiven::Value, int|null|NotGiven $until = NotGiven::Value, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/webhooks/{id}/resend', get_defined_vars());
    }

    /**
     * Make the script for a Google Sheet, with a new key in it. The key is the secret of its webhook.
     *
     * @return SheetScript
     */
    public function sheetScript(?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/webhooks/google-sheets-script', get_defined_vars());
    }

    /**
     * Send a sample event now and read what the receiver answered.
     *
     * @param string $id The id of the webhook, from `webhooks.list`.
     * @return Tested
     */
    public function test(string $id, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/webhooks/{id}/test', get_defined_vars());
    }

    /**
     * Change a webhook. Only the fields you send change. A new url clears the secret and headers unless you send them too.
     *
     * @param string $id
     * @param bool|NotGiven $accept_invalid_certificate Accept a certificate that cannot be verified. Only for a receiver on your own network.
     * @param list<string>|NotGiven $chats Only events of these chats. Empty means every chat.
     * @param int|NotGiven $collect_seconds Wait this many seconds after a message for more of the same chat, and give them in one event. Its `payload` is the first message, and `payload.messages` holds all of them. After a minute the event goes out in any case.
     * @param int|NotGiven $embed_files_mb Put the file of a message into its event as base64 when it is at most this many megabytes. Zero puts in none.
     * @param bool|NotGiven $embed_raw Put the message as WhatsApp sent it into its event as `payload.raw`, in the same JSON that `messages.raw` gives, where bytes are base64. Missing when `messages.raw` has nothing for it either.
     * @param bool|NotGiven $event_in_address Put the name of the event behind the address, such as `/messages-upsert`. Only with the form of Evolution API.
     * @param list<string>|NotGiven $events Event names, or `message.*` for a group of them. Empty means every event but `message.sent`, so that a bot that answers everything never answers itself.
     * @param 'wavepost'|'evolution_api'|'waha'|'openwa'|'wuzapi'|'wuzapi_json'|'google_sheets'|NotGiven $form Whose form the events have. With `evolution_api` a receiver that was written for Evolution API goes on without a change, and `events` takes its names, such as `MESSAGES_UPSERT`. With `waha` the same goes for WAHA and names such as `message.any`, with `openwa` for OpenWA and names such as `message.received`, and with `wuzapi` or `wuzapi_json` for WuzAPI and names such as `ReadReceipt`. With `google_sheets` every message that came or went is a row in your Google Sheet: `url` is the address of the script in it and `secret` the key in that script.
     * @param array<string, string>|NotGiven $headers Extra headers for the receiver, such as an authorization.
     * @param list<string>|NotGiven $kinds Only messages of these kinds, such as `text` or `image`. Empty means every kind. Other events are not affected.
     * @param bool|NotGiven $once Take one event and no more, for a program that asks something and waits for the answer. The webhook is gone when that event was delivered or given up.
     * @param int|NotGiven $pause_after_failures Pause this webhook by itself when this many events in a row could not be delivered. Zero never does. What comes meanwhile waits for up to a week, and one event is tried again at least every five minutes. When it is taken, all go on in their order. Saving the webhook, for example with `paused: false`, lets them go on at once.
     * @param bool|NotGiven $paused The webhook stays and gets nothing.
     * @param int|null|NotGiven $retries How many times an event is sent again when the receiver does not take it. Zero means one try and no more. Left out, it is ten times within about a day.
     * @param bool|NotGiven $retry_same_wait Wait equally long before every new try: `retry_wait_seconds`, or five seconds without it.
     * @param int|null|NotGiven $retry_wait_seconds Seconds before the second try. Each later wait is twice as long as the one before, up to eight hours. Left out, the waits go from five seconds to eight hours.
     * @param string|null|NotGiven $secret Signs every request. The server's own secret is used when you leave it out.
     * @param bool|NotGiven $skip_channels Nothing from channels.
     * @param bool|NotGiven $skip_direct Leave out chats with one person.
     * @param bool|NotGiven $skip_groups Nothing from groups.
     * @param bool|NotGiven $skip_own Leave out what this number sent itself.
     * @param bool|NotGiven $skip_statuses No statuses of contacts.
     * @param int|null|NotGiven $until Gone after this moment, in Unix seconds.
     * @param string|NotGiven $url Where to send the events. Several addresses are separated by commas. A queue server can stand here too: `amqp://user:password@host/vhost?queue=name` for RabbitMQ, `nats://host/subject`, `kafka://host/topic`, `sqs://key:secret@sqs.region.amazonaws.com/account/queue` or `pusher://key:secret@host/app`. Its password is shown as `***`, and stays as it is when you save it that way.
     * @return Webhook
     */
    public function update(string $id, bool|NotGiven $accept_invalid_certificate = NotGiven::Value, array|NotGiven $chats = NotGiven::Value, int|NotGiven $collect_seconds = NotGiven::Value, int|NotGiven $embed_files_mb = NotGiven::Value, bool|NotGiven $embed_raw = NotGiven::Value, bool|NotGiven $event_in_address = NotGiven::Value, array|NotGiven $events = NotGiven::Value, string|NotGiven $form = NotGiven::Value, array|NotGiven $headers = NotGiven::Value, array|NotGiven $kinds = NotGiven::Value, bool|NotGiven $once = NotGiven::Value, int|NotGiven $pause_after_failures = NotGiven::Value, bool|NotGiven $paused = NotGiven::Value, int|null|NotGiven $retries = NotGiven::Value, bool|NotGiven $retry_same_wait = NotGiven::Value, int|null|NotGiven $retry_wait_seconds = NotGiven::Value, string|null|NotGiven $secret = NotGiven::Value, bool|NotGiven $skip_channels = NotGiven::Value, bool|NotGiven $skip_direct = NotGiven::Value, bool|NotGiven $skip_groups = NotGiven::Value, bool|NotGiven $skip_own = NotGiven::Value, bool|NotGiven $skip_statuses = NotGiven::Value, int|null|NotGiven $until = NotGiven::Value, string|NotGiven $url = NotGiven::Value, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('PATCH', '/v1/webhooks/{id}', get_defined_vars(), maps: ['headers']);
    }
}
