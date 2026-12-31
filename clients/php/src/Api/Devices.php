<?php
// Made by clients/make.mjs from /v1/openapi.json. Do not change it by hand.

namespace WavePost\Api;

use WavePost\{File, Gateway, NotGiven, Types};

/**
 * @phpstan-import-type Address from Types
 * @phpstan-import-type Carried from Types
 * @phpstan-import-type Checked from Types
 * @phpstan-import-type CodeTemplate from Types
 * @phpstan-import-type Condition from Types
 * @phpstan-import-type Device from Types
 * @phpstan-import-type DeviceSettings from Types
 * @phpstan-import-type Done from Types
 * @phpstan-import-type Form from Types
 * @phpstan-import-type Hours from Types
 * @phpstan-import-type Icon from Types
 * @phpstan-import-type ImportantTemplate from Types
 * @phpstan-import-type Line from Types
 * @phpstan-import-type LinkPage from Types
 * @phpstan-import-type NewChatLimit from Types
 * @phpstan-import-type NewChats from Types
 * @phpstan-import-type OwnBucket from Types
 * @phpstan-import-type PairCode from Types
 * @phpstan-import-type PasskeyProof from Types
 * @phpstan-import-type PasskeyStep from Types
 * @phpstan-import-type ProxyInfo from Types
 * @phpstan-import-type Purged from Types
 * @phpstan-import-type Resynced from Types
 * @phpstan-import-type Scan from Types
 * @phpstan-import-type SelfTest from Types
 * @phpstan-import-type Stats from Types
 * @phpstan-import-type Switched from Types
 * @phpstan-import-type Tag from Types
 * @phpstan-import-type Unlinked from Types
 * @phpstan-import-type Webhook from Types
 * @phpstan-import-type Wish from Types
 */
final class Devices
{
    public function __construct(private readonly Gateway $gateway)
    {
    }

    /**
     * Pass on what the browser answered to the passkey challenge.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $id The id of the message, from the answer to sending it or from an event.
     * @param string $rawId As the browser gives it.
     * @param PasskeyProof $response As the browser gives it.
     * @param string $type As the browser gives it: `public-key`.
     * @return Done
     */
    public function answerPasskey(string $device, string $id, string $rawId, array $response, string $type, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/passkey', get_defined_vars());
    }

    /**
     * Read the bucket that gets a copy of the files of one device.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @return OwnBucket
     */
    public function bucket(string $device): array
    {
        return $this->gateway->call('GET', '/v1/devices/{device}/bucket', get_defined_vars());
    }

    /**
     * Change how a device behaves. Only the fields you send change.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param bool|NotGiven $allow_other_number Let another number take over this device with its chats and history. Without it, WavePost unlinks the other number again, so the chats of two numbers never mix.
     * @param CodeTemplate|null|NotGiven $code_template For a number on the official API: the template at Meta that carries its login codes. Meta takes codes in no other message. It is of the category `AUTHENTICATION`, with a button that copies the code.
     * @param int|NotGiven $fetch_files_mb Fetch each file that arrives at once, when it has at most so many megabytes. 0 leaves it with WhatsApp until somebody opens it, and WhatsApp removes old files.
     * @param array<string, mixed>|NotGiven $fields Your own notes about this device, such as `{"branch": "Lisbon", "customer": 4711}`. WhatsApp never sees them.
     * @param int|null|NotGiven $history_days How many days of earlier messages the phone hands over when the number is linked, up to 1095. 0 takes none, and left out WhatsApp chooses. It counts the next time the number is linked.
     * @param int|null|NotGiven $history_mb How many megabytes of earlier messages the phone may hand over at most when the number is linked, up to 102400. Left out, WhatsApp chooses. It counts the next time the number is linked.
     * @param Icon|NotGiven $icon_on_phone The picture beside that name. It counts the next time the number is linked. With `history_days` above 90 it is always the one of Windows.
     * @param bool|NotGiven $ignore_channels Posts in channels are not stored and not told.
     * @param bool|NotGiven $ignore_groups Do not store messages of groups, and send no webhooks for them.
     * @param bool|NotGiven $ignore_statuses Statuses of contacts are not stored and not told.
     * @param ImportantTemplate|null|NotGiven $important_template For `important_via` on the official API: a template at Meta with one blank, which takes the whole text. Meta wants one for people who did not write to that number in the last 24 hours.
     * @param string|null|NotGiven $important_via The device that carries the messages marked `important` while WhatsApp restricts this number or its phone is logged out: one on the official API, or one that hands its messages to your program, for SMS for example.
     * @param bool|NotGiven $keep_deleted Keep the words and the file of a message that its writer deletes for everyone. `deleted_at` says that it was deleted.
     * @param int|null|NotGiven $keep_per_chat Keep only so many of the newest messages in each chat. Older ones are removed once an hour. Without a number the settings of the server decide.
     * @param bool|NotGiven $link_previews Show a preview of the first link in every text this number sends, also when the request does not ask for one.
     * @param bool|NotGiven $mark_read Send read receipts for every message that arrives.
     * @param string|null|NotGiven $name_on_phone The name your phone shows for WavePost under Linked devices. It counts the next time the number is linked.
     * @param int|null|NotGiven $new_chats_per_day New chats this device may start per day. When left out it grows with the age of the link: 20 on the first day, no limit after a month. 0 means no limit.
     * @param int|null|NotGiven $new_chats_per_minute New chats this device may start per minute. The server's setting counts when left out. 0 means no limit.
     * @param bool|NotGiven $only_send This number only sends. What people write to it stays on the phone: it is not stored here, not told to your programs and sets off no rule. Receipts still come, and the words that end the blasts still work.
     * @param list<string>|NotGiven $opt_in_words Whoever sends exactly one of these words gets blasts again.
     * @param string|null|NotGiven $opt_out_reply Sent once to a person who opts out.
     * @param list<string>|NotGiven $opt_out_words Whoever sends exactly one of these words gets no more blasts.
     * @param bool|NotGiven $read_on_answer Mark a chat as read when this number writes in it, the way a phone does. People see then that you read them.
     * @param int|null|NotGiven $reconnect_tries How many times in a row WavePost opens a lost connection anew before it leaves the device stopped. 0 stops it at the first cut. Without a number it never gives up.
     * @param list<string>|NotGiven $refused_files Files that are never fetched from WhatsApp, by ending or by type, such as `exe`, `apk` or `application/zip`.
     * @param string|null|NotGiven $reject_call_reply Sent to the caller after a declined call.
     * @param bool|NotGiven $reject_calls Decline every incoming call.
     * @param int|NotGiven $self_test_hours Every so many hours the number sends a message to itself, which deletes itself again. When WhatsApp does not answer it, the connection is opened anew. 0 means never.
     * @param Hours|null|NotGiven $send_hours The hours in which this number writes to people who did not write in the last 24 hours. Outside of them such a message waits for the next opening. Answers go out at any time, and so does a message with `any_hour`.
     * @param bool|NotGiven $show_online Show this number as online all the time. Its phone stays silent for new messages then.
     * @param list<string>|NotGiven $tags Your own tags, to find and group your devices by, such as `north` or `test`.
     * @param int|NotGiven $tell_offline_after Seconds a number may be away before `device.disconnected` tells your programs. A cut that ends sooner stays quiet. 0 tells every cut at once.
     * @return DeviceSettings
     */
    public function changeSettings(string $device, bool|NotGiven $allow_other_number = NotGiven::Value, array|null|NotGiven $code_template = NotGiven::Value, int|NotGiven $fetch_files_mb = NotGiven::Value, array|NotGiven $fields = NotGiven::Value, int|null|NotGiven $history_days = NotGiven::Value, int|null|NotGiven $history_mb = NotGiven::Value, string|NotGiven $icon_on_phone = NotGiven::Value, bool|NotGiven $ignore_channels = NotGiven::Value, bool|NotGiven $ignore_groups = NotGiven::Value, bool|NotGiven $ignore_statuses = NotGiven::Value, array|null|NotGiven $important_template = NotGiven::Value, string|null|NotGiven $important_via = NotGiven::Value, bool|NotGiven $keep_deleted = NotGiven::Value, int|null|NotGiven $keep_per_chat = NotGiven::Value, bool|NotGiven $link_previews = NotGiven::Value, bool|NotGiven $mark_read = NotGiven::Value, string|null|NotGiven $name_on_phone = NotGiven::Value, int|null|NotGiven $new_chats_per_day = NotGiven::Value, int|null|NotGiven $new_chats_per_minute = NotGiven::Value, bool|NotGiven $only_send = NotGiven::Value, array|NotGiven $opt_in_words = NotGiven::Value, string|null|NotGiven $opt_out_reply = NotGiven::Value, array|NotGiven $opt_out_words = NotGiven::Value, bool|NotGiven $read_on_answer = NotGiven::Value, int|null|NotGiven $reconnect_tries = NotGiven::Value, array|NotGiven $refused_files = NotGiven::Value, string|null|NotGiven $reject_call_reply = NotGiven::Value, bool|NotGiven $reject_calls = NotGiven::Value, int|NotGiven $self_test_hours = NotGiven::Value, array|null|NotGiven $send_hours = NotGiven::Value, bool|NotGiven $show_online = NotGiven::Value, array|NotGiven $tags = NotGiven::Value, int|NotGiven $tell_offline_after = NotGiven::Value, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('PATCH', '/v1/devices/{device}/settings', get_defined_vars(), maps: ['fields']);
    }

    /**
     * Check whether WhatsApp can be reached through a proxy, and from which address and country it leaves.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string|null|NotGiven $proxy Try this address instead of the one in use.
     * @return Checked
     */
    public function checkProxy(string $device, string|null|NotGiven $proxy = NotGiven::Value, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/proxy/check', get_defined_vars());
    }

    /**
     * Confirm that the phone shows the same code.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @return Done
     */
    public function confirmPasskey(string $device, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/passkey/confirm', get_defined_vars());
    }

    /**
     * Add a device. Link a number to it with the QR code or a pairing code.
     *
     * @param string|null|NotGiven $id Your own name for it, such as `shop`. One is made up when you leave it out.
     * @param string|null|NotGiven $proxy Go to WhatsApp through this proxy, such as `socks5://user:password@host:1080`.
     * @param Wish|null|NotGiven $webhook Where to send the events of this device. More webhooks can be added later.
     * @return Device
     */
    public function create(string|null|NotGiven $id = NotGiven::Value, string|null|NotGiven $proxy = NotGiven::Value, array|null|NotGiven $webhook = NotGiven::Value, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices', get_defined_vars());
    }

    /**
     * Log a device out and delete it with its messages.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param bool|NotGiven $keep_link Delete it here and say nothing to WhatsApp, so that the phone goes on listing it. For a number whose session runs somewhere else now.
     * @return Unlinked
     */
    public function delete(string $device, bool|NotGiven $keep_link = NotGiven::Value, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('DELETE', '/v1/devices/{device}', get_defined_vars());
    }

    /**
     * End the link for linking before its time.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @return Done
     */
    public function endLinkPage(string $device, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('DELETE', '/v1/devices/{device}/link-page', get_defined_vars());
    }

    /**
     * Put one number into one sealed file, with its keys, messages and settings, to go on with it on another server.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $password Seals the file, with 12 characters or more. The file holds the keys of the number, so nobody may open it without this.
     * @param bool|NotGiven $with_files Take the files of its messages along.
     * @return resource An open stream with the file
     */
    public function export(string $device, string $password, bool|NotGiven $with_files = NotGiven::Value, ?string $idempotencyKey = null)
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/export', get_defined_vars(), file: true);
    }

    /**
     * Read one device, or wait until it is connected.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param int|NotGiven $wait_seconds Answer once the number is connected, and after so many seconds at the latest, up to 50. `state` says which it was.
     * @return Device
     */
    public function get(string $device, int|NotGiven $wait_seconds = NotGiven::Value): array
    {
        return $this->gateway->call('GET', '/v1/devices/{device}', get_defined_vars());
    }

    /**
     * Read how a number is doing, in words: the connection, a restriction, what failed, how many people answer, and what to do about it.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @return Condition
     */
    public function health(string $device): array
    {
        return $this->gateway->call('GET', '/v1/devices/{device}/health', get_defined_vars());
    }

    /**
     * Bring in one number from a file of `devices.export`. It goes on without a new QR code.
     *
     * @param string $file The id of the file, from `media.upload`.
     * @param string $password The password it was sealed with.
     * @param string|null|NotGiven $id Another id for the device. It keeps its own when left out.
     * @param bool|NotGiven $start Connect at once. Send `false` while the number still runs in its old place: WhatsApp allows it in one at a time.
     * @return Carried
     */
    public function import(string $file, string $password, string|null|NotGiven $id = NotGiven::Value, bool|NotGiven $start = NotGiven::Value, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/import', get_defined_vars());
    }

    /**
     * Read until when the link for linking works, how many tries are left and whether a number was linked with it.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @return LinkPage
     */
    public function linkPage(string $device): array
    {
        return $this->gateway->call('GET', '/v1/devices/{device}/link-page', get_defined_vars());
    }

    /**
     * List the devices and how each one is doing.
     *
     * @param string|null|NotGiven $search A part of the id, the name or the number.
     * @param string|null|NotGiven $state Such as `logged_in` or `disconnected`.
     * @param string|null|NotGiven $tag Only devices with this tag.
     * @return list<Device>
     */
    public function list(string|null|NotGiven $search = NotGiven::Value, string|null|NotGiven $state = NotGiven::Value, string|null|NotGiven $tag = NotGiven::Value): array
    {
        return $this->gateway->call('GET', '/v1/devices', get_defined_vars());
    }

    /**
     * Read the last warnings and errors about one device, newest first. `server.log` has those of the whole server.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @return list<Line>
     */
    public function log(string $device): array
    {
        return $this->gateway->call('GET', '/v1/devices/{device}/log', get_defined_vars());
    }

    /**
     * Unlink the number and keep the device.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @return Unlinked
     */
    public function logout(string $device, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/logout', get_defined_vars());
    }

    /**
     * Make a link that somebody opens to link their own number here, without a key. It works once, and a new one ends the one before it.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param int|null|NotGiven $hours How long the link works, from 1 to 168 hours. 24 when you leave it out.
     * @param string|null|NotGiven $name Who asks for the number, such as the name of your company. The page shows it.
     * @param int|null|NotGiven $tries How many times somebody may ask for codes, from 1 to 20. 5 when you leave it out.
     * @return LinkPage
     */
    public function makeLinkPage(string $device, int|null|NotGiven $hours = NotGiven::Value, string|null|NotGiven $name = NotGiven::Value, int|null|NotGiven $tries = NotGiven::Value, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/link-page', get_defined_vars());
    }

    /**
     * Ask WhatsApp how many new chats this number may still start, and whether and until when it refuses them.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @return NewChatLimit
     */
    public function newChatLimit(string $device): array
    {
        return $this->gateway->call('GET', '/v1/devices/{device}/new-chat-limit', get_defined_vars());
    }

    /**
     * See how many new people a number wrote to each day, how many answered, and when WhatsApp held it back.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param int|null|NotGiven $days How many days to look back, up to 90.
     * @return NewChats
     */
    public function newChats(string $device, int|null|NotGiven $days = NotGiven::Value): array
    {
        return $this->gateway->call('GET', '/v1/devices/{device}/new-chats', get_defined_vars());
    }

    /**
     * Get a code to type on the phone instead of scanning.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $phone The number to link, with country code.
     * @return PairCode
     */
    public function pairCode(string $device, string $phone, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/pair-code', get_defined_vars());
    }

    /**
     * Read whether linking waits for a passkey, with the challenge for the browser.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @return PasskeyStep
     */
    public function passkey(string $device): array
    {
        return $this->gateway->call('GET', '/v1/devices/{device}/passkey', get_defined_vars());
    }

    /**
     * Read which proxy a device goes through.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @return ProxyInfo
     */
    public function proxy(string $device): array
    {
        return $this->gateway->call('GET', '/v1/devices/{device}/proxy', get_defined_vars());
    }

    /**
     * Find the numbers nobody used for some days, and delete them with their messages when you say so.
     *
     * @param int $unused_days Numbers that sent and got nothing for so many days, and that are not connected now.
     * @param bool|NotGiven $dry_run Only tell which ones it would delete. Send `false` to delete them.
     * @return Purged
     */
    public function purge(int $unused_days, bool|NotGiven $dry_run = NotGiven::Value, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/purge', get_defined_vars());
    }

    /**
     * Get the QR code that links a number to this device.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @return Scan
     */
    public function qr(string $device): array
    {
        return $this->gateway->call('GET', '/v1/devices/{device}/qr', get_defined_vars());
    }

    /**
     * Close the connection to WhatsApp and open a new one.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @return Done
     */
    public function reconnect(string $device, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/reconnect', get_defined_vars());
    }

    /**
     * Stop copying files into the bucket of one device. What is there stays there.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @return Done
     */
    public function removeBucket(string $device, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('DELETE', '/v1/devices/{device}/bucket', get_defined_vars());
    }

    /**
     * Fetch the chats, contacts, labels and settings of the phone again, when they went out of step.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param bool|NotGiven $only_new Only the changes since the last time, instead of everything.
     * @return Resynced
     */
    public function resync(string $device, bool|NotGiven $only_new = NotGiven::Value, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/resync', get_defined_vars());
    }

    /**
     * Copy every file of one device into a bucket of its own (Amazon S3, MinIO, R2). It is tried before it is kept.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $bucket The name of the bucket.
     * @param string $key_id The id of the access key.
     * @param string $secret The secret of the access key. Nothing shows it again.
     * @param string|null|NotGiven $endpoint The address of the server, such as `https://minio.example.com`. Amazon S3 when left out.
     * @param bool|NotGiven $in_path The name of the bucket always stands in the path of the address.
     * @param string|NotGiven $prefix In front of the name of every file, such as `whatsapp/shop`.
     * @param string|null|NotGiven $region Such as `ap-southeast-3`. Your own server rarely needs one.
     * @return OwnBucket
     */
    public function setBucket(string $device, string $bucket, string $key_id, string $secret, string|null|NotGiven $endpoint = NotGiven::Value, bool|NotGiven $in_path = NotGiven::Value, string|NotGiven $prefix = NotGiven::Value, string|null|NotGiven $region = NotGiven::Value, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('PUT', '/v1/devices/{device}/bucket', get_defined_vars());
    }

    /**
     * Give a device its own proxy, or take it away. A connected device connects again.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string|null|NotGiven $proxy Such as `socks5://user:password@host:1080`. Also http and https. Nothing removes it, and the number goes through one of the shared list again. `direct` goes without any proxy, whatever the list holds.
     * @return ProxyInfo
     */
    public function setProxy(string $device, string|null|NotGiven $proxy = NotGiven::Value, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('PUT', '/v1/devices/{device}/proxy', get_defined_vars());
    }

    /**
     * Change the device's own webhook. An empty url turns it off. A new url clears the secret and headers unless you send them too.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param bool|NotGiven $accept_invalid_certificate Accept a certificate that cannot be verified. Only for a receiver on your own network.
     * @param list<Address>|NotGiven $chats Only events of these chats. Empty means every chat.
     * @param int|NotGiven $collect_seconds Wait this many seconds after a message for more of the same chat, and give them in one event. Its `payload` is the first message, and `payload.messages` holds all of them. After a minute the event goes out in any case.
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
    public function setWebhook(string $device, bool|NotGiven $accept_invalid_certificate = NotGiven::Value, array|NotGiven $chats = NotGiven::Value, int|NotGiven $collect_seconds = NotGiven::Value, int|NotGiven $embed_files_mb = NotGiven::Value, bool|NotGiven $embed_raw = NotGiven::Value, bool|NotGiven $event_in_address = NotGiven::Value, array|NotGiven $events = NotGiven::Value, string|NotGiven $form = NotGiven::Value, array|NotGiven $headers = NotGiven::Value, array|NotGiven $kinds = NotGiven::Value, bool|NotGiven $once = NotGiven::Value, int|NotGiven $pause_after_failures = NotGiven::Value, bool|NotGiven $paused = NotGiven::Value, int|null|NotGiven $retries = NotGiven::Value, bool|NotGiven $retry_same_wait = NotGiven::Value, int|null|NotGiven $retry_wait_seconds = NotGiven::Value, string|null|NotGiven $secret = NotGiven::Value, bool|NotGiven $skip_channels = NotGiven::Value, bool|NotGiven $skip_direct = NotGiven::Value, bool|NotGiven $skip_groups = NotGiven::Value, bool|NotGiven $skip_own = NotGiven::Value, bool|NotGiven $skip_statuses = NotGiven::Value, int|null|NotGiven $until = NotGiven::Value, string|NotGiven $url = NotGiven::Value, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('PATCH', '/v1/devices/{device}/webhook', get_defined_vars(), maps: ['headers']);
    }

    /**
     * Read how a device behaves: pace, opt-out words, calls and what it ignores.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @return DeviceSettings
     */
    public function settings(string $device): array
    {
        return $this->gateway->call('GET', '/v1/devices/{device}/settings', get_defined_vars());
    }

    /**
     * Connect a stopped device again.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @return Done
     */
    public function start(string $device, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/start', get_defined_vars());
    }

    /**
     * Start several devices in one step, one after another.
     *
     * @param list<string>|null|NotGiven $devices The ids. Leave it out for every device that this key may use.
     * @return list<Switched>
     */
    public function startMany(array|null|NotGiven $devices = NotGiven::Value, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/start', get_defined_vars());
    }

    /**
     * Count the messages of one number, or of one chat: by day or hour, by kind, and who writes most.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string|null|NotGiven $chat Only this chat. For a group the answer also says who wrote most.
     * @param int|null|NotGiven $days This many days, today included: 1 to 366, 30 when left out.
     * @param 'day'|'hour'|NotGiven $each One number per day, or per hour for at most 31 days.
     * @param string|null|NotGiven $time_zone Such as `Europe/London`. Where a day begins depends on it. UTC when left out.
     * @return Stats
     */
    public function stats(string $device, string|null|NotGiven $chat = NotGiven::Value, int|null|NotGiven $days = NotGiven::Value, string|NotGiven $each = NotGiven::Value, string|null|NotGiven $time_zone = NotGiven::Value): array
    {
        return $this->gateway->call('GET', '/v1/devices/{device}/stats', get_defined_vars());
    }

    /**
     * Close the connection and leave the device stopped, also after a restart. The number stays linked, and messages wait until it is started.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @return Done
     */
    public function stop(string $device, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/stop', get_defined_vars());
    }

    /**
     * Stop several devices in one step. They stay linked, and messages wait until they are started.
     *
     * @param list<string>|null|NotGiven $devices The ids. Leave it out for every device that this key may use.
     * @return list<Switched>
     */
    public function stopMany(array|null|NotGiven $devices = NotGiven::Value, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/stop', get_defined_vars());
    }

    /**
     * List the tags of your devices, and which device has which. `devices.change_settings` sets them.
     *
     * @return list<Tag>
     */
    public function tags(): array
    {
        return $this->gateway->call('GET', '/v1/tags', get_defined_vars());
    }

    /**
     * Test a number: it sends a message to itself, which deletes itself again. When WhatsApp does not answer, the connection is opened anew.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @return SelfTest
     */
    public function test(string $device, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/test', get_defined_vars());
    }

    /**
     * Write, read and remove a small file in the bucket of one device.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @return Done
     */
    public function testBucket(string $device, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/bucket/test', get_defined_vars());
    }

    /**
     * Read the device's own webhook.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @return Webhook
     */
    public function webhook(string $device): array
    {
        return $this->gateway->call('GET', '/v1/devices/{device}/webhook', get_defined_vars());
    }
}
