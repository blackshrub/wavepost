<?php
// Made by clients/make.mjs from /v1/openapi.json. Do not change it by hand.

namespace WavePost\Api;

use WavePost\{File, Gateway, NotGiven, Types};

/**
 * @phpstan-import-type AllChanged from Types
 * @phpstan-import-type Chat from Types
 * @phpstan-import-type Chats from Types
 * @phpstan-import-type Done from Types
 * @phpstan-import-type ToAll from Types
 */
final class Chats
{
    public function __construct(private readonly Gateway $gateway)
    {
    }

    /**
     * Archive a chat.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $chat A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
     * @return Done
     */
    public function archive(string $device, string $chat, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/chats/{chat}/archive', get_defined_vars());
    }

    /**
     * Archive, clear, delete or mark as read all chats, or those that fit. One call works for at most 20 seconds, and `next` says where the next one goes on.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param ToAll $change What happens to each chat. `clear` and `delete` count on all devices of this number and cannot be undone.
     * @param string|null|NotGiven $after The `next` of the answer before.
     * @param int|null|NotGiven $before Only chats whose newest message is older than this, in unix seconds.
     * @param bool|NotGiven $keep_starred Keep the messages with a star. Only for `clear`.
     * @param string|null|NotGiven $kind Only `person` or `group` chats. All when left out.
     * @return AllChanged
     */
    public function changeAll(string $device, string $change, string|null|NotGiven $after = NotGiven::Value, int|null|NotGiven $before = NotGiven::Value, bool|NotGiven $keep_starred = NotGiven::Value, string|null|NotGiven $kind = NotGiven::Value, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/chats/all', get_defined_vars());
    }

    /**
     * Remove the messages of a chat on all devices of this number.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $chat A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
     * @param bool|NotGiven $keep_media The files stay on the phone. Only the messages go.
     * @param bool|NotGiven $keep_starred Starred messages stay.
     * @return Done
     */
    public function clear(string $device, string $chat, bool|NotGiven $keep_media = NotGiven::Value, bool|NotGiven $keep_starred = NotGiven::Value, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/chats/{chat}/clear', get_defined_vars());
    }

    /**
     * Delete a chat on all devices of this number.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $chat A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
     * @param bool|NotGiven $keep_media The files stay on the phone. Only the messages go.
     * @return Done
     */
    public function delete(string $device, string $chat, bool|NotGiven $keep_media = NotGiven::Value, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('DELETE', '/v1/devices/{device}/chats/{chat}', get_defined_vars());
    }

    /**
     * Set how long messages in a chat stay. 0 keeps them.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $chat A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
     * @param int $seconds How long new messages stay, such as 86400 for a day. 0 turns it off.
     * @return Done
     */
    public function disappearing(string $device, string $chat, int $seconds, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('PUT', '/v1/devices/{device}/chats/{chat}/disappearing', get_defined_vars());
    }

    /**
     * Read one chat.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $chat A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
     * @return Chat
     */
    public function get(string $device, string $chat): array
    {
        return $this->gateway->call('GET', '/v1/devices/{device}/chats/{chat}', get_defined_vars());
    }

    /**
     * List the chats with their newest message and the number of unread ones.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param bool|null|NotGiven $archived Only archived chats, or only chats that are not archived. All chats when left out.
     * @param 'person'|'group'|'channel'|'list'|null|NotGiven $kind Only chats with a person, only groups or only channels.
     * @param string|null|NotGiven $label Only chats with this label, by its id or its name.
     * @param int|null|NotGiven $limit 1 to 500, 50 when left out.
     * @param bool|null|NotGiven $muted Only muted chats, or only chats that make a sound.
     * @param int|NotGiven $offset How many to leave out from the beginning, for the next page.
     * @param bool|NotGiven $pictures Also give the address of the picture of each chat. One that is not known yet is there the next time.
     * @param bool|null|NotGiven $pinned Only pinned chats, or only chats that are not pinned.
     * @param string|null|NotGiven $query Part of the name or the number.
     * @param bool|NotGiven $unanswered Only chats with a person who wrote last. An answer from the phone, a bot or your program counts, a blast does not.
     * @param bool|NotGiven $unread Only chats with unread messages.
     * @param bool|NotGiven $with_files Only chats with pictures, videos, sounds, documents or stickers.
     * @return Chats
     */
    public function list(string $device, bool|null|NotGiven $archived = NotGiven::Value, string|null|NotGiven $kind = NotGiven::Value, string|null|NotGiven $label = NotGiven::Value, int|null|NotGiven $limit = NotGiven::Value, bool|null|NotGiven $muted = NotGiven::Value, int|NotGiven $offset = NotGiven::Value, bool|NotGiven $pictures = NotGiven::Value, bool|null|NotGiven $pinned = NotGiven::Value, string|null|NotGiven $query = NotGiven::Value, bool|NotGiven $unanswered = NotGiven::Value, bool|NotGiven $unread = NotGiven::Value, bool|NotGiven $with_files = NotGiven::Value): array
    {
        return $this->gateway->call('GET', '/v1/devices/{device}/chats', get_defined_vars());
    }

    /**
     * Ask the phone for older messages of a chat. They arrive within seconds, with a `history.received` event.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $chat A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
     * @param int|null|NotGiven $count How many older messages to ask for, 1 to 500. 50 when left out.
     * @return Done
     */
    public function loadHistory(string $device, string $chat, int|null|NotGiven $count = NotGiven::Value, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/chats/{chat}/history', get_defined_vars());
    }

    /**
     * Move a chat to the locked chats.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $chat A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
     * @return Done
     */
    public function lock(string $device, string $chat, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/chats/{chat}/lock', get_defined_vars());
    }

    /**
     * Mute a chat, for ever or for a number of seconds.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $chat A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
     * @param int|null|NotGiven $seconds How long. Without it the chat stays muted until you change it.
     * @return Done
     */
    public function mute(string $device, string $chat, int|null|NotGiven $seconds = NotGiven::Value, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/chats/{chat}/mute', get_defined_vars());
    }

    /**
     * Pin a chat to the top.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $chat A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
     * @return Done
     */
    public function pin(string $device, string $chat, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/chats/{chat}/pin', get_defined_vars());
    }

    /**
     * Mark a chat as read. Read receipts are a separate operation, `messages.read`.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $chat A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
     * @return Done
     */
    public function read(string $device, string $chat, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('DELETE', '/v1/devices/{device}/chats/{chat}/unread', get_defined_vars());
    }

    /**
     * Show that this number is typing or recording in a chat.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $chat A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
     * @param 'typing'|'recording'|'stopped' $state What the other side sees: `typing`, `recording` or `stopped`.
     * @param int|null|NotGiven $seconds Keep showing it this long, at most 600. The next message to this chat, or `stopped`, ends it. Without this WhatsApp takes it away after some twenty seconds.
     * @return Done
     */
    public function typing(string $device, string $chat, string $state, int|null|NotGiven $seconds = NotGiven::Value, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/chats/{chat}/typing', get_defined_vars());
    }

    /**
     * Take a chat out of the archive.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $chat A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
     * @return Done
     */
    public function unarchive(string $device, string $chat, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('DELETE', '/v1/devices/{device}/chats/{chat}/archive', get_defined_vars());
    }

    /**
     * Take a chat out of the locked chats.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $chat A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
     * @return Done
     */
    public function unlock(string $device, string $chat, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('DELETE', '/v1/devices/{device}/chats/{chat}/lock', get_defined_vars());
    }

    /**
     * Unmute a chat.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $chat A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
     * @return Done
     */
    public function unmute(string $device, string $chat, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('DELETE', '/v1/devices/{device}/chats/{chat}/mute', get_defined_vars());
    }

    /**
     * Unpin a chat.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $chat A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
     * @return Done
     */
    public function unpin(string $device, string $chat, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('DELETE', '/v1/devices/{device}/chats/{chat}/pin', get_defined_vars());
    }

    /**
     * Mark a chat as unread.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $chat A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
     * @return Done
     */
    public function unread(string $device, string $chat, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/chats/{chat}/unread', get_defined_vars());
    }
}
