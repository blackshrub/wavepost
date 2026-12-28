<?php
// Made by clients/make.mjs from /v1/openapi.json. Do not change it by hand.

namespace WavePost\Api;

use WavePost\{File, Gateway, NotGiven, Types};

/**
 * @phpstan-import-type Address from Types
 * @phpstan-import-type AlbumItem from Types
 * @phpstan-import-type Bill from Types
 * @phpstan-import-type Button from Types
 * @phpstan-import-type Card from Types
 * @phpstan-import-type ContactCard from Types
 * @phpstan-import-type Content from Types
 * @phpstan-import-type Destination from Types
 * @phpstan-import-type Done from Types
 * @phpstan-import-type FileLink from Types
 * @phpstan-import-type Found from Types
 * @phpstan-import-type Hits from Types
 * @phpstan-import-type ListSection from Types
 * @phpstan-import-type Media from Types
 * @phpstan-import-type Message from Types
 * @phpstan-import-type NewId from Types
 * @phpstan-import-type Order from Types
 * @phpstan-import-type OrderStep from Types
 * @phpstan-import-type Place from Types
 * @phpstan-import-type ProductGroup from Types
 * @phpstan-import-type Reaction from Types
 * @phpstan-import-type Readers from Types
 * @phpstan-import-type RelayTaken from Types
 * @phpstan-import-type SendAny from Types
 * @phpstan-import-type Sent from Types
 * @phpstan-import-type Story from Types
 * @phpstan-import-type Tally from Types
 * @phpstan-import-type Waiting from Types
 * @phpstan-import-type Whole from Types
 * @phpstan-import-type Words from Types
 */
final class Messages
{
    public function __construct(private readonly Gateway $gateway)
    {
    }

    /**
     * Answer an invitation to an event.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $id The id of the message, from the answer to sending it or from an event.
     * @param 'going'|'not_going'|'maybe' $answer Whether this number comes, does not, or may.
     * @param int|null|NotGiven $guests How many people come along, when the event allows that.
     * @return Sent
     */
    public function answerEvent(string $device, string $id, string $answer, int|null|NotGiven $guests = NotGiven::Value, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('PUT', '/v1/devices/{device}/messages/{id}/answer', get_defined_vars());
    }

    /**
     * Say no to a request for money, or take back your own.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $id The id of the message, from the answer to sending it or from an event.
     * @param 'decline'|'cancel' $answer `decline` says no to somebody's request, `cancel` takes back your own.
     * @return Sent
     */
    public function answerPayment(string $device, string $id, string $answer, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/messages/{id}/payment-answer', get_defined_vars());
    }

    /**
     * Send a message that waits for a person.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $id The id of the message, from the answer to sending it or from an event.
     * @return Message
     */
    public function approve(string $device, string $id, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/messages/{id}/approve', get_defined_vars());
    }

    /**
     * Ask your phone for a message that could not be read here. Its words take the place of the empty one when they come.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $id The id of the message, from the answer to sending it or from an event.
     * @return Done
     */
    public function askAgain(string $device, string $id, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/messages/{id}/ask-again', get_defined_vars());
    }

    /**
     * Call off an event or a planned call that this number sent. Everybody in the chat sees it.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $id The id of the message, from the answer to sending it or from an event.
     * @return Sent
     */
    public function callOff(string $device, string $id, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/messages/{id}/call-off', get_defined_vars());
    }

    /**
     * Take back a message that is still waiting to be sent.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $id The id of the message, from the answer to sending it or from an event.
     * @return Message
     */
    public function cancel(string $device, string $id, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/messages/{id}/cancel', get_defined_vars());
    }

    /**
     * Comment on a post in the announcement group of a community.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $id The id of the message, from the answer to sending it or from an event.
     * @param string $text The words above the buttons, the cards or the list.
     * @return Sent
     */
    public function comment(string $device, string $id, string $text, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/messages/{id}/comments', get_defined_vars());
    }

    /**
     * Delete a message on the devices of this number only.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $id The id of the message, from the answer to sending it or from an event.
     * @param bool|NotGiven $keep_media The files stay on the phone. Only the messages go.
     * @return Done
     */
    public function deleteForMe(string $device, string $id, bool|NotGiven $keep_media = NotGiven::Value, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/messages/{id}/delete-for-me', get_defined_vars());
    }

    /**
     * Change the text of a sent message. WhatsApp allows this for 15 minutes, and for 30 days in a channel.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $id The id of the message, from the answer to sending it or from an event.
     * @param string $text The new words. They replace the old ones.
     * @param bool|NotGiven $mention_all Mention everyone in the group.
     * @param list<string>|null|NotGiven $mentions People to mention, as in a new message. Left out, those of the message stay whose number is still in the text.
     * @return Sent
     */
    public function edit(string $device, string $id, string $text, bool|NotGiven $mention_all = NotGiven::Value, array|null|NotGiven $mentions = NotGiven::Value, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('PUT', '/v1/devices/{device}/messages/{id}', get_defined_vars());
    }

    /**
     * List or search the messages of all your devices at once, newest first.
     *
     * @param int|null|NotGiven $before Continue from `next_before` of the page you have.
     * @param string|null|NotGiven $chat A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
     * @param bool|NotGiven $count Also count all messages that fit.
     * @param bool|null|NotGiven $from_me Only messages this number sent, or only messages it received.
     * @param list<string>|NotGiven $kinds Only these kinds, such as `text`, `image`, `video`, `voice`, `document`, `location`, `contact` or `poll`.
     * @param int|null|NotGiven $limit 1 to 200, 50 when left out.
     * @param int|NotGiven $offset Skip this many. `before` is faster on long lists.
     * @param string|null|NotGiven $query Words in the text.
     * @param string|null|NotGiven $sender Only what this person wrote, in a group for example.
     * @param int|null|NotGiven $since Unix seconds.
     * @param bool|NotGiven $starred Only starred messages.
     * @param 'failed'|'queued'|'sending'|'accepted'|'delivered'|'read'|null|NotGiven $state Only messages this number sent that got exactly this far.
     * @param int|null|NotGiven $until Unix seconds.
     * @param bool|NotGiven $with_files Only pictures, videos, sounds, documents and stickers.
     * @param bool|NotGiven $with_links Only messages with a link in them.
     * @return Found
     */
    public function everywhere(int|null|NotGiven $before = NotGiven::Value, string|null|NotGiven $chat = NotGiven::Value, bool|NotGiven $count = NotGiven::Value, bool|null|NotGiven $from_me = NotGiven::Value, array|NotGiven $kinds = NotGiven::Value, int|null|NotGiven $limit = NotGiven::Value, int|NotGiven $offset = NotGiven::Value, string|null|NotGiven $query = NotGiven::Value, string|null|NotGiven $sender = NotGiven::Value, int|null|NotGiven $since = NotGiven::Value, bool|NotGiven $starred = NotGiven::Value, string|null|NotGiven $state = NotGiven::Value, int|null|NotGiven $until = NotGiven::Value, bool|NotGiven $with_files = NotGiven::Value, bool|NotGiven $with_links = NotGiven::Value): array
    {
        return $this->gateway->call('GET', '/v1/messages', get_defined_vars());
    }

    /**
     * Download the file of a message.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $id The id of the message, from the answer to sending it or from an event.
     * @return resource An open stream with the file
     */
    public function file(string $device, string $id)
    {
        return $this->gateway->call('GET', '/v1/devices/{device}/messages/{id}/file', get_defined_vars(), file: true);
    }

    /**
     * Make a link to the file of a message that works for a while without a key.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $id The id of the message, from the answer to sending it or from an event.
     * @param int|null|NotGiven $minutes How long the link works: 1 to 10080, a day when left out.
     * @return FileLink
     */
    public function fileLink(string $device, string $id, int|null|NotGiven $minutes = NotGiven::Value, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/messages/{id}/file-link', get_defined_vars());
    }

    /**
     * Forward a message with its files to another chat.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $id The id of the message, from the answer to sending it or from an event.
     * @param string $to Phone number with country code, a username such as `@demo`, or the address of a group or channel.
     * @param bool|NotGiven $any_hour Do not wait for the sending hours of the device.
     * @param mixed|NotGiven $metadata Your own data about the new message.
     * @param int|NotGiven $wait_seconds Wait up to this many seconds for WhatsApp's answer.
     * @return Message
     */
    public function forward(string $device, string $id, string $to, bool|NotGiven $any_hour = NotGiven::Value, mixed $metadata = NotGiven::Value, int|NotGiven $wait_seconds = NotGiven::Value, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/messages/{id}/forward', get_defined_vars());
    }

    /**
     * Read one message and how far it got.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $id The id of the message, from the answer to sending it or from an event.
     * @return Message
     */
    public function get(string $device, string $id): array
    {
        return $this->gateway->call('GET', '/v1/devices/{device}/messages/{id}', get_defined_vars());
    }

    /**
     * List messages, newest first, of one chat or of all, with filters and search.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param int|null|NotGiven $before Continue from `next_before` of the page you have.
     * @param string|null|NotGiven $chat A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
     * @param bool|NotGiven $count Also count all messages that fit.
     * @param bool|null|NotGiven $from_me Only messages this number sent, or only messages it received.
     * @param list<string>|NotGiven $kinds Only these kinds, such as `text`, `image`, `video`, `voice`, `document`, `location`, `contact` or `poll`.
     * @param int|null|NotGiven $limit 1 to 200, 50 when left out.
     * @param int|NotGiven $offset Skip this many. `before` is faster on long lists.
     * @param string|null|NotGiven $query Words in the text.
     * @param string|null|NotGiven $sender Only what this person wrote, in a group for example.
     * @param int|null|NotGiven $since Unix seconds.
     * @param bool|NotGiven $starred Only starred messages.
     * @param 'failed'|'queued'|'sending'|'accepted'|'delivered'|'read'|null|NotGiven $state Only messages this number sent that got exactly this far.
     * @param int|null|NotGiven $until Unix seconds.
     * @param bool|NotGiven $with_files Only pictures, videos, sounds, documents and stickers.
     * @param bool|NotGiven $with_links Only messages with a link in them.
     * @return Found
     */
    public function list(string $device, int|null|NotGiven $before = NotGiven::Value, string|null|NotGiven $chat = NotGiven::Value, bool|NotGiven $count = NotGiven::Value, bool|null|NotGiven $from_me = NotGiven::Value, array|NotGiven $kinds = NotGiven::Value, int|null|NotGiven $limit = NotGiven::Value, int|NotGiven $offset = NotGiven::Value, string|null|NotGiven $query = NotGiven::Value, string|null|NotGiven $sender = NotGiven::Value, int|null|NotGiven $since = NotGiven::Value, bool|NotGiven $starred = NotGiven::Value, string|null|NotGiven $state = NotGiven::Value, int|null|NotGiven $until = NotGiven::Value, bool|NotGiven $with_files = NotGiven::Value, bool|NotGiven $with_links = NotGiven::Value): array
    {
        return $this->gateway->call('GET', '/v1/devices/{device}/messages', get_defined_vars());
    }

    /**
     * Make a message id before you send. Give it as `id` to a send operation, and your own records know the message first.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @return NewId
     */
    public function newId(string $device): array
    {
        return $this->gateway->call('GET', '/v1/devices/{device}/new-message-id', get_defined_vars());
    }

    /**
     * Read what somebody ordered with a message: each product with its price, and the sum.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $id The id of the message, from the answer to sending it or from an event.
     * @return Order
     */
    public function order(string $device, string $id): array
    {
        return $this->gateway->call('GET', '/v1/devices/{device}/messages/{id}/order', get_defined_vars());
    }

    /**
     * Pin a message in its chat for everyone.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $id The id of the message, from the answer to sending it or from an event.
     * @param int|null|NotGiven $seconds 86400, 604800 or 2592000. One week when left out.
     * @return Sent
     */
    public function pin(string $device, string $id, int|null|NotGiven $seconds = NotGiven::Value, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/messages/{id}/pin', get_defined_vars());
    }

    /**
     * Plan a call that people can say yes to. `messages.call_off` takes it back.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param int $starts_at Unix time in seconds.
     * @param string $title A bold line above the text.
     * @param Destination $to Phone number with country code, a username such as `@demo`, or the address of a group or channel.
     * @param bool|NotGiven $any_hour Send it at once, also outside the sending hours of this device. For a login code, for example.
     * @param bool|NotGiven $by_person A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone.
     * @param bool|NotGiven $canceled Set when it was called off, which `messages.call_off` does.
     * @param int|null|NotGiven $disappearing_seconds The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay.
     * @param bool|NotGiven $forwarded Show the message as forwarded.
     * @param string|null|NotGiven $id Your own id for this message, made with `messages.new_id`. One is made up when you leave it out.
     * @param bool|NotGiven $important This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`.
     * @param bool|NotGiven $mention_all Mention everyone in the group without listing them.
     * @param list<Address>|NotGiven $mentions People to mention. Write `@` and their number in the text where the name should appear.
     * @param mixed|NotGiven $metadata Your own data about this message. It comes back with the message and in its webhooks.
     * @param string|null|NotGiven $reply_to The id of the message this one answers.
     * @param int|null|NotGiven $send_at Unix time in seconds to send the message at. It is sent at once when left out.
     * @param int|null|NotGiven $typing_seconds Show "typing" for this many seconds first, or "recording" before a voice note. At most 60.
     * @param bool|NotGiven $video A call with pictures.
     * @param int|NotGiven $wait_seconds Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk.
     * @return Message
     */
    public function planCall(string $device, int $starts_at, string $title, string $to, bool|NotGiven $any_hour = NotGiven::Value, bool|NotGiven $by_person = NotGiven::Value, bool|NotGiven $canceled = NotGiven::Value, int|null|NotGiven $disappearing_seconds = NotGiven::Value, bool|NotGiven $forwarded = NotGiven::Value, string|null|NotGiven $id = NotGiven::Value, bool|NotGiven $important = NotGiven::Value, bool|NotGiven $mention_all = NotGiven::Value, array|NotGiven $mentions = NotGiven::Value, mixed $metadata = NotGiven::Value, string|null|NotGiven $reply_to = NotGiven::Value, int|null|NotGiven $send_at = NotGiven::Value, int|null|NotGiven $typing_seconds = NotGiven::Value, bool|NotGiven $video = NotGiven::Value, int|NotGiven $wait_seconds = NotGiven::Value, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/messages/scheduled-call', get_defined_vars());
    }

    /**
     * Tell the sender that a voice note was played.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $id The id of the message, from the answer to sending it or from an event.
     * @return Done
     */
    public function played(string $device, string $id, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/messages/{id}/played', get_defined_vars());
    }

    /**
     * Write to a practice number as one of its people, to try your webhook or bot without a phone. Real numbers refuse it.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param Content $content What it says, in the form that messages have everywhere here, such as `{"type": "text", "text": "Hi"}`.
     * @param Address $from Who wrote it: a phone number with country code.
     * @param int|null|NotGiven $at When it was written, in unix seconds. Now when left out.
     * @param Address|null|NotGiven $group The address of the group it was written in. Left out for a message to this device alone.
     * @param string|null|NotGiven $id Your own id of the message, up to 128 characters. The same id is taken once, so you can safely send it again.
     * @param string|null|NotGiven $name The name of the person who wrote it.
     * @param string|null|NotGiven $reply_to The id of the message it answers.
     * @return RelayTaken
     */
    public function practice(string $device, array $content, string $from, int|null|NotGiven $at = NotGiven::Value, string|null|NotGiven $group = NotGiven::Value, string|null|NotGiven $id = NotGiven::Value, string|null|NotGiven $name = NotGiven::Value, string|null|NotGiven $reply_to = NotGiven::Value, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/messages/practice', get_defined_vars());
    }

    /**
     * Press a button or choose a row in a message that came in, as a person would.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $id The id of the message, from the answer to sending it or from an event.
     * @param string $option The id or the text of the button or the row.
     * @param int|NotGiven $wait_seconds Wait up to this many seconds for WhatsApp's answer.
     * @return Message
     */
    public function press(string $device, string $id, string $option, int|NotGiven $wait_seconds = NotGiven::Value, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/messages/{id}/press', get_defined_vars());
    }

    /**
     * Read a message in WhatsApp's own form, with everything in it that no other field shows.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $id The id of the message, from the answer to sending it or from an event.
     * @return Whole
     */
    public function raw(string $device, string $id): array
    {
        return $this->gateway->call('GET', '/v1/devices/{device}/messages/{id}/raw', get_defined_vars());
    }

    /**
     * React to a message with an emoji.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $id The id of the message, from the answer to sending it or from an event.
     * @param string $emoji One emoji. Empty takes your reaction back.
     * @return Sent
     */
    public function react(string $device, string $id, string $emoji, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('PUT', '/v1/devices/{device}/messages/{id}/reaction', get_defined_vars());
    }

    /**
     * List who reacted to a message and with what.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $id The id of the message, from the answer to sending it or from an event.
     * @return list<Reaction>
     */
    public function reactions(string $device, string $id): array
    {
        return $this->gateway->call('GET', '/v1/devices/{device}/messages/{id}/reactions', get_defined_vars());
    }

    /**
     * Send the read receipt of a received message.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $id The id of the message, from the answer to sending it or from an event.
     * @return Done
     */
    public function read(string $device, string $id, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/messages/{id}/read', get_defined_vars());
    }

    /**
     * List who got, read and played a sent message, with the times. For a status these are its viewers.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $id The id of the message, from the answer to sending it or from an event.
     * @return Readers
     */
    public function receipts(string $device, string $id): array
    {
        return $this->gateway->call('GET', '/v1/devices/{device}/messages/{id}/receipts', get_defined_vars());
    }

    /**
     * End a message that waits for a person, so that it is never sent.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $id The id of the message, from the answer to sending it or from an event.
     * @param string|null|NotGiven $reason For whoever wrote it. The answer of the API and the webhook carry it.
     * @return Message
     */
    public function refuse(string $device, string $id, string|null|NotGiven $reason = NotGiven::Value, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/messages/{id}/refuse', get_defined_vars());
    }

    /**
     * Report one message or status to WhatsApp. `groups.report` tells the admins of a group instead.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $id The id of the message, from the answer to sending it or from an event.
     * @return Done
     */
    public function report(string $device, string $id, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/messages/{id}/report', get_defined_vars());
    }

    /**
     * Ask where somebody is, with a button that sends their location.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $text The words above the button that shares a place.
     * @param Destination $to Phone number with country code, a username such as `@demo`, or the address of a group or channel.
     * @param bool|NotGiven $any_hour Send it at once, also outside the sending hours of this device. For a login code, for example.
     * @param bool|NotGiven $by_person A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone.
     * @param int|null|NotGiven $disappearing_seconds The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay.
     * @param string|null|NotGiven $footer A small grey line at the end.
     * @param bool|NotGiven $forwarded Show the message as forwarded.
     * @param string|null|NotGiven $id Your own id for this message, made with `messages.new_id`. One is made up when you leave it out.
     * @param bool|NotGiven $important This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`.
     * @param bool|NotGiven $mention_all Mention everyone in the group without listing them.
     * @param list<Address>|NotGiven $mentions People to mention. Write `@` and their number in the text where the name should appear.
     * @param mixed|NotGiven $metadata Your own data about this message. It comes back with the message and in its webhooks.
     * @param string|null|NotGiven $reply_to The id of the message this one answers.
     * @param int|null|NotGiven $send_at Unix time in seconds to send the message at. It is sent at once when left out.
     * @param int|null|NotGiven $typing_seconds Show "typing" for this many seconds first, or "recording" before a voice note. At most 60.
     * @param int|NotGiven $wait_seconds Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk.
     * @return Message
     */
    public function requestLocation(string $device, string $text, string $to, bool|NotGiven $any_hour = NotGiven::Value, bool|NotGiven $by_person = NotGiven::Value, int|null|NotGiven $disappearing_seconds = NotGiven::Value, string|null|NotGiven $footer = NotGiven::Value, bool|NotGiven $forwarded = NotGiven::Value, string|null|NotGiven $id = NotGiven::Value, bool|NotGiven $important = NotGiven::Value, bool|NotGiven $mention_all = NotGiven::Value, array|NotGiven $mentions = NotGiven::Value, mixed $metadata = NotGiven::Value, string|null|NotGiven $reply_to = NotGiven::Value, int|null|NotGiven $send_at = NotGiven::Value, int|null|NotGiven $typing_seconds = NotGiven::Value, int|NotGiven $wait_seconds = NotGiven::Value, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/messages/location-request', get_defined_vars());
    }

    /**
     * Ask for money with WhatsApp's own payment request, in countries where WhatsApp can pay.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param float $amount How much, in the currency, such as `125000` or `9.95`.
     * @param string $currency Three letters, such as `INR`.
     * @param Destination $to Phone number with country code, a username such as `@demo`, or the address of a group or channel.
     * @param bool|NotGiven $any_hour Send it at once, also outside the sending hours of this device. For a login code, for example.
     * @param bool|NotGiven $by_person A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone.
     * @param int|null|NotGiven $disappearing_seconds The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay.
     * @param int|null|NotGiven $expires_at Unix time in seconds.
     * @param bool|NotGiven $forwarded Show the message as forwarded.
     * @param string|null|NotGiven $id Your own id for this message, made with `messages.new_id`. One is made up when you leave it out.
     * @param bool|NotGiven $important This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`.
     * @param bool|NotGiven $mention_all Mention everyone in the group without listing them.
     * @param list<Address>|NotGiven $mentions People to mention. Write `@` and their number in the text where the name should appear.
     * @param mixed|NotGiven $metadata Your own data about this message. It comes back with the message and in its webhooks.
     * @param string|null|NotGiven $note A line that goes with it.
     * @param string|null|NotGiven $reply_to The id of the message this one answers.
     * @param int|null|NotGiven $send_at Unix time in seconds to send the message at. It is sent at once when left out.
     * @param int|null|NotGiven $typing_seconds Show "typing" for this many seconds first, or "recording" before a voice note. At most 60.
     * @param int|NotGiven $wait_seconds Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk.
     * @return Message
     */
    public function requestPayment(string $device, float $amount, string $currency, string $to, bool|NotGiven $any_hour = NotGiven::Value, bool|NotGiven $by_person = NotGiven::Value, int|null|NotGiven $disappearing_seconds = NotGiven::Value, int|null|NotGiven $expires_at = NotGiven::Value, bool|NotGiven $forwarded = NotGiven::Value, string|null|NotGiven $id = NotGiven::Value, bool|NotGiven $important = NotGiven::Value, bool|NotGiven $mention_all = NotGiven::Value, array|NotGiven $mentions = NotGiven::Value, mixed $metadata = NotGiven::Value, string|null|NotGiven $note = NotGiven::Value, string|null|NotGiven $reply_to = NotGiven::Value, int|null|NotGiven $send_at = NotGiven::Value, int|null|NotGiven $typing_seconds = NotGiven::Value, int|NotGiven $wait_seconds = NotGiven::Value, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/messages/payment-request', get_defined_vars());
    }

    /**
     * Ask a person who hides their number to share it.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param Destination $to Phone number with country code, a username such as `@demo`, or the address of a group or channel.
     * @param bool|NotGiven $any_hour Send it at once, also outside the sending hours of this device. For a login code, for example.
     * @param bool|NotGiven $by_person A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone.
     * @param int|null|NotGiven $disappearing_seconds The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay.
     * @param bool|NotGiven $forwarded Show the message as forwarded.
     * @param string|null|NotGiven $id Your own id for this message, made with `messages.new_id`. One is made up when you leave it out.
     * @param bool|NotGiven $important This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`.
     * @param bool|NotGiven $mention_all Mention everyone in the group without listing them.
     * @param list<Address>|NotGiven $mentions People to mention. Write `@` and their number in the text where the name should appear.
     * @param mixed|NotGiven $metadata Your own data about this message. It comes back with the message and in its webhooks.
     * @param string|null|NotGiven $reply_to The id of the message this one answers.
     * @param int|null|NotGiven $send_at Unix time in seconds to send the message at. It is sent at once when left out.
     * @param int|null|NotGiven $typing_seconds Show "typing" for this many seconds first, or "recording" before a voice note. At most 60.
     * @param int|NotGiven $wait_seconds Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk.
     * @return Message
     */
    public function requestPhone(string $device, string $to, bool|NotGiven $any_hour = NotGiven::Value, bool|NotGiven $by_person = NotGiven::Value, int|null|NotGiven $disappearing_seconds = NotGiven::Value, bool|NotGiven $forwarded = NotGiven::Value, string|null|NotGiven $id = NotGiven::Value, bool|NotGiven $important = NotGiven::Value, bool|NotGiven $mention_all = NotGiven::Value, array|NotGiven $mentions = NotGiven::Value, mixed $metadata = NotGiven::Value, string|null|NotGiven $reply_to = NotGiven::Value, int|null|NotGiven $send_at = NotGiven::Value, int|null|NotGiven $typing_seconds = NotGiven::Value, int|NotGiven $wait_seconds = NotGiven::Value, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/messages/phone-request', get_defined_vars());
    }

    /**
     * Delete a message for everyone. Group admins can delete messages of others.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $id The id of the message, from the answer to sending it or from an event.
     * @return Sent
     */
    public function revoke(string $device, string $id, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('DELETE', '/v1/devices/{device}/messages/{id}', get_defined_vars());
    }

    /**
     * Find messages by their words, in one chat or in all.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $query Words from the message. The beginning of a word is enough.
     * @param int|null|NotGiven $before Continue from `next_before` of the page you have.
     * @param string|null|NotGiven $chat A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
     * @param int|null|NotGiven $limit 1 to 200, 50 when left out.
     * @return Hits
     */
    public function search(string $device, string $query, int|null|NotGiven $before = NotGiven::Value, string|null|NotGiven $chat = NotGiven::Value, int|null|NotGiven $limit = NotGiven::Value): array
    {
        return $this->gateway->call('GET', '/v1/devices/{device}/messages/search', get_defined_vars());
    }

    /**
     * Send a message of any kind. `type` says which one.
     *
     * @param SendAny $message
     * @param string $device The id of a device, or `default` for the only one there is.
     * @return Message
     */
    public function send(array $message, string $device, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/messages', [...$message, 'device' => $device, 'idempotencyKey' => $idempotencyKey]);
    }

    /**
     * Send several images and videos as one album.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param list<AlbumItem> $items 2 to 30 images or videos.
     * @param Destination $to Phone number with country code, a username such as `@demo`, or the address of a group or channel.
     * @param bool|NotGiven $any_hour Send it at once, also outside the sending hours of this device. For a login code, for example.
     * @param bool|NotGiven $by_person A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone.
     * @param int|null|NotGiven $disappearing_seconds The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay.
     * @param bool|NotGiven $forwarded Show the message as forwarded.
     * @param string|null|NotGiven $id Your own id for this message, made with `messages.new_id`. One is made up when you leave it out.
     * @param bool|NotGiven $important This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`.
     * @param bool|NotGiven $mention_all Mention everyone in the group without listing them.
     * @param list<Address>|NotGiven $mentions People to mention. Write `@` and their number in the text where the name should appear.
     * @param mixed|NotGiven $metadata Your own data about this message. It comes back with the message and in its webhooks.
     * @param string|null|NotGiven $reply_to The id of the message this one answers.
     * @param int|null|NotGiven $send_at Unix time in seconds to send the message at. It is sent at once when left out.
     * @param int|null|NotGiven $typing_seconds Show "typing" for this many seconds first, or "recording" before a voice note. At most 60.
     * @param int|NotGiven $wait_seconds Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk.
     * @return Message
     */
    public function sendAlbum(string $device, array $items, string $to, bool|NotGiven $any_hour = NotGiven::Value, bool|NotGiven $by_person = NotGiven::Value, int|null|NotGiven $disappearing_seconds = NotGiven::Value, bool|NotGiven $forwarded = NotGiven::Value, string|null|NotGiven $id = NotGiven::Value, bool|NotGiven $important = NotGiven::Value, bool|NotGiven $mention_all = NotGiven::Value, array|NotGiven $mentions = NotGiven::Value, mixed $metadata = NotGiven::Value, string|null|NotGiven $reply_to = NotGiven::Value, int|null|NotGiven $send_at = NotGiven::Value, int|null|NotGiven $typing_seconds = NotGiven::Value, int|NotGiven $wait_seconds = NotGiven::Value, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/messages/album', get_defined_vars());
    }

    /**
     * Send an audio file.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param Media $file
     * @param Destination $to Phone number with country code, a username such as `@demo`, or the address of a group or channel.
     * @param bool|NotGiven $any_hour Send it at once, also outside the sending hours of this device. For a login code, for example.
     * @param bool|NotGiven $by_person A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone.
     * @param int|null|NotGiven $disappearing_seconds The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay.
     * @param bool|NotGiven $forwarded Show the message as forwarded.
     * @param string|null|NotGiven $id Your own id for this message, made with `messages.new_id`. One is made up when you leave it out.
     * @param bool|NotGiven $important This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`.
     * @param bool|NotGiven $mention_all Mention everyone in the group without listing them.
     * @param list<Address>|NotGiven $mentions People to mention. Write `@` and their number in the text where the name should appear.
     * @param mixed|NotGiven $metadata Your own data about this message. It comes back with the message and in its webhooks.
     * @param string|null|NotGiven $reply_to The id of the message this one answers.
     * @param int|null|NotGiven $send_at Unix time in seconds to send the message at. It is sent at once when left out.
     * @param int|null|NotGiven $typing_seconds Show "typing" for this many seconds first, or "recording" before a voice note. At most 60.
     * @param int|NotGiven $wait_seconds Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk.
     * @return Message
     */
    public function sendAudio(string $device, array|File $file, string $to, bool|NotGiven $any_hour = NotGiven::Value, bool|NotGiven $by_person = NotGiven::Value, int|null|NotGiven $disappearing_seconds = NotGiven::Value, bool|NotGiven $forwarded = NotGiven::Value, string|null|NotGiven $id = NotGiven::Value, bool|NotGiven $important = NotGiven::Value, bool|NotGiven $mention_all = NotGiven::Value, array|NotGiven $mentions = NotGiven::Value, mixed $metadata = NotGiven::Value, string|null|NotGiven $reply_to = NotGiven::Value, int|null|NotGiven $send_at = NotGiven::Value, int|null|NotGiven $typing_seconds = NotGiven::Value, int|NotGiven $wait_seconds = NotGiven::Value, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/messages/audio', get_defined_vars());
    }

    /**
     * Send a bill with its products, the total, and how to pay it.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param Bill $bill What is bought, what it costs and how it can be paid.
     * @param string $text The words above the buttons, the cards or the list.
     * @param Destination $to Phone number with country code, a username such as `@demo`, or the address of a group or channel.
     * @param bool|NotGiven $any_hour Send it at once, also outside the sending hours of this device. For a login code, for example.
     * @param bool|NotGiven $by_person A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone.
     * @param int|null|NotGiven $disappearing_seconds The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay.
     * @param Media|null|NotGiven $file An image above it.
     * @param string|null|NotGiven $footer A small grey line at the end.
     * @param bool|NotGiven $forwarded Show the message as forwarded.
     * @param string|null|NotGiven $id Your own id for this message, made with `messages.new_id`. One is made up when you leave it out.
     * @param bool|NotGiven $important This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`.
     * @param bool|NotGiven $mention_all Mention everyone in the group without listing them.
     * @param list<Address>|NotGiven $mentions People to mention. Write `@` and their number in the text where the name should appear.
     * @param mixed|NotGiven $metadata Your own data about this message. It comes back with the message and in its webhooks.
     * @param string|null|NotGiven $reply_to The id of the message this one answers.
     * @param int|null|NotGiven $send_at Unix time in seconds to send the message at. It is sent at once when left out.
     * @param int|null|NotGiven $typing_seconds Show "typing" for this many seconds first, or "recording" before a voice note. At most 60.
     * @param int|NotGiven $wait_seconds Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk.
     * @return Message
     */
    public function sendBill(string $device, array $bill, string $text, string $to, bool|NotGiven $any_hour = NotGiven::Value, bool|NotGiven $by_person = NotGiven::Value, int|null|NotGiven $disappearing_seconds = NotGiven::Value, array|File|null|NotGiven $file = NotGiven::Value, string|null|NotGiven $footer = NotGiven::Value, bool|NotGiven $forwarded = NotGiven::Value, string|null|NotGiven $id = NotGiven::Value, bool|NotGiven $important = NotGiven::Value, bool|NotGiven $mention_all = NotGiven::Value, array|NotGiven $mentions = NotGiven::Value, mixed $metadata = NotGiven::Value, string|null|NotGiven $reply_to = NotGiven::Value, int|null|NotGiven $send_at = NotGiven::Value, int|null|NotGiven $typing_seconds = NotGiven::Value, int|NotGiven $wait_seconds = NotGiven::Value, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/messages/bill', get_defined_vars());
    }

    /**
     * Send a text with buttons, and an image or video above it if you like.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param list<Button> $buttons 1 to 10 buttons: a reply, a link, a call or a code to copy.
     * @param string $text The words above the buttons, the cards or the list.
     * @param Destination $to Phone number with country code, a username such as `@demo`, or the address of a group or channel.
     * @param bool|NotGiven $any_hour Send it at once, also outside the sending hours of this device. For a login code, for example.
     * @param bool|NotGiven $by_person A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone.
     * @param int|null|NotGiven $disappearing_seconds The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay.
     * @param Media|null|NotGiven $file
     * @param string|null|NotGiven $footer A small grey line at the end.
     * @param bool|NotGiven $forwarded Show the message as forwarded.
     * @param string|null|NotGiven $id Your own id for this message, made with `messages.new_id`. One is made up when you leave it out.
     * @param bool|NotGiven $important This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`.
     * @param bool|NotGiven $mention_all Mention everyone in the group without listing them.
     * @param list<Address>|NotGiven $mentions People to mention. Write `@` and their number in the text where the name should appear.
     * @param mixed|NotGiven $metadata Your own data about this message. It comes back with the message and in its webhooks.
     * @param string|null|NotGiven $reply_to The id of the message this one answers.
     * @param int|null|NotGiven $send_at Unix time in seconds to send the message at. It is sent at once when left out.
     * @param string|null|NotGiven $title A bold line above the text.
     * @param int|null|NotGiven $typing_seconds Show "typing" for this many seconds first, or "recording" before a voice note. At most 60.
     * @param int|NotGiven $wait_seconds Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk.
     * @return Message
     */
    public function sendButtons(string $device, array $buttons, string $text, string $to, bool|NotGiven $any_hour = NotGiven::Value, bool|NotGiven $by_person = NotGiven::Value, int|null|NotGiven $disappearing_seconds = NotGiven::Value, array|File|null|NotGiven $file = NotGiven::Value, string|null|NotGiven $footer = NotGiven::Value, bool|NotGiven $forwarded = NotGiven::Value, string|null|NotGiven $id = NotGiven::Value, bool|NotGiven $important = NotGiven::Value, bool|NotGiven $mention_all = NotGiven::Value, array|NotGiven $mentions = NotGiven::Value, mixed $metadata = NotGiven::Value, string|null|NotGiven $reply_to = NotGiven::Value, int|null|NotGiven $send_at = NotGiven::Value, string|null|NotGiven $title = NotGiven::Value, int|null|NotGiven $typing_seconds = NotGiven::Value, int|NotGiven $wait_seconds = NotGiven::Value, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/messages/buttons', get_defined_vars());
    }

    /**
     * Send cards that people swipe through.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param list<Card> $cards 2 to 10 cards.
     * @param string $text The words above the buttons, the cards or the list.
     * @param Destination $to Phone number with country code, a username such as `@demo`, or the address of a group or channel.
     * @param bool|NotGiven $any_hour Send it at once, also outside the sending hours of this device. For a login code, for example.
     * @param bool|NotGiven $by_person A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone.
     * @param int|null|NotGiven $disappearing_seconds The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay.
     * @param string|null|NotGiven $footer A small grey line at the end.
     * @param bool|NotGiven $forwarded Show the message as forwarded.
     * @param string|null|NotGiven $id Your own id for this message, made with `messages.new_id`. One is made up when you leave it out.
     * @param bool|NotGiven $important This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`.
     * @param bool|NotGiven $mention_all Mention everyone in the group without listing them.
     * @param list<Address>|NotGiven $mentions People to mention. Write `@` and their number in the text where the name should appear.
     * @param mixed|NotGiven $metadata Your own data about this message. It comes back with the message and in its webhooks.
     * @param string|null|NotGiven $reply_to The id of the message this one answers.
     * @param int|null|NotGiven $send_at Unix time in seconds to send the message at. It is sent at once when left out.
     * @param int|null|NotGiven $typing_seconds Show "typing" for this many seconds first, or "recording" before a voice note. At most 60.
     * @param int|NotGiven $wait_seconds Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk.
     * @return Message
     */
    public function sendCarousel(string $device, array $cards, string $text, string $to, bool|NotGiven $any_hour = NotGiven::Value, bool|NotGiven $by_person = NotGiven::Value, int|null|NotGiven $disappearing_seconds = NotGiven::Value, string|null|NotGiven $footer = NotGiven::Value, bool|NotGiven $forwarded = NotGiven::Value, string|null|NotGiven $id = NotGiven::Value, bool|NotGiven $important = NotGiven::Value, bool|NotGiven $mention_all = NotGiven::Value, array|NotGiven $mentions = NotGiven::Value, mixed $metadata = NotGiven::Value, string|null|NotGiven $reply_to = NotGiven::Value, int|null|NotGiven $send_at = NotGiven::Value, int|null|NotGiven $typing_seconds = NotGiven::Value, int|NotGiven $wait_seconds = NotGiven::Value, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/messages/carousel', get_defined_vars());
    }

    /**
     * Send the whole catalog of a business.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param Address $owner The business that owns the catalog.
     * @param string $title A bold line above the text.
     * @param Destination $to Phone number with country code, a username such as `@demo`, or the address of a group or channel.
     * @param bool|NotGiven $any_hour Send it at once, also outside the sending hours of this device. For a login code, for example.
     * @param bool|NotGiven $by_person A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone.
     * @param string|null|NotGiven $description The line under the name of the catalog.
     * @param int|null|NotGiven $disappearing_seconds The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay.
     * @param Media|null|NotGiven $file
     * @param string|null|NotGiven $footer A small grey line at the end.
     * @param bool|NotGiven $forwarded Show the message as forwarded.
     * @param string|null|NotGiven $id Your own id for this message, made with `messages.new_id`. One is made up when you leave it out.
     * @param bool|NotGiven $important This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`.
     * @param bool|NotGiven $mention_all Mention everyone in the group without listing them.
     * @param list<Address>|NotGiven $mentions People to mention. Write `@` and their number in the text where the name should appear.
     * @param mixed|NotGiven $metadata Your own data about this message. It comes back with the message and in its webhooks.
     * @param string|null|NotGiven $reply_to The id of the message this one answers.
     * @param int|null|NotGiven $send_at Unix time in seconds to send the message at. It is sent at once when left out.
     * @param string|null|NotGiven $text The words above the buttons, the cards or the list.
     * @param int|null|NotGiven $typing_seconds Show "typing" for this many seconds first, or "recording" before a voice note. At most 60.
     * @param int|NotGiven $wait_seconds Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk.
     * @return Message
     */
    public function sendCatalog(string $device, string $owner, string $title, string $to, bool|NotGiven $any_hour = NotGiven::Value, bool|NotGiven $by_person = NotGiven::Value, string|null|NotGiven $description = NotGiven::Value, int|null|NotGiven $disappearing_seconds = NotGiven::Value, array|File|null|NotGiven $file = NotGiven::Value, string|null|NotGiven $footer = NotGiven::Value, bool|NotGiven $forwarded = NotGiven::Value, string|null|NotGiven $id = NotGiven::Value, bool|NotGiven $important = NotGiven::Value, bool|NotGiven $mention_all = NotGiven::Value, array|NotGiven $mentions = NotGiven::Value, mixed $metadata = NotGiven::Value, string|null|NotGiven $reply_to = NotGiven::Value, int|null|NotGiven $send_at = NotGiven::Value, string|null|NotGiven $text = NotGiven::Value, int|null|NotGiven $typing_seconds = NotGiven::Value, int|NotGiven $wait_seconds = NotGiven::Value, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/messages/catalog', get_defined_vars());
    }

    /**
     * Send somebody the invitation to run a channel with you, made by `channels.invite_admin`.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param Address $channel
     * @param string $name The name of the channel, shown on the invitation.
     * @param Destination $to Phone number with country code, a username such as `@demo`, or the address of a group or channel.
     * @param bool|NotGiven $any_hour Send it at once, also outside the sending hours of this device. For a login code, for example.
     * @param bool|NotGiven $by_person A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone.
     * @param string|null|NotGiven $caption The words under the invitation.
     * @param int|null|NotGiven $disappearing_seconds The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay.
     * @param int|null|NotGiven $expires_at When the invitation ends, in Unix seconds.
     * @param bool|NotGiven $forwarded Show the message as forwarded.
     * @param string|null|NotGiven $id Your own id for this message, made with `messages.new_id`. One is made up when you leave it out.
     * @param bool|NotGiven $important This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`.
     * @param bool|NotGiven $mention_all Mention everyone in the group without listing them.
     * @param list<Address>|NotGiven $mentions People to mention. Write `@` and their number in the text where the name should appear.
     * @param mixed|NotGiven $metadata Your own data about this message. It comes back with the message and in its webhooks.
     * @param string|null|NotGiven $reply_to The id of the message this one answers.
     * @param int|null|NotGiven $send_at Unix time in seconds to send the message at. It is sent at once when left out.
     * @param int|null|NotGiven $typing_seconds Show "typing" for this many seconds first, or "recording" before a voice note. At most 60.
     * @param int|NotGiven $wait_seconds Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk.
     * @return Message
     */
    public function sendChannelAdminInvite(string $device, string $channel, string $name, string $to, bool|NotGiven $any_hour = NotGiven::Value, bool|NotGiven $by_person = NotGiven::Value, string|null|NotGiven $caption = NotGiven::Value, int|null|NotGiven $disappearing_seconds = NotGiven::Value, int|null|NotGiven $expires_at = NotGiven::Value, bool|NotGiven $forwarded = NotGiven::Value, string|null|NotGiven $id = NotGiven::Value, bool|NotGiven $important = NotGiven::Value, bool|NotGiven $mention_all = NotGiven::Value, array|NotGiven $mentions = NotGiven::Value, mixed $metadata = NotGiven::Value, string|null|NotGiven $reply_to = NotGiven::Value, int|null|NotGiven $send_at = NotGiven::Value, int|null|NotGiven $typing_seconds = NotGiven::Value, int|NotGiven $wait_seconds = NotGiven::Value, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/messages/channel-admin-invite', get_defined_vars());
    }

    /**
     * Send a card that invites people to follow a channel.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param Address $channel
     * @param string $name The name of the channel, as the invitation shows it.
     * @param Destination $to Phone number with country code, a username such as `@demo`, or the address of a group or channel.
     * @param bool|NotGiven $any_hour Send it at once, also outside the sending hours of this device. For a login code, for example.
     * @param bool|NotGiven $by_person A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone.
     * @param string|null|NotGiven $caption The words under the file. The marks for bold and italic work here too.
     * @param int|null|NotGiven $disappearing_seconds The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay.
     * @param bool|NotGiven $forwarded Show the message as forwarded.
     * @param string|null|NotGiven $id Your own id for this message, made with `messages.new_id`. One is made up when you leave it out.
     * @param bool|NotGiven $important This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`.
     * @param bool|NotGiven $mention_all Mention everyone in the group without listing them.
     * @param list<Address>|NotGiven $mentions People to mention. Write `@` and their number in the text where the name should appear.
     * @param mixed|NotGiven $metadata Your own data about this message. It comes back with the message and in its webhooks.
     * @param Media|null|NotGiven $picture The picture on the card.
     * @param string|null|NotGiven $reply_to The id of the message this one answers.
     * @param int|null|NotGiven $send_at Unix time in seconds to send the message at. It is sent at once when left out.
     * @param int|null|NotGiven $typing_seconds Show "typing" for this many seconds first, or "recording" before a voice note. At most 60.
     * @param int|NotGiven $wait_seconds Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk.
     * @return Message
     */
    public function sendChannelInvite(string $device, string $channel, string $name, string $to, bool|NotGiven $any_hour = NotGiven::Value, bool|NotGiven $by_person = NotGiven::Value, string|null|NotGiven $caption = NotGiven::Value, int|null|NotGiven $disappearing_seconds = NotGiven::Value, bool|NotGiven $forwarded = NotGiven::Value, string|null|NotGiven $id = NotGiven::Value, bool|NotGiven $important = NotGiven::Value, bool|NotGiven $mention_all = NotGiven::Value, array|NotGiven $mentions = NotGiven::Value, mixed $metadata = NotGiven::Value, array|File|null|NotGiven $picture = NotGiven::Value, string|null|NotGiven $reply_to = NotGiven::Value, int|null|NotGiven $send_at = NotGiven::Value, int|null|NotGiven $typing_seconds = NotGiven::Value, int|NotGiven $wait_seconds = NotGiven::Value, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/messages/channel-invite', get_defined_vars());
    }

    /**
     * Send one or more contacts.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param list<ContactCard> $contacts 1 to 100 people whose cards you send.
     * @param Destination $to Phone number with country code, a username such as `@demo`, or the address of a group or channel.
     * @param bool|NotGiven $any_hour Send it at once, also outside the sending hours of this device. For a login code, for example.
     * @param bool|NotGiven $by_person A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone.
     * @param int|null|NotGiven $disappearing_seconds The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay.
     * @param bool|NotGiven $forwarded Show the message as forwarded.
     * @param string|null|NotGiven $id Your own id for this message, made with `messages.new_id`. One is made up when you leave it out.
     * @param bool|NotGiven $important This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`.
     * @param bool|NotGiven $mention_all Mention everyone in the group without listing them.
     * @param list<Address>|NotGiven $mentions People to mention. Write `@` and their number in the text where the name should appear.
     * @param mixed|NotGiven $metadata Your own data about this message. It comes back with the message and in its webhooks.
     * @param string|null|NotGiven $reply_to The id of the message this one answers.
     * @param int|null|NotGiven $send_at Unix time in seconds to send the message at. It is sent at once when left out.
     * @param int|null|NotGiven $typing_seconds Show "typing" for this many seconds first, or "recording" before a voice note. At most 60.
     * @param int|NotGiven $wait_seconds Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk.
     * @return Message
     */
    public function sendContacts(string $device, array $contacts, string $to, bool|NotGiven $any_hour = NotGiven::Value, bool|NotGiven $by_person = NotGiven::Value, int|null|NotGiven $disappearing_seconds = NotGiven::Value, bool|NotGiven $forwarded = NotGiven::Value, string|null|NotGiven $id = NotGiven::Value, bool|NotGiven $important = NotGiven::Value, bool|NotGiven $mention_all = NotGiven::Value, array|NotGiven $mentions = NotGiven::Value, mixed $metadata = NotGiven::Value, string|null|NotGiven $reply_to = NotGiven::Value, int|null|NotGiven $send_at = NotGiven::Value, int|null|NotGiven $typing_seconds = NotGiven::Value, int|NotGiven $wait_seconds = NotGiven::Value, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/messages/contacts', get_defined_vars());
    }

    /**
     * Send any file as a document.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param Media $file
     * @param Destination $to Phone number with country code, a username such as `@demo`, or the address of a group or channel.
     * @param bool|NotGiven $any_hour Send it at once, also outside the sending hours of this device. For a login code, for example.
     * @param bool|NotGiven $by_person A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone.
     * @param string|null|NotGiven $caption The words under the file. The marks for bold and italic work here too.
     * @param int|null|NotGiven $disappearing_seconds The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay.
     * @param bool|NotGiven $forwarded Show the message as forwarded.
     * @param string|null|NotGiven $id Your own id for this message, made with `messages.new_id`. One is made up when you leave it out.
     * @param bool|NotGiven $important This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`.
     * @param bool|NotGiven $mention_all Mention everyone in the group without listing them.
     * @param list<Address>|NotGiven $mentions People to mention. Write `@` and their number in the text where the name should appear.
     * @param mixed|NotGiven $metadata Your own data about this message. It comes back with the message and in its webhooks.
     * @param string|null|NotGiven $reply_to The id of the message this one answers.
     * @param int|null|NotGiven $send_at Unix time in seconds to send the message at. It is sent at once when left out.
     * @param int|null|NotGiven $typing_seconds Show "typing" for this many seconds first, or "recording" before a voice note. At most 60.
     * @param int|NotGiven $wait_seconds Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk.
     * @return Message
     */
    public function sendDocument(string $device, array|File $file, string $to, bool|NotGiven $any_hour = NotGiven::Value, bool|NotGiven $by_person = NotGiven::Value, string|null|NotGiven $caption = NotGiven::Value, int|null|NotGiven $disappearing_seconds = NotGiven::Value, bool|NotGiven $forwarded = NotGiven::Value, string|null|NotGiven $id = NotGiven::Value, bool|NotGiven $important = NotGiven::Value, bool|NotGiven $mention_all = NotGiven::Value, array|NotGiven $mentions = NotGiven::Value, mixed $metadata = NotGiven::Value, string|null|NotGiven $reply_to = NotGiven::Value, int|null|NotGiven $send_at = NotGiven::Value, int|null|NotGiven $typing_seconds = NotGiven::Value, int|NotGiven $wait_seconds = NotGiven::Value, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/messages/document', get_defined_vars());
    }

    /**
     * Send an event that people can answer.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $name What the event is called.
     * @param int $starts_at Unix time in seconds.
     * @param Destination $to Phone number with country code, a username such as `@demo`, or the address of a group or channel.
     * @param bool|NotGiven $any_hour Send it at once, also outside the sending hours of this device. For a login code, for example.
     * @param bool|NotGiven $by_person A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone.
     * @param bool|NotGiven $canceled Set when it was called off, which `messages.call_off` does.
     * @param string|null|NotGiven $description More about the event.
     * @param int|null|NotGiven $disappearing_seconds The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay.
     * @param int|null|NotGiven $ends_at When the event ends, in Unix seconds.
     * @param bool|NotGiven $extra_guests Let people bring guests.
     * @param bool|NotGiven $forwarded Show the message as forwarded.
     * @param string|null|NotGiven $id Your own id for this message, made with `messages.new_id`. One is made up when you leave it out.
     * @param bool|NotGiven $important This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`.
     * @param string|null|NotGiven $join_link Where people join. A link of `calls.link` opens a WhatsApp call.
     * @param bool|NotGiven $mention_all Mention everyone in the group without listing them.
     * @param list<Address>|NotGiven $mentions People to mention. Write `@` and their number in the text where the name should appear.
     * @param mixed|NotGiven $metadata Your own data about this message. It comes back with the message and in its webhooks.
     * @param Place|null|NotGiven $place Where it is.
     * @param string|null|NotGiven $reply_to The id of the message this one answers.
     * @param int|null|NotGiven $send_at Unix time in seconds to send the message at. It is sent at once when left out.
     * @param int|null|NotGiven $typing_seconds Show "typing" for this many seconds first, or "recording" before a voice note. At most 60.
     * @param int|NotGiven $wait_seconds Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk.
     * @return Message
     */
    public function sendEvent(string $device, string $name, int $starts_at, string $to, bool|NotGiven $any_hour = NotGiven::Value, bool|NotGiven $by_person = NotGiven::Value, bool|NotGiven $canceled = NotGiven::Value, string|null|NotGiven $description = NotGiven::Value, int|null|NotGiven $disappearing_seconds = NotGiven::Value, int|null|NotGiven $ends_at = NotGiven::Value, bool|NotGiven $extra_guests = NotGiven::Value, bool|NotGiven $forwarded = NotGiven::Value, string|null|NotGiven $id = NotGiven::Value, bool|NotGiven $important = NotGiven::Value, string|null|NotGiven $join_link = NotGiven::Value, bool|NotGiven $mention_all = NotGiven::Value, array|NotGiven $mentions = NotGiven::Value, mixed $metadata = NotGiven::Value, array|null|NotGiven $place = NotGiven::Value, string|null|NotGiven $reply_to = NotGiven::Value, int|null|NotGiven $send_at = NotGiven::Value, int|null|NotGiven $typing_seconds = NotGiven::Value, int|NotGiven $wait_seconds = NotGiven::Value, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/messages/event', get_defined_vars());
    }

    /**
     * Send a form of several screens (a WhatsApp Flow) with a button that opens it. Only a number on the official API can.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $button The text on the button that opens the form.
     * @param string $flow The id of the flow, or its name.
     * @param string $text The words above the buttons, the cards or the list.
     * @param Destination $to Phone number with country code, a username such as `@demo`, or the address of a group or channel.
     * @param bool|NotGiven $any_hour Send it at once, also outside the sending hours of this device. For a login code, for example.
     * @param bool|NotGiven $by_person A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone.
     * @param mixed|NotGiven $data What the first screen gets to show.
     * @param int|null|NotGiven $disappearing_seconds The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay.
     * @param bool|NotGiven $draft Send a flow that is not published yet, to try it.
     * @param string|null|NotGiven $footer A small grey line at the end.
     * @param bool|NotGiven $forwarded Show the message as forwarded.
     * @param string|null|NotGiven $id Your own id for this message, made with `messages.new_id`. One is made up when you leave it out.
     * @param bool|NotGiven $important This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`.
     * @param bool|NotGiven $mention_all Mention everyone in the group without listing them.
     * @param list<Address>|NotGiven $mentions People to mention. Write `@` and their number in the text where the name should appear.
     * @param mixed|NotGiven $metadata Your own data about this message. It comes back with the message and in its webhooks.
     * @param string|null|NotGiven $reply_to The id of the message this one answers.
     * @param string|null|NotGiven $screen The first screen. Without it, the endpoint of the flow is asked.
     * @param int|null|NotGiven $send_at Unix time in seconds to send the message at. It is sent at once when left out.
     * @param string|null|NotGiven $title A bold line above the text.
     * @param string|null|NotGiven $token Your own word for this one form. It comes back with the answers.
     * @param int|null|NotGiven $typing_seconds Show "typing" for this many seconds first, or "recording" before a voice note. At most 60.
     * @param int|NotGiven $wait_seconds Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk.
     * @return Message
     */
    public function sendFlow(string $device, string $button, string $flow, string $text, string $to, bool|NotGiven $any_hour = NotGiven::Value, bool|NotGiven $by_person = NotGiven::Value, mixed $data = NotGiven::Value, int|null|NotGiven $disappearing_seconds = NotGiven::Value, bool|NotGiven $draft = NotGiven::Value, string|null|NotGiven $footer = NotGiven::Value, bool|NotGiven $forwarded = NotGiven::Value, string|null|NotGiven $id = NotGiven::Value, bool|NotGiven $important = NotGiven::Value, bool|NotGiven $mention_all = NotGiven::Value, array|NotGiven $mentions = NotGiven::Value, mixed $metadata = NotGiven::Value, string|null|NotGiven $reply_to = NotGiven::Value, string|null|NotGiven $screen = NotGiven::Value, int|null|NotGiven $send_at = NotGiven::Value, string|null|NotGiven $title = NotGiven::Value, string|null|NotGiven $token = NotGiven::Value, int|null|NotGiven $typing_seconds = NotGiven::Value, int|NotGiven $wait_seconds = NotGiven::Value, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/messages/flow', get_defined_vars());
    }

    /**
     * Send a short clip that plays in a loop without sound. GIF files are converted.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param Media $file
     * @param Destination $to Phone number with country code, a username such as `@demo`, or the address of a group or channel.
     * @param bool|NotGiven $any_hour Send it at once, also outside the sending hours of this device. For a login code, for example.
     * @param bool|NotGiven $by_person A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone.
     * @param string|null|NotGiven $caption The words under the file. The marks for bold and italic work here too.
     * @param int|null|NotGiven $disappearing_seconds The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay.
     * @param bool|NotGiven $forwarded Show the message as forwarded.
     * @param string|null|NotGiven $id Your own id for this message, made with `messages.new_id`. One is made up when you leave it out.
     * @param bool|NotGiven $important This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`.
     * @param bool|NotGiven $mention_all Mention everyone in the group without listing them.
     * @param list<Address>|NotGiven $mentions People to mention. Write `@` and their number in the text where the name should appear.
     * @param mixed|NotGiven $metadata Your own data about this message. It comes back with the message and in its webhooks.
     * @param string|null|NotGiven $reply_to The id of the message this one answers.
     * @param int|null|NotGiven $send_at Unix time in seconds to send the message at. It is sent at once when left out.
     * @param int|null|NotGiven $typing_seconds Show "typing" for this many seconds first, or "recording" before a voice note. At most 60.
     * @param int|NotGiven $wait_seconds Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk.
     * @return Message
     */
    public function sendGif(string $device, array|File $file, string $to, bool|NotGiven $any_hour = NotGiven::Value, bool|NotGiven $by_person = NotGiven::Value, string|null|NotGiven $caption = NotGiven::Value, int|null|NotGiven $disappearing_seconds = NotGiven::Value, bool|NotGiven $forwarded = NotGiven::Value, string|null|NotGiven $id = NotGiven::Value, bool|NotGiven $important = NotGiven::Value, bool|NotGiven $mention_all = NotGiven::Value, array|NotGiven $mentions = NotGiven::Value, mixed $metadata = NotGiven::Value, string|null|NotGiven $reply_to = NotGiven::Value, int|null|NotGiven $send_at = NotGiven::Value, int|null|NotGiven $typing_seconds = NotGiven::Value, int|NotGiven $wait_seconds = NotGiven::Value, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/messages/gif', get_defined_vars());
    }

    /**
     * Send a private invitation to a group.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $code The code at the end of the invite link, or the one a group operation returned for this person.
     * @param Address $group
     * @param string $name The name of the group, shown on the invitation.
     * @param Destination $to Phone number with country code, a username such as `@demo`, or the address of a group or channel.
     * @param bool|NotGiven $any_hour Send it at once, also outside the sending hours of this device. For a login code, for example.
     * @param bool|NotGiven $by_person A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone.
     * @param string|null|NotGiven $caption The words under the invitation.
     * @param int|null|NotGiven $disappearing_seconds The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay.
     * @param int|null|NotGiven $expires_at When the invitation ends, in Unix seconds.
     * @param bool|NotGiven $forwarded Show the message as forwarded.
     * @param string|null|NotGiven $id Your own id for this message, made with `messages.new_id`. One is made up when you leave it out.
     * @param bool|NotGiven $important This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`.
     * @param bool|NotGiven $mention_all Mention everyone in the group without listing them.
     * @param list<Address>|NotGiven $mentions People to mention. Write `@` and their number in the text where the name should appear.
     * @param mixed|NotGiven $metadata Your own data about this message. It comes back with the message and in its webhooks.
     * @param string|null|NotGiven $reply_to The id of the message this one answers.
     * @param int|null|NotGiven $send_at Unix time in seconds to send the message at. It is sent at once when left out.
     * @param int|null|NotGiven $typing_seconds Show "typing" for this many seconds first, or "recording" before a voice note. At most 60.
     * @param int|NotGiven $wait_seconds Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk.
     * @return Message
     */
    public function sendGroupInvite(string $device, string $code, string $group, string $name, string $to, bool|NotGiven $any_hour = NotGiven::Value, bool|NotGiven $by_person = NotGiven::Value, string|null|NotGiven $caption = NotGiven::Value, int|null|NotGiven $disappearing_seconds = NotGiven::Value, int|null|NotGiven $expires_at = NotGiven::Value, bool|NotGiven $forwarded = NotGiven::Value, string|null|NotGiven $id = NotGiven::Value, bool|NotGiven $important = NotGiven::Value, bool|NotGiven $mention_all = NotGiven::Value, array|NotGiven $mentions = NotGiven::Value, mixed $metadata = NotGiven::Value, string|null|NotGiven $reply_to = NotGiven::Value, int|null|NotGiven $send_at = NotGiven::Value, int|null|NotGiven $typing_seconds = NotGiven::Value, int|NotGiven $wait_seconds = NotGiven::Value, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/messages/group-invite', get_defined_vars());
    }

    /**
     * Send an image.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param Media $file
     * @param Destination $to Phone number with country code, a username such as `@demo`, or the address of a group or channel.
     * @param bool|NotGiven $any_hour Send it at once, also outside the sending hours of this device. For a login code, for example.
     * @param bool|NotGiven $by_person A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone.
     * @param string|null|NotGiven $caption The words under the file. The marks for bold and italic work here too.
     * @param bool|NotGiven $compress Shrink it to 1600 pixels first, like the phone app does.
     * @param int|null|NotGiven $disappearing_seconds The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay.
     * @param bool|NotGiven $forwarded Show the message as forwarded.
     * @param string|null|NotGiven $id Your own id for this message, made with `messages.new_id`. One is made up when you leave it out.
     * @param bool|NotGiven $important This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`.
     * @param bool|NotGiven $mention_all Mention everyone in the group without listing them.
     * @param list<Address>|NotGiven $mentions People to mention. Write `@` and their number in the text where the name should appear.
     * @param mixed|NotGiven $metadata Your own data about this message. It comes back with the message and in its webhooks.
     * @param string|null|NotGiven $reply_to The id of the message this one answers.
     * @param int|null|NotGiven $send_at Unix time in seconds to send the message at. It is sent at once when left out.
     * @param int|null|NotGiven $typing_seconds Show "typing" for this many seconds first, or "recording" before a voice note. At most 60.
     * @param bool|NotGiven $view_once It opens once and is gone.
     * @param int|NotGiven $wait_seconds Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk.
     * @return Message
     */
    public function sendImage(string $device, array|File $file, string $to, bool|NotGiven $any_hour = NotGiven::Value, bool|NotGiven $by_person = NotGiven::Value, string|null|NotGiven $caption = NotGiven::Value, bool|NotGiven $compress = NotGiven::Value, int|null|NotGiven $disappearing_seconds = NotGiven::Value, bool|NotGiven $forwarded = NotGiven::Value, string|null|NotGiven $id = NotGiven::Value, bool|NotGiven $important = NotGiven::Value, bool|NotGiven $mention_all = NotGiven::Value, array|NotGiven $mentions = NotGiven::Value, mixed $metadata = NotGiven::Value, string|null|NotGiven $reply_to = NotGiven::Value, int|null|NotGiven $send_at = NotGiven::Value, int|null|NotGiven $typing_seconds = NotGiven::Value, bool|NotGiven $view_once = NotGiven::Value, int|NotGiven $wait_seconds = NotGiven::Value, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/messages/image', get_defined_vars());
    }

    /**
     * Send an invoice: an image or a PDF with a note, which phones show as a payment.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param Media $file
     * @param Destination $to Phone number with country code, a username such as `@demo`, or the address of a group or channel.
     * @param bool|NotGiven $any_hour Send it at once, also outside the sending hours of this device. For a login code, for example.
     * @param bool|NotGiven $by_person A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone.
     * @param int|null|NotGiven $disappearing_seconds The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay.
     * @param bool|NotGiven $forwarded Show the message as forwarded.
     * @param string|null|NotGiven $id Your own id for this message, made with `messages.new_id`. One is made up when you leave it out.
     * @param bool|NotGiven $important This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`.
     * @param bool|NotGiven $mention_all Mention everyone in the group without listing them.
     * @param list<Address>|NotGiven $mentions People to mention. Write `@` and their number in the text where the name should appear.
     * @param mixed|NotGiven $metadata Your own data about this message. It comes back with the message and in its webhooks.
     * @param string|null|NotGiven $note A line that goes with it.
     * @param string|null|NotGiven $reply_to The id of the message this one answers.
     * @param int|null|NotGiven $send_at Unix time in seconds to send the message at. It is sent at once when left out.
     * @param string|null|NotGiven $token Your own number of the invoice.
     * @param int|null|NotGiven $typing_seconds Show "typing" for this many seconds first, or "recording" before a voice note. At most 60.
     * @param int|NotGiven $wait_seconds Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk.
     * @return Message
     */
    public function sendInvoice(string $device, array|File $file, string $to, bool|NotGiven $any_hour = NotGiven::Value, bool|NotGiven $by_person = NotGiven::Value, int|null|NotGiven $disappearing_seconds = NotGiven::Value, bool|NotGiven $forwarded = NotGiven::Value, string|null|NotGiven $id = NotGiven::Value, bool|NotGiven $important = NotGiven::Value, bool|NotGiven $mention_all = NotGiven::Value, array|NotGiven $mentions = NotGiven::Value, mixed $metadata = NotGiven::Value, string|null|NotGiven $note = NotGiven::Value, string|null|NotGiven $reply_to = NotGiven::Value, int|null|NotGiven $send_at = NotGiven::Value, string|null|NotGiven $token = NotGiven::Value, int|null|NotGiven $typing_seconds = NotGiven::Value, int|NotGiven $wait_seconds = NotGiven::Value, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/messages/invoice', get_defined_vars());
    }

    /**
     * Send a link with a preview. What you leave out is read from the page.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param Destination $to Phone number with country code, a username such as `@demo`, or the address of a group or channel.
     * @param string $url The address, with `https://`.
     * @param bool|NotGiven $any_hour Send it at once, also outside the sending hours of this device. For a login code, for example.
     * @param bool|NotGiven $by_person A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone.
     * @param string|null|NotGiven $description The line under the title of the preview.
     * @param int|null|NotGiven $disappearing_seconds The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay.
     * @param bool|NotGiven $forwarded Show the message as forwarded.
     * @param string|null|NotGiven $id Your own id for this message, made with `messages.new_id`. One is made up when you leave it out.
     * @param bool|NotGiven $important This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`.
     * @param bool|NotGiven $mention_all Mention everyone in the group without listing them.
     * @param list<Address>|NotGiven $mentions People to mention. Write `@` and their number in the text where the name should appear.
     * @param mixed|NotGiven $metadata Your own data about this message. It comes back with the message and in its webhooks.
     * @param Media|null|NotGiven $picture
     * @param string|null|NotGiven $reply_to The id of the message this one answers.
     * @param int|null|NotGiven $send_at Unix time in seconds to send the message at. It is sent at once when left out.
     * @param string|null|NotGiven $text Text above the link.
     * @param string|null|NotGiven $title The title of the preview. Without it the page is asked for one.
     * @param int|null|NotGiven $typing_seconds Show "typing" for this many seconds first, or "recording" before a voice note. At most 60.
     * @param int|NotGiven $wait_seconds Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk.
     * @return Message
     */
    public function sendLink(string $device, string $to, string $url, bool|NotGiven $any_hour = NotGiven::Value, bool|NotGiven $by_person = NotGiven::Value, string|null|NotGiven $description = NotGiven::Value, int|null|NotGiven $disappearing_seconds = NotGiven::Value, bool|NotGiven $forwarded = NotGiven::Value, string|null|NotGiven $id = NotGiven::Value, bool|NotGiven $important = NotGiven::Value, bool|NotGiven $mention_all = NotGiven::Value, array|NotGiven $mentions = NotGiven::Value, mixed $metadata = NotGiven::Value, array|File|null|NotGiven $picture = NotGiven::Value, string|null|NotGiven $reply_to = NotGiven::Value, int|null|NotGiven $send_at = NotGiven::Value, string|null|NotGiven $text = NotGiven::Value, string|null|NotGiven $title = NotGiven::Value, int|null|NotGiven $typing_seconds = NotGiven::Value, int|NotGiven $wait_seconds = NotGiven::Value, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/messages/link', get_defined_vars());
    }

    /**
     * Send a list that opens with a button.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $button The text on the button that opens the list.
     * @param list<ListSection> $sections 1 to 10 parts of the list, with 10 rows in all.
     * @param string $text The words above the buttons, the cards or the list.
     * @param Destination $to Phone number with country code, a username such as `@demo`, or the address of a group or channel.
     * @param bool|NotGiven $any_hour Send it at once, also outside the sending hours of this device. For a login code, for example.
     * @param bool|NotGiven $by_person A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone.
     * @param int|null|NotGiven $disappearing_seconds The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay.
     * @param string|null|NotGiven $footer A small grey line at the end.
     * @param bool|NotGiven $forwarded Show the message as forwarded.
     * @param string|null|NotGiven $id Your own id for this message, made with `messages.new_id`. One is made up when you leave it out.
     * @param bool|NotGiven $important This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`.
     * @param bool|NotGiven $mention_all Mention everyone in the group without listing them.
     * @param list<Address>|NotGiven $mentions People to mention. Write `@` and their number in the text where the name should appear.
     * @param mixed|NotGiven $metadata Your own data about this message. It comes back with the message and in its webhooks.
     * @param string|null|NotGiven $reply_to The id of the message this one answers.
     * @param int|null|NotGiven $send_at Unix time in seconds to send the message at. It is sent at once when left out.
     * @param string|null|NotGiven $title A bold line above the text.
     * @param int|null|NotGiven $typing_seconds Show "typing" for this many seconds first, or "recording" before a voice note. At most 60.
     * @param int|NotGiven $wait_seconds Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk.
     * @return Message
     */
    public function sendList(string $device, string $button, array $sections, string $text, string $to, bool|NotGiven $any_hour = NotGiven::Value, bool|NotGiven $by_person = NotGiven::Value, int|null|NotGiven $disappearing_seconds = NotGiven::Value, string|null|NotGiven $footer = NotGiven::Value, bool|NotGiven $forwarded = NotGiven::Value, string|null|NotGiven $id = NotGiven::Value, bool|NotGiven $important = NotGiven::Value, bool|NotGiven $mention_all = NotGiven::Value, array|NotGiven $mentions = NotGiven::Value, mixed $metadata = NotGiven::Value, string|null|NotGiven $reply_to = NotGiven::Value, int|null|NotGiven $send_at = NotGiven::Value, string|null|NotGiven $title = NotGiven::Value, int|null|NotGiven $typing_seconds = NotGiven::Value, int|NotGiven $wait_seconds = NotGiven::Value, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/messages/list', get_defined_vars());
    }

    /**
     * Send a live location.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param float $latitude Degrees north, below zero for south.
     * @param float $longitude Degrees east, below zero for west.
     * @param Destination $to Phone number with country code, a username such as `@demo`, or the address of a group or channel.
     * @param int|null|NotGiven $accuracy_meters How exact the place is.
     * @param bool|NotGiven $any_hour Send it at once, also outside the sending hours of this device. For a login code, for example.
     * @param bool|NotGiven $by_person A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone.
     * @param string|null|NotGiven $caption The words under the map.
     * @param int|null|NotGiven $disappearing_seconds The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay.
     * @param bool|NotGiven $forwarded Show the message as forwarded.
     * @param int|null|NotGiven $heading Direction in degrees from north.
     * @param string|null|NotGiven $id Your own id for this message, made with `messages.new_id`. One is made up when you leave it out.
     * @param bool|NotGiven $important This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`.
     * @param bool|NotGiven $mention_all Mention everyone in the group without listing them.
     * @param list<Address>|NotGiven $mentions People to mention. Write `@` and their number in the text where the name should appear.
     * @param mixed|NotGiven $metadata Your own data about this message. It comes back with the message and in its webhooks.
     * @param Media|null|NotGiven $picture Shown on the message in place of the map.
     * @param string|null|NotGiven $reply_to The id of the message this one answers.
     * @param int|null|NotGiven $send_at Unix time in seconds to send the message at. It is sent at once when left out.
     * @param int|NotGiven $sequence Counts up with every update of the same live location.
     * @param float|null|NotGiven $speed Meters per second.
     * @param int|null|NotGiven $typing_seconds Show "typing" for this many seconds first, or "recording" before a voice note. At most 60.
     * @param int|NotGiven $wait_seconds Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk.
     * @return Message
     */
    public function sendLiveLocation(string $device, float $latitude, float $longitude, string $to, int|null|NotGiven $accuracy_meters = NotGiven::Value, bool|NotGiven $any_hour = NotGiven::Value, bool|NotGiven $by_person = NotGiven::Value, string|null|NotGiven $caption = NotGiven::Value, int|null|NotGiven $disappearing_seconds = NotGiven::Value, bool|NotGiven $forwarded = NotGiven::Value, int|null|NotGiven $heading = NotGiven::Value, string|null|NotGiven $id = NotGiven::Value, bool|NotGiven $important = NotGiven::Value, bool|NotGiven $mention_all = NotGiven::Value, array|NotGiven $mentions = NotGiven::Value, mixed $metadata = NotGiven::Value, array|File|null|NotGiven $picture = NotGiven::Value, string|null|NotGiven $reply_to = NotGiven::Value, int|null|NotGiven $send_at = NotGiven::Value, int|NotGiven $sequence = NotGiven::Value, float|null|NotGiven $speed = NotGiven::Value, int|null|NotGiven $typing_seconds = NotGiven::Value, int|NotGiven $wait_seconds = NotGiven::Value, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/messages/live-location', get_defined_vars());
    }

    /**
     * Send a place on the map.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param float $latitude Degrees north, below zero for south.
     * @param float $longitude Degrees east, below zero for west.
     * @param Destination $to Phone number with country code, a username such as `@demo`, or the address of a group or channel.
     * @param string|null|NotGiven $address The street and town, shown under the name of the place.
     * @param bool|NotGiven $any_hour Send it at once, also outside the sending hours of this device. For a login code, for example.
     * @param bool|NotGiven $by_person A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone.
     * @param int|null|NotGiven $disappearing_seconds The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay.
     * @param bool|NotGiven $forwarded Show the message as forwarded.
     * @param string|null|NotGiven $id Your own id for this message, made with `messages.new_id`. One is made up when you leave it out.
     * @param bool|NotGiven $important This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`.
     * @param bool|NotGiven $mention_all Mention everyone in the group without listing them.
     * @param list<Address>|NotGiven $mentions People to mention. Write `@` and their number in the text where the name should appear.
     * @param mixed|NotGiven $metadata Your own data about this message. It comes back with the message and in its webhooks.
     * @param string|null|NotGiven $name The name of the place, shown above its address.
     * @param Media|null|NotGiven $picture Shown on the message in place of the map.
     * @param string|null|NotGiven $reply_to The id of the message this one answers.
     * @param int|null|NotGiven $send_at Unix time in seconds to send the message at. It is sent at once when left out.
     * @param int|null|NotGiven $typing_seconds Show "typing" for this many seconds first, or "recording" before a voice note. At most 60.
     * @param string|null|NotGiven $url A page about the place.
     * @param int|NotGiven $wait_seconds Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk.
     * @return Message
     */
    public function sendLocation(string $device, float $latitude, float $longitude, string $to, string|null|NotGiven $address = NotGiven::Value, bool|NotGiven $any_hour = NotGiven::Value, bool|NotGiven $by_person = NotGiven::Value, int|null|NotGiven $disappearing_seconds = NotGiven::Value, bool|NotGiven $forwarded = NotGiven::Value, string|null|NotGiven $id = NotGiven::Value, bool|NotGiven $important = NotGiven::Value, bool|NotGiven $mention_all = NotGiven::Value, array|NotGiven $mentions = NotGiven::Value, mixed $metadata = NotGiven::Value, string|null|NotGiven $name = NotGiven::Value, array|File|null|NotGiven $picture = NotGiven::Value, string|null|NotGiven $reply_to = NotGiven::Value, int|null|NotGiven $send_at = NotGiven::Value, int|null|NotGiven $typing_seconds = NotGiven::Value, string|null|NotGiven $url = NotGiven::Value, int|NotGiven $wait_seconds = NotGiven::Value, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/messages/location', get_defined_vars());
    }

    /**
     * Send an order that was put together in a catalog. `business.order` reads its products with `order` and `token`.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $order The id of the order.
     * @param Destination $to Phone number with country code, a username such as `@demo`, or the address of a group or channel.
     * @param string $token Opens the order. WhatsApp makes it together with the id.
     * @param bool|NotGiven $any_hour Send it at once, also outside the sending hours of this device. For a login code, for example.
     * @param bool|NotGiven $by_person A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone.
     * @param string|null|NotGiven $currency Three letters, such as `USD` or `EUR`.
     * @param int|null|NotGiven $disappearing_seconds The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay.
     * @param bool|NotGiven $forwarded Show the message as forwarded.
     * @param string|null|NotGiven $id Your own id for this message, made with `messages.new_id`. One is made up when you leave it out.
     * @param bool|NotGiven $important This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`.
     * @param int|null|NotGiven $items How many products.
     * @param bool|NotGiven $mention_all Mention everyone in the group without listing them.
     * @param list<Address>|NotGiven $mentions People to mention. Write `@` and their number in the text where the name should appear.
     * @param mixed|NotGiven $metadata Your own data about this message. It comes back with the message and in its webhooks.
     * @param string|null|NotGiven $reply_to The id of the message this one answers.
     * @param string|null|NotGiven $seller The business that sells them.
     * @param int|null|NotGiven $send_at Unix time in seconds to send the message at. It is sent at once when left out.
     * @param string|null|NotGiven $text The words above the buttons, the cards or the list.
     * @param string|null|NotGiven $title A bold line above the text.
     * @param int|null|NotGiven $total_1000 The total times 1000.
     * @param int|null|NotGiven $typing_seconds Show "typing" for this many seconds first, or "recording" before a voice note. At most 60.
     * @param int|NotGiven $wait_seconds Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk.
     * @return Message
     */
    public function sendOrder(string $device, string $order, string $to, string $token, bool|NotGiven $any_hour = NotGiven::Value, bool|NotGiven $by_person = NotGiven::Value, string|null|NotGiven $currency = NotGiven::Value, int|null|NotGiven $disappearing_seconds = NotGiven::Value, bool|NotGiven $forwarded = NotGiven::Value, string|null|NotGiven $id = NotGiven::Value, bool|NotGiven $important = NotGiven::Value, int|null|NotGiven $items = NotGiven::Value, bool|NotGiven $mention_all = NotGiven::Value, array|NotGiven $mentions = NotGiven::Value, mixed $metadata = NotGiven::Value, string|null|NotGiven $reply_to = NotGiven::Value, string|null|NotGiven $seller = NotGiven::Value, int|null|NotGiven $send_at = NotGiven::Value, string|null|NotGiven $text = NotGiven::Value, string|null|NotGiven $title = NotGiven::Value, int|null|NotGiven $total_1000 = NotGiven::Value, int|null|NotGiven $typing_seconds = NotGiven::Value, int|NotGiven $wait_seconds = NotGiven::Value, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/messages/order', get_defined_vars());
    }

    /**
     * Tell how far an order is that you sent a bill for.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $reference The `reference` of the bill.
     * @param OrderStep $status
     * @param string $text The words above the buttons, the cards or the list.
     * @param Destination $to Phone number with country code, a username such as `@demo`, or the address of a group or channel.
     * @param bool|NotGiven $any_hour Send it at once, also outside the sending hours of this device. For a login code, for example.
     * @param bool|NotGiven $by_person A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone.
     * @param int|null|NotGiven $disappearing_seconds The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay.
     * @param string|null|NotGiven $footer A small grey line at the end.
     * @param bool|NotGiven $forwarded Show the message as forwarded.
     * @param string|null|NotGiven $id Your own id for this message, made with `messages.new_id`. One is made up when you leave it out.
     * @param bool|NotGiven $important This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`.
     * @param bool|NotGiven $mention_all Mention everyone in the group without listing them.
     * @param list<Address>|NotGiven $mentions People to mention. Write `@` and their number in the text where the name should appear.
     * @param mixed|NotGiven $metadata Your own data about this message. It comes back with the message and in its webhooks.
     * @param string|null|NotGiven $note Why, such as the reason it was cancelled.
     * @param string|null|NotGiven $reply_to The id of the message this one answers.
     * @param int|null|NotGiven $send_at Unix time in seconds to send the message at. It is sent at once when left out.
     * @param int|null|NotGiven $typing_seconds Show "typing" for this many seconds first, or "recording" before a voice note. At most 60.
     * @param int|NotGiven $wait_seconds Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk.
     * @return Message
     */
    public function sendOrderStatus(string $device, string $reference, string $status, string $text, string $to, bool|NotGiven $any_hour = NotGiven::Value, bool|NotGiven $by_person = NotGiven::Value, int|null|NotGiven $disappearing_seconds = NotGiven::Value, string|null|NotGiven $footer = NotGiven::Value, bool|NotGiven $forwarded = NotGiven::Value, string|null|NotGiven $id = NotGiven::Value, bool|NotGiven $important = NotGiven::Value, bool|NotGiven $mention_all = NotGiven::Value, array|NotGiven $mentions = NotGiven::Value, mixed $metadata = NotGiven::Value, string|null|NotGiven $note = NotGiven::Value, string|null|NotGiven $reply_to = NotGiven::Value, int|null|NotGiven $send_at = NotGiven::Value, int|null|NotGiven $typing_seconds = NotGiven::Value, int|NotGiven $wait_seconds = NotGiven::Value, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/messages/order-status', get_defined_vars());
    }

    /**
     * Send a poll.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param list<string> $options 2 to 12 answers.
     * @param string $question What you ask.
     * @param Destination $to Phone number with country code, a username such as `@demo`, or the address of a group or channel.
     * @param bool|NotGiven $any_hour Send it at once, also outside the sending hours of this device. For a login code, for example.
     * @param bool|NotGiven $by_person A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone.
     * @param int|NotGiven $choices How many answers one person may pick. One when left out.
     * @param int|null|NotGiven $disappearing_seconds The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay.
     * @param int|null|NotGiven $ends_at When the voting ends, in seconds since 1970. A vote after it does not count.
     * @param bool|NotGiven $forwarded Show the message as forwarded.
     * @param bool|NotGiven $hidden_voters The people in the chat do not see who voted for what. You still do.
     * @param string|null|NotGiven $id Your own id for this message, made with `messages.new_id`. One is made up when you leave it out.
     * @param bool|NotGiven $important This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`.
     * @param bool|NotGiven $mention_all Mention everyone in the group without listing them.
     * @param list<Address>|NotGiven $mentions People to mention. Write `@` and their number in the text where the name should appear.
     * @param mixed|NotGiven $metadata Your own data about this message. It comes back with the message and in its webhooks.
     * @param string|null|NotGiven $reply_to The id of the message this one answers.
     * @param int|null|NotGiven $send_at Unix time in seconds to send the message at. It is sent at once when left out.
     * @param int|null|NotGiven $typing_seconds Show "typing" for this many seconds first, or "recording" before a voice note. At most 60.
     * @param int|NotGiven $wait_seconds Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk.
     * @return Message
     */
    public function sendPoll(string $device, array $options, string $question, string $to, bool|NotGiven $any_hour = NotGiven::Value, bool|NotGiven $by_person = NotGiven::Value, int|NotGiven $choices = NotGiven::Value, int|null|NotGiven $disappearing_seconds = NotGiven::Value, int|null|NotGiven $ends_at = NotGiven::Value, bool|NotGiven $forwarded = NotGiven::Value, bool|NotGiven $hidden_voters = NotGiven::Value, string|null|NotGiven $id = NotGiven::Value, bool|NotGiven $important = NotGiven::Value, bool|NotGiven $mention_all = NotGiven::Value, array|NotGiven $mentions = NotGiven::Value, mixed $metadata = NotGiven::Value, string|null|NotGiven $reply_to = NotGiven::Value, int|null|NotGiven $send_at = NotGiven::Value, int|null|NotGiven $typing_seconds = NotGiven::Value, int|NotGiven $wait_seconds = NotGiven::Value, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/messages/poll', get_defined_vars());
    }

    /**
     * Send a product of a WhatsApp catalog.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param Address $owner The business that owns the catalog.
     * @param string $product_id The id of the product in your catalog.
     * @param string $title The name of the product.
     * @param Destination $to Phone number with country code, a username such as `@demo`, or the address of a group or channel.
     * @param bool|NotGiven $any_hour Send it at once, also outside the sending hours of this device. For a login code, for example.
     * @param bool|NotGiven $by_person A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone.
     * @param string|null|NotGiven $currency Three letters, such as `USD`.
     * @param string|null|NotGiven $description The words under the name of the product.
     * @param int|null|NotGiven $disappearing_seconds The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay.
     * @param Media|null|NotGiven $file
     * @param string|null|NotGiven $footer A small grey line at the end.
     * @param bool|NotGiven $forwarded Show the message as forwarded.
     * @param string|null|NotGiven $id Your own id for this message, made with `messages.new_id`. One is made up when you leave it out.
     * @param bool|NotGiven $important This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`.
     * @param bool|NotGiven $mention_all Mention everyone in the group without listing them.
     * @param list<Address>|NotGiven $mentions People to mention. Write `@` and their number in the text where the name should appear.
     * @param mixed|NotGiven $metadata Your own data about this message. It comes back with the message and in its webhooks.
     * @param float|null|NotGiven $price The price in the currency, such as `125000` or `9.95`.
     * @param string|null|NotGiven $reply_to The id of the message this one answers.
     * @param float|null|NotGiven $sale_price Lower than the price, which is then shown crossed out.
     * @param int|null|NotGiven $send_at Unix time in seconds to send the message at. It is sent at once when left out.
     * @param string|null|NotGiven $text The words under the product.
     * @param int|null|NotGiven $typing_seconds Show "typing" for this many seconds first, or "recording" before a voice note. At most 60.
     * @param string|null|NotGiven $url A page about the product.
     * @param int|NotGiven $wait_seconds Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk.
     * @return Message
     */
    public function sendProduct(string $device, string $owner, string $product_id, string $title, string $to, bool|NotGiven $any_hour = NotGiven::Value, bool|NotGiven $by_person = NotGiven::Value, string|null|NotGiven $currency = NotGiven::Value, string|null|NotGiven $description = NotGiven::Value, int|null|NotGiven $disappearing_seconds = NotGiven::Value, array|File|null|NotGiven $file = NotGiven::Value, string|null|NotGiven $footer = NotGiven::Value, bool|NotGiven $forwarded = NotGiven::Value, string|null|NotGiven $id = NotGiven::Value, bool|NotGiven $important = NotGiven::Value, bool|NotGiven $mention_all = NotGiven::Value, array|NotGiven $mentions = NotGiven::Value, mixed $metadata = NotGiven::Value, float|null|NotGiven $price = NotGiven::Value, string|null|NotGiven $reply_to = NotGiven::Value, float|null|NotGiven $sale_price = NotGiven::Value, int|null|NotGiven $send_at = NotGiven::Value, string|null|NotGiven $text = NotGiven::Value, int|null|NotGiven $typing_seconds = NotGiven::Value, string|null|NotGiven $url = NotGiven::Value, int|NotGiven $wait_seconds = NotGiven::Value, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/messages/product', get_defined_vars());
    }

    /**
     * Send several products of a WhatsApp catalog in one message.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $button The text on the button that opens the list.
     * @param Address $owner The business that owns the catalog.
     * @param list<ProductGroup> $sections At most 30 products in all. The picture of the first one is on the message.
     * @param string $text The words above the buttons, the cards or the list.
     * @param Destination $to Phone number with country code, a username such as `@demo`, or the address of a group or channel.
     * @param bool|NotGiven $any_hour Send it at once, also outside the sending hours of this device. For a login code, for example.
     * @param bool|NotGiven $by_person A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone.
     * @param int|null|NotGiven $disappearing_seconds The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay.
     * @param string|null|NotGiven $footer A small grey line at the end.
     * @param bool|NotGiven $forwarded Show the message as forwarded.
     * @param string|null|NotGiven $id Your own id for this message, made with `messages.new_id`. One is made up when you leave it out.
     * @param bool|NotGiven $important This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`.
     * @param bool|NotGiven $mention_all Mention everyone in the group without listing them.
     * @param list<Address>|NotGiven $mentions People to mention. Write `@` and their number in the text where the name should appear.
     * @param mixed|NotGiven $metadata Your own data about this message. It comes back with the message and in its webhooks.
     * @param string|null|NotGiven $reply_to The id of the message this one answers.
     * @param int|null|NotGiven $send_at Unix time in seconds to send the message at. It is sent at once when left out.
     * @param string|null|NotGiven $title A bold line above the text.
     * @param int|null|NotGiven $typing_seconds Show "typing" for this many seconds first, or "recording" before a voice note. At most 60.
     * @param int|NotGiven $wait_seconds Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk.
     * @return Message
     */
    public function sendProducts(string $device, string $button, string $owner, array $sections, string $text, string $to, bool|NotGiven $any_hour = NotGiven::Value, bool|NotGiven $by_person = NotGiven::Value, int|null|NotGiven $disappearing_seconds = NotGiven::Value, string|null|NotGiven $footer = NotGiven::Value, bool|NotGiven $forwarded = NotGiven::Value, string|null|NotGiven $id = NotGiven::Value, bool|NotGiven $important = NotGiven::Value, bool|NotGiven $mention_all = NotGiven::Value, array|NotGiven $mentions = NotGiven::Value, mixed $metadata = NotGiven::Value, string|null|NotGiven $reply_to = NotGiven::Value, int|null|NotGiven $send_at = NotGiven::Value, string|null|NotGiven $title = NotGiven::Value, int|null|NotGiven $typing_seconds = NotGiven::Value, int|NotGiven $wait_seconds = NotGiven::Value, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/messages/products', get_defined_vars());
    }

    /**
     * Send a quiz: a poll with one right answer.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $correct The right answer, written exactly like in `options`.
     * @param list<string> $options The answers people choose from, 2 to 12.
     * @param string $question What you ask.
     * @param Destination $to Phone number with country code, a username such as `@demo`, or the address of a group or channel.
     * @param bool|NotGiven $any_hour Send it at once, also outside the sending hours of this device. For a login code, for example.
     * @param bool|NotGiven $by_person A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone.
     * @param int|null|NotGiven $disappearing_seconds The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay.
     * @param bool|NotGiven $forwarded Show the message as forwarded.
     * @param string|null|NotGiven $id Your own id for this message, made with `messages.new_id`. One is made up when you leave it out.
     * @param bool|NotGiven $important This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`.
     * @param bool|NotGiven $mention_all Mention everyone in the group without listing them.
     * @param list<Address>|NotGiven $mentions People to mention. Write `@` and their number in the text where the name should appear.
     * @param mixed|NotGiven $metadata Your own data about this message. It comes back with the message and in its webhooks.
     * @param string|null|NotGiven $reply_to The id of the message this one answers.
     * @param int|null|NotGiven $send_at Unix time in seconds to send the message at. It is sent at once when left out.
     * @param int|null|NotGiven $typing_seconds Show "typing" for this many seconds first, or "recording" before a voice note. At most 60.
     * @param int|NotGiven $wait_seconds Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk.
     * @return Message
     */
    public function sendQuiz(string $device, string $correct, array $options, string $question, string $to, bool|NotGiven $any_hour = NotGiven::Value, bool|NotGiven $by_person = NotGiven::Value, int|null|NotGiven $disappearing_seconds = NotGiven::Value, bool|NotGiven $forwarded = NotGiven::Value, string|null|NotGiven $id = NotGiven::Value, bool|NotGiven $important = NotGiven::Value, bool|NotGiven $mention_all = NotGiven::Value, array|NotGiven $mentions = NotGiven::Value, mixed $metadata = NotGiven::Value, string|null|NotGiven $reply_to = NotGiven::Value, int|null|NotGiven $send_at = NotGiven::Value, int|null|NotGiven $typing_seconds = NotGiven::Value, int|NotGiven $wait_seconds = NotGiven::Value, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/messages/quiz', get_defined_vars());
    }

    /**
     * Send anything WhatsApp can carry, written in the form of WhatsApp's own protocol. `messages.raw` shows the form of a message you have.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param mixed $message Such as `{"extendedTextMessage": {"text": "Hello"}}`. Bytes are base64. It goes out as it is, without mentions or an answer added.
     * @param Destination $to Phone number with country code, a username such as `@demo`, or the address of a group or channel.
     * @param bool|NotGiven $any_hour Send it at once, also outside the sending hours of this device. For a login code, for example.
     * @param bool|NotGiven $by_person A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone.
     * @param int|null|NotGiven $disappearing_seconds The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay.
     * @param bool|NotGiven $forwarded Show the message as forwarded.
     * @param string|null|NotGiven $id Your own id for this message, made with `messages.new_id`. One is made up when you leave it out.
     * @param bool|NotGiven $important This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`.
     * @param bool|NotGiven $mention_all Mention everyone in the group without listing them.
     * @param list<Address>|NotGiven $mentions People to mention. Write `@` and their number in the text where the name should appear.
     * @param mixed|NotGiven $metadata Your own data about this message. It comes back with the message and in its webhooks.
     * @param string|null|NotGiven $reply_to The id of the message this one answers.
     * @param int|null|NotGiven $send_at Unix time in seconds to send the message at. It is sent at once when left out.
     * @param int|null|NotGiven $typing_seconds Show "typing" for this many seconds first, or "recording" before a voice note. At most 60.
     * @param int|NotGiven $wait_seconds Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk.
     * @return Message
     */
    public function sendRaw(string $device, mixed $message, string $to, bool|NotGiven $any_hour = NotGiven::Value, bool|NotGiven $by_person = NotGiven::Value, int|null|NotGiven $disappearing_seconds = NotGiven::Value, bool|NotGiven $forwarded = NotGiven::Value, string|null|NotGiven $id = NotGiven::Value, bool|NotGiven $important = NotGiven::Value, bool|NotGiven $mention_all = NotGiven::Value, array|NotGiven $mentions = NotGiven::Value, mixed $metadata = NotGiven::Value, string|null|NotGiven $reply_to = NotGiven::Value, int|null|NotGiven $send_at = NotGiven::Value, int|null|NotGiven $typing_seconds = NotGiven::Value, int|NotGiven $wait_seconds = NotGiven::Value, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/messages/raw', get_defined_vars());
    }

    /**
     * Send a sticker. Images, GIFs and short videos are converted.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param Media $file
     * @param Destination $to Phone number with country code, a username such as `@demo`, or the address of a group or channel.
     * @param bool|NotGiven $any_hour Send it at once, also outside the sending hours of this device. For a login code, for example.
     * @param bool|NotGiven $by_person A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone.
     * @param int|null|NotGiven $disappearing_seconds The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay.
     * @param bool|NotGiven $forwarded Show the message as forwarded.
     * @param string|null|NotGiven $id Your own id for this message, made with `messages.new_id`. One is made up when you leave it out.
     * @param bool|NotGiven $important This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`.
     * @param bool|NotGiven $mention_all Mention everyone in the group without listing them.
     * @param list<Address>|NotGiven $mentions People to mention. Write `@` and their number in the text where the name should appear.
     * @param mixed|NotGiven $metadata Your own data about this message. It comes back with the message and in its webhooks.
     * @param string|null|NotGiven $reply_to The id of the message this one answers.
     * @param int|null|NotGiven $send_at Unix time in seconds to send the message at. It is sent at once when left out.
     * @param int|null|NotGiven $typing_seconds Show "typing" for this many seconds first, or "recording" before a voice note. At most 60.
     * @param int|NotGiven $wait_seconds Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk.
     * @return Message
     */
    public function sendSticker(string $device, array|File $file, string $to, bool|NotGiven $any_hour = NotGiven::Value, bool|NotGiven $by_person = NotGiven::Value, int|null|NotGiven $disappearing_seconds = NotGiven::Value, bool|NotGiven $forwarded = NotGiven::Value, string|null|NotGiven $id = NotGiven::Value, bool|NotGiven $important = NotGiven::Value, bool|NotGiven $mention_all = NotGiven::Value, array|NotGiven $mentions = NotGiven::Value, mixed $metadata = NotGiven::Value, string|null|NotGiven $reply_to = NotGiven::Value, int|null|NotGiven $send_at = NotGiven::Value, int|null|NotGiven $typing_seconds = NotGiven::Value, int|NotGiven $wait_seconds = NotGiven::Value, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/messages/sticker', get_defined_vars());
    }

    /**
     * Send a template that Meta approved, the only way to write first with a number on the official API. `cloud.templates` lists them.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $language The language of the template as Meta writes it, such as `id` or `en_US`.
     * @param string $name The name of the template, from `cloud.templates`.
     * @param Destination $to Phone number with country code, a username such as `@demo`, or the address of a group or channel.
     * @param bool|NotGiven $any_hour Send it at once, also outside the sending hours of this device. For a login code, for example.
     * @param bool|NotGiven $by_person A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone.
     * @param list<mixed>|NotGiven $components What fills the blanks, in Meta's own form: `[{"type": "body", "parameters": [{"type": "text", "text": "Ben"}]}]`.
     * @param int|null|NotGiven $disappearing_seconds The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay.
     * @param bool|NotGiven $forwarded Show the message as forwarded.
     * @param string|null|NotGiven $id Your own id for this message, made with `messages.new_id`. One is made up when you leave it out.
     * @param bool|NotGiven $important This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`.
     * @param bool|NotGiven $mention_all Mention everyone in the group without listing them.
     * @param list<Address>|NotGiven $mentions People to mention. Write `@` and their number in the text where the name should appear.
     * @param mixed|NotGiven $metadata Your own data about this message. It comes back with the message and in its webhooks.
     * @param string|null|NotGiven $reply_to The id of the message this one answers.
     * @param int|null|NotGiven $send_at Unix time in seconds to send the message at. It is sent at once when left out.
     * @param int|null|NotGiven $typing_seconds Show "typing" for this many seconds first, or "recording" before a voice note. At most 60.
     * @param int|NotGiven $wait_seconds Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk.
     * @return Message
     */
    public function sendTemplate(string $device, string $language, string $name, string $to, bool|NotGiven $any_hour = NotGiven::Value, bool|NotGiven $by_person = NotGiven::Value, array|NotGiven $components = NotGiven::Value, int|null|NotGiven $disappearing_seconds = NotGiven::Value, bool|NotGiven $forwarded = NotGiven::Value, string|null|NotGiven $id = NotGiven::Value, bool|NotGiven $important = NotGiven::Value, bool|NotGiven $mention_all = NotGiven::Value, array|NotGiven $mentions = NotGiven::Value, mixed $metadata = NotGiven::Value, string|null|NotGiven $reply_to = NotGiven::Value, int|null|NotGiven $send_at = NotGiven::Value, int|null|NotGiven $typing_seconds = NotGiven::Value, int|NotGiven $wait_seconds = NotGiven::Value, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/messages/template', get_defined_vars());
    }

    /**
     * Send a text message to a person, group or channel.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $text The words. `*bold*`, `_italic_`, `~struck~` and `` `code` `` work as in the app.
     * @param Destination $to Phone number with country code, a username such as `@demo`, or the address of a group or channel.
     * @param bool|NotGiven $any_hour Send it at once, also outside the sending hours of this device. For a login code, for example.
     * @param bool|NotGiven $by_person A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone.
     * @param int|null|NotGiven $disappearing_seconds The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay.
     * @param bool|NotGiven $forwarded Show the message as forwarded.
     * @param string|null|NotGiven $id Your own id for this message, made with `messages.new_id`. One is made up when you leave it out.
     * @param bool|NotGiven $important This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`.
     * @param bool|NotGiven $link_preview Show a preview of the first link in the text.
     * @param bool|NotGiven $mention_all Mention everyone in the group without listing them.
     * @param list<Address>|NotGiven $mentions People to mention. Write `@` and their number in the text where the name should appear.
     * @param mixed|NotGiven $metadata Your own data about this message. It comes back with the message and in its webhooks.
     * @param string|null|NotGiven $reply_to The id of the message this one answers.
     * @param int|null|NotGiven $send_at Unix time in seconds to send the message at. It is sent at once when left out.
     * @param int|null|NotGiven $typing_seconds Show "typing" for this many seconds first, or "recording" before a voice note. At most 60.
     * @param int|NotGiven $wait_seconds Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk.
     * @return Message
     */
    public function sendText(string $device, string $text, string $to, bool|NotGiven $any_hour = NotGiven::Value, bool|NotGiven $by_person = NotGiven::Value, int|null|NotGiven $disappearing_seconds = NotGiven::Value, bool|NotGiven $forwarded = NotGiven::Value, string|null|NotGiven $id = NotGiven::Value, bool|NotGiven $important = NotGiven::Value, bool|NotGiven $link_preview = NotGiven::Value, bool|NotGiven $mention_all = NotGiven::Value, array|NotGiven $mentions = NotGiven::Value, mixed $metadata = NotGiven::Value, string|null|NotGiven $reply_to = NotGiven::Value, int|null|NotGiven $send_at = NotGiven::Value, int|null|NotGiven $typing_seconds = NotGiven::Value, int|NotGiven $wait_seconds = NotGiven::Value, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/messages/text', get_defined_vars());
    }

    /**
     * Send a video.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param Media $file
     * @param Destination $to Phone number with country code, a username such as `@demo`, or the address of a group or channel.
     * @param bool|NotGiven $any_hour Send it at once, also outside the sending hours of this device. For a login code, for example.
     * @param bool|NotGiven $by_person A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone.
     * @param string|null|NotGiven $caption The words under the file. The marks for bold and italic work here too.
     * @param bool|NotGiven $compress Shrink it to 1280 pixels first, like the phone app does.
     * @param int|null|NotGiven $disappearing_seconds The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay.
     * @param bool|NotGiven $forwarded Show the message as forwarded.
     * @param string|null|NotGiven $id Your own id for this message, made with `messages.new_id`. One is made up when you leave it out.
     * @param bool|NotGiven $important This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`.
     * @param bool|NotGiven $mention_all Mention everyone in the group without listing them.
     * @param list<Address>|NotGiven $mentions People to mention. Write `@` and their number in the text where the name should appear.
     * @param mixed|NotGiven $metadata Your own data about this message. It comes back with the message and in its webhooks.
     * @param string|null|NotGiven $reply_to The id of the message this one answers.
     * @param int|null|NotGiven $send_at Unix time in seconds to send the message at. It is sent at once when left out.
     * @param int|null|NotGiven $typing_seconds Show "typing" for this many seconds first, or "recording" before a voice note. At most 60.
     * @param bool|NotGiven $view_once It opens once and is gone.
     * @param int|NotGiven $wait_seconds Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk.
     * @return Message
     */
    public function sendVideo(string $device, array|File $file, string $to, bool|NotGiven $any_hour = NotGiven::Value, bool|NotGiven $by_person = NotGiven::Value, string|null|NotGiven $caption = NotGiven::Value, bool|NotGiven $compress = NotGiven::Value, int|null|NotGiven $disappearing_seconds = NotGiven::Value, bool|NotGiven $forwarded = NotGiven::Value, string|null|NotGiven $id = NotGiven::Value, bool|NotGiven $important = NotGiven::Value, bool|NotGiven $mention_all = NotGiven::Value, array|NotGiven $mentions = NotGiven::Value, mixed $metadata = NotGiven::Value, string|null|NotGiven $reply_to = NotGiven::Value, int|null|NotGiven $send_at = NotGiven::Value, int|null|NotGiven $typing_seconds = NotGiven::Value, bool|NotGiven $view_once = NotGiven::Value, int|NotGiven $wait_seconds = NotGiven::Value, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/messages/video', get_defined_vars());
    }

    /**
     * Send a round video note.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param Media $file
     * @param Destination $to Phone number with country code, a username such as `@demo`, or the address of a group or channel.
     * @param bool|NotGiven $any_hour Send it at once, also outside the sending hours of this device. For a login code, for example.
     * @param bool|NotGiven $by_person A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone.
     * @param int|null|NotGiven $disappearing_seconds The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay.
     * @param bool|NotGiven $forwarded Show the message as forwarded.
     * @param string|null|NotGiven $id Your own id for this message, made with `messages.new_id`. One is made up when you leave it out.
     * @param bool|NotGiven $important This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`.
     * @param bool|NotGiven $mention_all Mention everyone in the group without listing them.
     * @param list<Address>|NotGiven $mentions People to mention. Write `@` and their number in the text where the name should appear.
     * @param mixed|NotGiven $metadata Your own data about this message. It comes back with the message and in its webhooks.
     * @param string|null|NotGiven $reply_to The id of the message this one answers.
     * @param int|null|NotGiven $send_at Unix time in seconds to send the message at. It is sent at once when left out.
     * @param int|null|NotGiven $typing_seconds Show "typing" for this many seconds first, or "recording" before a voice note. At most 60.
     * @param int|NotGiven $wait_seconds Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk.
     * @return Message
     */
    public function sendVideoNote(string $device, array|File $file, string $to, bool|NotGiven $any_hour = NotGiven::Value, bool|NotGiven $by_person = NotGiven::Value, int|null|NotGiven $disappearing_seconds = NotGiven::Value, bool|NotGiven $forwarded = NotGiven::Value, string|null|NotGiven $id = NotGiven::Value, bool|NotGiven $important = NotGiven::Value, bool|NotGiven $mention_all = NotGiven::Value, array|NotGiven $mentions = NotGiven::Value, mixed $metadata = NotGiven::Value, string|null|NotGiven $reply_to = NotGiven::Value, int|null|NotGiven $send_at = NotGiven::Value, int|null|NotGiven $typing_seconds = NotGiven::Value, int|NotGiven $wait_seconds = NotGiven::Value, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/messages/video-note', get_defined_vars());
    }

    /**
     * Send a voice note. Any audio file is converted.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param Media $file
     * @param Destination $to Phone number with country code, a username such as `@demo`, or the address of a group or channel.
     * @param bool|NotGiven $any_hour Send it at once, also outside the sending hours of this device. For a login code, for example.
     * @param bool|NotGiven $by_person A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone.
     * @param int|null|NotGiven $disappearing_seconds The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay.
     * @param bool|NotGiven $forwarded Show the message as forwarded.
     * @param string|null|NotGiven $id Your own id for this message, made with `messages.new_id`. One is made up when you leave it out.
     * @param bool|NotGiven $important This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`.
     * @param bool|NotGiven $mention_all Mention everyone in the group without listing them.
     * @param list<Address>|NotGiven $mentions People to mention. Write `@` and their number in the text where the name should appear.
     * @param mixed|NotGiven $metadata Your own data about this message. It comes back with the message and in its webhooks.
     * @param string|null|NotGiven $reply_to The id of the message this one answers.
     * @param int|null|NotGiven $send_at Unix time in seconds to send the message at. It is sent at once when left out.
     * @param int|null|NotGiven $typing_seconds Show "typing" for this many seconds first, or "recording" before a voice note. At most 60.
     * @param bool|NotGiven $view_once It opens once and is gone.
     * @param int|NotGiven $wait_seconds Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk.
     * @return Message
     */
    public function sendVoice(string $device, array|File $file, string $to, bool|NotGiven $any_hour = NotGiven::Value, bool|NotGiven $by_person = NotGiven::Value, int|null|NotGiven $disappearing_seconds = NotGiven::Value, bool|NotGiven $forwarded = NotGiven::Value, string|null|NotGiven $id = NotGiven::Value, bool|NotGiven $important = NotGiven::Value, bool|NotGiven $mention_all = NotGiven::Value, array|NotGiven $mentions = NotGiven::Value, mixed $metadata = NotGiven::Value, string|null|NotGiven $reply_to = NotGiven::Value, int|null|NotGiven $send_at = NotGiven::Value, int|null|NotGiven $typing_seconds = NotGiven::Value, bool|NotGiven $view_once = NotGiven::Value, int|NotGiven $wait_seconds = NotGiven::Value, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/messages/voice', get_defined_vars());
    }

    /**
     * Star a message.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $id The id of the message, from the answer to sending it or from an event.
     * @return Done
     */
    public function star(string $device, string $id, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/messages/{id}/star', get_defined_vars());
    }

    /**
     * Read every step of a message with its time, what your webhooks were told, and what you can do now.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $id The id of the message, from the answer to sending it or from an event.
     * @return Story
     */
    public function story(string $device, string $id): array
    {
        return $this->gateway->call('GET', '/v1/devices/{device}/messages/{id}/story', get_defined_vars());
    }

    /**
     * Unpin a message.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $id The id of the message, from the answer to sending it or from an event.
     * @return Sent
     */
    public function unpin(string $device, string $id, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('DELETE', '/v1/devices/{device}/messages/{id}/pin', get_defined_vars());
    }

    /**
     * Take a reaction back.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $id The id of the message, from the answer to sending it or from an event.
     * @return Sent
     */
    public function unreact(string $device, string $id, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('DELETE', '/v1/devices/{device}/messages/{id}/reaction', get_defined_vars());
    }

    /**
     * Remove the star from a message.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $id The id of the message, from the answer to sending it or from an event.
     * @return Done
     */
    public function unstar(string $device, string $id, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('DELETE', '/v1/devices/{device}/messages/{id}/star', get_defined_vars());
    }

    /**
     * Vote in a poll or a quiz. The options replace an earlier vote.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $id The id of the message, from the answer to sending it or from an event.
     * @param list<string> $options The answers, written exactly like in the poll. None takes the vote back.
     * @return Sent
     */
    public function vote(string $device, string $id, array $options, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('PUT', '/v1/devices/{device}/messages/{id}/vote', get_defined_vars());
    }

    /**
     * Count the votes of a poll or quiz, or the answers to an event.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $id The id of the message, from the answer to sending it or from an event.
     * @return list<Tally>
     */
    public function votes(string $device, string $id): array
    {
        return $this->gateway->call('GET', '/v1/devices/{device}/messages/{id}/votes', get_defined_vars());
    }

    /**
     * List the messages that wait until a person approves them, the oldest first.
     *
     * @return list<Waiting>
     */
    public function waiting(): array
    {
        return $this->gateway->call('GET', '/v1/approvals', get_defined_vars());
    }

    /**
     * Write down what somebody says in a voice message or a video. The words stay with the message, as `transcript` in its metadata.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $id The id of the message, from the answer to sending it or from an event.
     * @param string|null|NotGiven $language The language that is spoken, such as `id`. Found by itself when left out.
     * @return Words
     */
    public function words(string $device, string $id, string|null|NotGiven $language = NotGiven::Value, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/messages/{id}/words', get_defined_vars());
    }
}
