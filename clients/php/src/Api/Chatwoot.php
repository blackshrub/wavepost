<?php
// Made by clients/make.mjs from /v1/openapi.json. Do not change it by hand.

namespace WavePost\Api;

use WavePost\{File, Gateway, NotGiven, Types};

/**
 * @phpstan-import-type Address from Types
 * @phpstan-import-type Connection from Types
 * @phpstan-import-type Done from Types
 * @phpstan-import-type Language from Types
 * @phpstan-import-type Progress from Types
 */
final class Chatwoot
{
    public function __construct(private readonly Gateway $gateway)
    {
    }

    /**
     * Bring the messages of the last days to Chatwoot. Messages that are there already are left alone. It goes on after the answer.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param int|null|NotGiven $days 1 to 365, 3 when left out.
     * @param bool|NotGiven $skip_files Leave pictures, videos, sounds and documents out. Their names are written instead.
     * @param bool|NotGiven $skip_groups Groups stay out of Chatwoot.
     * @param string|null|NotGiven $timezone Whose clock tells the days apart, such as `Europe/London`. UTC when left out.
     * @return Progress
     */
    public function bringHistory(string $device, int|null|NotGiven $days = NotGiven::Value, bool|NotGiven $skip_files = NotGiven::Value, bool|NotGiven $skip_groups = NotGiven::Value, string|null|NotGiven $timezone = NotGiven::Value, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/chatwoot/history', get_defined_vars());
    }

    /**
     * Connect a device to Chatwoot, or change the connection. Give url, account_id, token and gateway, and an inbox is made. Only the fields you send change. A new url clears the token.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param int|NotGiven $account_id The number in the address of Chatwoot, after `/accounts/`.
     * @param bool|NotGiven $api_messages Also show what your programs send over the API. Each person they write to gets a conversation.
     * @param string|null|NotGiven $gateway Where Chatwoot reaches this gateway, such as `https://whatsapp.example.com`.
     * @param int|null|NotGiven $inbox_id The inbox to use. Left out, one is made.
     * @param string|null|NotGiven $inbox_name The name of an inbox that is made.
     * @param bool|NotGiven $keep_deleted Leave a message on WhatsApp when an agent deletes it in Chatwoot.
     * @param bool|NotGiven $keep_unread Leave a chat unread on WhatsApp when an agent answers it.
     * @param Language|NotGiven $language The language of what the gateway itself writes to the agents: `en`, `id`, `pt` or `es`.
     * @param bool|NotGiven $link_page When the number is no longer linked, tell the agent who answers a link that links it again. Whoever reads that conversation in Chatwoot can use it, once. The browser of an agent has to reach `gateway` for it.
     * @param bool|NotGiven $new_conversation Start a new conversation when the last one is resolved. Otherwise that one opens again.
     * @param bool|NotGiven $no_previews Send links without a preview.
     * @param bool|NotGiven $paused Nothing goes to Chatwoot or comes from it until you turn this off.
     * @param bool|NotGiven $pending New conversations wait as pending, for a bot to look at them first.
     * @param bool|NotGiven $phone_as_note Show what is written on the phone as a private note, and not as an answer.
     * @param string|null|NotGiven $secret Proves that a request comes from Chatwoot. Taken from the inbox when you leave it out. Never shown again.
     * @param bool|NotGiven $sign Write the name of the agent above each answer.
     * @param list<Address>|NotGiven $skip_chats Chats that stay out of Chatwoot.
     * @param bool|NotGiven $skip_groups Groups stay out of Chatwoot.
     * @param bool|NotGiven $take_over Point the inbox here, also when it sends its messages to another address now.
     * @param string|null|NotGiven $token The access token of an administrator, from the profile settings of Chatwoot. Never shown again.
     * @param string|NotGiven $url Where Chatwoot is, such as `https://chat.example.com`.
     * @return Connection
     */
    public function connect(string $device, int|NotGiven $account_id = NotGiven::Value, bool|NotGiven $api_messages = NotGiven::Value, string|null|NotGiven $gateway = NotGiven::Value, int|null|NotGiven $inbox_id = NotGiven::Value, string|null|NotGiven $inbox_name = NotGiven::Value, bool|NotGiven $keep_deleted = NotGiven::Value, bool|NotGiven $keep_unread = NotGiven::Value, string|NotGiven $language = NotGiven::Value, bool|NotGiven $link_page = NotGiven::Value, bool|NotGiven $new_conversation = NotGiven::Value, bool|NotGiven $no_previews = NotGiven::Value, bool|NotGiven $paused = NotGiven::Value, bool|NotGiven $pending = NotGiven::Value, bool|NotGiven $phone_as_note = NotGiven::Value, string|null|NotGiven $secret = NotGiven::Value, bool|NotGiven $sign = NotGiven::Value, array|NotGiven $skip_chats = NotGiven::Value, bool|NotGiven $skip_groups = NotGiven::Value, bool|NotGiven $take_over = NotGiven::Value, string|null|NotGiven $token = NotGiven::Value, string|NotGiven $url = NotGiven::Value, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('PATCH', '/v1/devices/{device}/chatwoot', get_defined_vars());
    }

    /**
     * Disconnect a device from Chatwoot. The inbox and its conversations stay there.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @return Done
     */
    public function disconnect(string $device, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('DELETE', '/v1/devices/{device}/chatwoot', get_defined_vars());
    }

    /**
     * Read how a device is connected to Chatwoot.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @return Connection
     */
    public function get(string $device): array
    {
        return $this->gateway->call('GET', '/v1/devices/{device}/chatwoot', get_defined_vars());
    }

    /**
     * Read how far the messages from before are.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @return Progress
     */
    public function history(string $device): array
    {
        return $this->gateway->call('GET', '/v1/devices/{device}/chatwoot/history', get_defined_vars());
    }

    /**
     * List the devices that are connected to Chatwoot.
     *
     * @return list<Connection>
     */
    public function list(): array
    {
        return $this->gateway->call('GET', '/v1/chatwoot', get_defined_vars());
    }
}
