<?php
// Made by clients/make.mjs from /v1/openapi.json. Do not change it by hand.

namespace WavePost\Api;

use WavePost\{File, Gateway, NotGiven, Types};

/**
 * @phpstan-import-type Change from Types
 * @phpstan-import-type Done from Types
 * @phpstan-import-type Group from Types
 * @phpstan-import-type Linked from Types
 * @phpstan-import-type Participant from Types
 */
final class Communities
{
    public function __construct(private readonly Gateway $gateway)
    {
    }

    /**
     * Add people to a community. They land in its announcement group.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $community A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
     * @param list<string> $participants The people it is about: phone numbers or ids.
     * @return list<Change>
     */
    public function add(string $device, string $community, array $participants, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/communities/{community}/participants', get_defined_vars());
    }

    /**
     * Close a community. Its groups stay.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $community A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
     * @return Done
     */
    public function close(string $device, string $community, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('DELETE', '/v1/devices/{device}/communities/{community}', get_defined_vars());
    }

    /**
     * Create a community.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $name The name of the community.
     * @param bool|NotGiven $approve_members People need approval before they join.
     * @param string|null|NotGiven $description What the community is about.
     * @param bool|NotGiven $members_can_add_groups Members may add groups without being admin.
     * @return Group
     */
    public function create(string $device, string $name, bool|NotGiven $approve_members = NotGiven::Value, string|null|NotGiven $description = NotGiven::Value, bool|NotGiven $members_can_add_groups = NotGiven::Value, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/communities', get_defined_vars());
    }

    /**
     * Take the admin rights of a community from people.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $community A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
     * @param list<string> $participants The people it is about: phone numbers or ids.
     * @return list<Change>
     */
    public function demote(string $device, string $community, array $participants, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/communities/{community}/admins/demote', get_defined_vars());
    }

    /**
     * List the groups of a community.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $community A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
     * @return list<Group>
     */
    public function groups(string $device, string $community): array
    {
        return $this->gateway->call('GET', '/v1/devices/{device}/communities/{community}/groups', get_defined_vars());
    }

    /**
     * Join a group of a community this number is in.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $community A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
     * @param string $group A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
     * @return Group
     */
    public function joinGroup(string $device, string $community, string $group, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/communities/{community}/groups/{group}/join', get_defined_vars());
    }

    /**
     * Move existing groups into a community.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $community A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
     * @param list<string> $groups The ids of the groups.
     * @return Linked
     */
    public function link(string $device, string $community, array $groups, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/communities/{community}/groups', get_defined_vars());
    }

    /**
     * List the communities this number is in.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @return list<Group>
     */
    public function list(string $device): array
    {
        return $this->gateway->call('GET', '/v1/devices/{device}/communities', get_defined_vars());
    }

    /**
     * List everyone in the groups of a community.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $community A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
     * @return list<Participant>
     */
    public function participants(string $device, string $community): array
    {
        return $this->gateway->call('GET', '/v1/devices/{device}/communities/{community}/participants', get_defined_vars());
    }

    /**
     * Make people admins of a community.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $community A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
     * @param list<string> $participants The people it is about: phone numbers or ids.
     * @return list<Change>
     */
    public function promote(string $device, string $community, array $participants, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/communities/{community}/admins', get_defined_vars());
    }

    /**
     * Remove people from a community and all its groups.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $community A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
     * @param list<string> $participants The people it is about: phone numbers or ids.
     * @return list<Change>
     */
    public function remove(string $device, string $community, array $participants, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/communities/{community}/participants/remove', get_defined_vars());
    }

    /**
     * Take groups out of a community.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $community A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
     * @param list<string> $groups The ids of the groups.
     * @param bool|NotGiven $remove_orphans Also remove people who are in none of the other groups.
     * @return Linked
     */
    public function unlink(string $device, string $community, array $groups, bool|NotGiven $remove_orphans = NotGiven::Value, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/communities/{community}/groups/unlink', get_defined_vars());
    }
}
