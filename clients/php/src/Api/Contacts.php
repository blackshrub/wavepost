<?php
// Made by clients/make.mjs from /v1/openapi.json. Do not change it by hand.

namespace WavePost\Api;

use WavePost\{File, Gateway, NotGiven, Types};

/**
 * @phpstan-import-type Address from Types
 * @phpstan-import-type AllFields from Types
 * @phpstan-import-type Blocked from Types
 * @phpstan-import-type Checked2 from Types
 * @phpstan-import-type Contact from Types
 * @phpstan-import-type Contacts from Types
 * @phpstan-import-type Done from Types
 * @phpstan-import-type Dossier from Types
 * @phpstan-import-type Erased from Types
 * @phpstan-import-type Found2 from Types
 * @phpstan-import-type PersonAnswer from Types
 * @phpstan-import-type Picture from Types
 * @phpstan-import-type Seen from Types
 */
final class Contacts
{
    public function __construct(private readonly Gateway $gateway)
    {
    }

    /**
     * Block a person.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $contact A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
     * @return Done
     */
    public function block(string $device, string $contact, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/contacts/{contact}/block', get_defined_vars());
    }

    /**
     * List the blocked people.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @return list<Blocked>
     */
    public function blocked(string $device): array
    {
        return $this->gateway->call('GET', '/v1/devices/{device}/blocks', get_defined_vars());
    }

    /**
     * Find a person by WhatsApp username.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $username The WhatsApp username, with or without `@`.
     * @param string|null|NotGiven $key The key some people ask for before a stranger may write to them.
     * @return Found2
     */
    public function byUsername(string $device, string $username, string|null|NotGiven $key = NotGiven::Value): array
    {
        return $this->gateway->call('GET', '/v1/devices/{device}/usernames/{username}', get_defined_vars());
    }

    /**
     * Check which numbers are on WhatsApp.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param list<Address> $phones At most 500 at a time.
     * @return list<Checked2>
     */
    public function check(string $device, array $phones, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/contacts/check', get_defined_vars());
    }

    /**
     * Erase everything stored here about a person, also in the search index and in the log of your webhooks. Their wish to get no bulk messages stays, and so does what is on phones.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $contact A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
     * @return Erased
     */
    public function erase(string $device, string $contact, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('DELETE', '/v1/devices/{device}/contacts/{contact}/data', get_defined_vars());
    }

    /**
     * Everything stored about a person: messages, reactions, votes and calls. For somebody who asks for their data.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $contact A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
     * @param int|null|NotGiven $before `next` of the answer before this one.
     * @param int|null|NotGiven $limit Messages in one answer, at most 1000.
     * @return Dossier
     */
    public function export(string $device, string $contact, int|null|NotGiven $before = NotGiven::Value, int|null|NotGiven $limit = NotGiven::Value): array
    {
        return $this->gateway->call('GET', '/v1/devices/{device}/contacts/{contact}/data', get_defined_vars());
    }

    /**
     * Read what is stored about a person. `contacts.info` asks WhatsApp instead.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $contact A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
     * @return Contact
     */
    public function get(string $device, string $contact): array
    {
        return $this->gateway->call('GET', '/v1/devices/{device}/contacts/{contact}', get_defined_vars());
    }

    /**
     * Read what WhatsApp shows about a person: about text, business name and devices.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $contact A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
     * @return PersonAnswer
     */
    public function info(string $device, string $contact): array
    {
        return $this->gateway->call('GET', '/v1/devices/{device}/contacts/{contact}/info', get_defined_vars());
    }

    /**
     * List the people this device knows by name, from the phone's address book and from chats.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param bool|null|NotGiven $blocked Only people this number blocked, or only people it did not block.
     * @param string|null|NotGiven $field Only people with this own field, as `name=value`, such as `city=Bandung`.
     * @param int|null|NotGiven $limit 1 to 1000, 100 when left out.
     * @param int|NotGiven $offset How many to leave out from the beginning, for the next page.
     * @param string|null|NotGiven $query Part of a name, a username, a number or a hidden id.
     * @param bool|null|NotGiven $saved Only people in the address book of the phone, or only people who are not in it.
     * @return Contacts
     */
    public function list(string $device, bool|null|NotGiven $blocked = NotGiven::Value, string|null|NotGiven $field = NotGiven::Value, int|null|NotGiven $limit = NotGiven::Value, int|NotGiven $offset = NotGiven::Value, string|null|NotGiven $query = NotGiven::Value, bool|null|NotGiven $saved = NotGiven::Value): array
    {
        return $this->gateway->call('GET', '/v1/devices/{device}/contacts', get_defined_vars());
    }

    /**
     * Hide the statuses of a person.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $contact A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
     * @return Done
     */
    public function muteStatus(string $device, string $contact, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/contacts/{contact}/status-mute', get_defined_vars());
    }

    /**
     * Read the address of a person's profile picture.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $contact A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
     * @param bool|NotGiven $small The small picture, which arrives faster.
     * @return Picture
     */
    public function picture(string $device, string $contact, bool|NotGiven $small = NotGiven::Value): array
    {
        return $this->gateway->call('GET', '/v1/devices/{device}/contacts/{contact}/picture', get_defined_vars());
    }

    /**
     * Ask whether a person is online now, or when they last were. WhatsApp answers this only to a number that shows as online itself, so this number shows as online for that moment.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $contact A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
     * @return Seen
     */
    public function presence(string $device, string $contact): array
    {
        return $this->gateway->call('GET', '/v1/devices/{device}/contacts/{contact}/presence', get_defined_vars());
    }

    /**
     * Remove a person from the address book of this number.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $contact A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
     * @return Done
     */
    public function remove(string $device, string $contact, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('DELETE', '/v1/devices/{device}/contacts/{contact}', get_defined_vars());
    }

    /**
     * Report a person to WhatsApp as spam, with their newest message as the proof. `contacts.block` blocks them as well.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $contact A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
     * @return Done
     */
    public function report(string $device, string $contact, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/contacts/{contact}/report', get_defined_vars());
    }

    /**
     * Save a person in the address book of this number.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $contact A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
     * @param string $name The full name for the address book.
     * @param string|null|NotGiven $first_name The short name, which the app uses when it speaks to somebody.
     * @param bool|NotGiven $on_phone Also save it in the address book of the phone.
     * @return Done
     */
    public function save(string $device, string $contact, string $name, string|null|NotGiven $first_name = NotGiven::Value, bool|NotGiven $on_phone = NotGiven::Value, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('PUT', '/v1/devices/{device}/contacts/{contact}', get_defined_vars());
    }

    /**
     * Keep your own fields about a person, such as a customer number. They stay on this server, come with every message of this person in your webhooks, and the list of contacts can be searched by them.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $contact A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
     * @param array<string, mixed> $fields Only the fields that change, such as `{"customer": 4711, "city": "Bandung"}`. `null` takes one away.
     * @return AllFields
     */
    public function setFields(string $device, string $contact, array $fields, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('PATCH', '/v1/devices/{device}/contacts/{contact}/fields', get_defined_vars(), maps: ['fields']);
    }

    /**
     * Write a note about a person. It stays on this server.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $contact A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
     * @param string $note An empty note removes it.
     * @return Done
     */
    public function setNote(string $device, string $contact, string $note, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('PUT', '/v1/devices/{device}/contacts/{contact}/note', get_defined_vars());
    }

    /**
     * Unblock a person.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $contact A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
     * @return Done
     */
    public function unblock(string $device, string $contact, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('DELETE', '/v1/devices/{device}/contacts/{contact}/block', get_defined_vars());
    }

    /**
     * Show the statuses of a person again.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $contact A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
     * @return Done
     */
    public function unmuteStatus(string $device, string $contact, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('DELETE', '/v1/devices/{device}/contacts/{contact}/status-mute', get_defined_vars());
    }

    /**
     * Stop following when a person is online.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $contact A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
     * @return Done
     */
    public function unwatch(string $device, string $contact, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('DELETE', '/v1/devices/{device}/contacts/{contact}/watch', get_defined_vars());
    }

    /**
     * Follow when a person is online, told as `presence` events while your number shows as online too.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $contact A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
     * @return Done
     */
    public function watch(string $device, string $contact, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/contacts/{contact}/watch', get_defined_vars());
    }
}
