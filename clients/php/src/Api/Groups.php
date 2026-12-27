<?php
// Made by clients/make.mjs from /v1/openapi.json. Do not change it by hand.

namespace WavePost\Api;

use WavePost\{File, Gateway, NotGiven, Types};

/**
 * @phpstan-import-type Address from Types
 * @phpstan-import-type Change from Types
 * @phpstan-import-type Done from Types
 * @phpstan-import-type Group from Types
 * @phpstan-import-type GroupStats from Types
 * @phpstan-import-type GroupWishes from Types
 * @phpstan-import-type Invite from Types
 * @phpstan-import-type JoinRequest from Types
 * @phpstan-import-type Joined from Types
 * @phpstan-import-type Picture from Types
 * @phpstan-import-type Report from Types
 */
final class Groups
{
    public function __construct(private readonly Gateway $gateway)
    {
    }

    /**
     * Add people to a group.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $group A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
     * @param list<string> $participants The people it is about: phone numbers or ids.
     * @return list<Change>
     */
    public function add(string $device, string $group, array $participants, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/groups/{group}/participants', get_defined_vars());
    }

    /**
     * Let people in who asked to join a group.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $group A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
     * @param list<string> $participants The people it is about: phone numbers or ids.
     * @return list<Change>
     */
    public function approve(string $device, string $group, array $participants, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/groups/{group}/requests/approve', get_defined_vars());
    }

    /**
     * Create a group. Whoever could not be added is named in `not_added`.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $name The name of the group.
     * @param Address|null|NotGiven $community Put the new group in this community.
     * @param string|null|NotGiven $description The words under the name of the group. Empty takes them away.
     * @param int|null|NotGiven $disappearing_seconds Messages disappear after this many seconds: 86400, 604800 or 7776000.
     * @param list<Address>|NotGiven $participants The people to begin with. This number is in it by itself.
     * @param GroupWishes|NotGiven $settings The settings to begin with.
     * @return Group
     */
    public function create(string $device, string $name, string|null|NotGiven $community = NotGiven::Value, string|null|NotGiven $description = NotGiven::Value, int|null|NotGiven $disappearing_seconds = NotGiven::Value, array|NotGiven $participants = NotGiven::Value, array|NotGiven $settings = NotGiven::Value, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/groups', get_defined_vars());
    }

    /**
     * Take the admin role from people in a group.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $group A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
     * @param list<string> $participants The people it is about: phone numbers or ids.
     * @return list<Change>
     */
    public function demote(string $device, string $group, array $participants, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/groups/{group}/participants/demote', get_defined_vars());
    }

    /**
     * Change the description of a group. Leave the text empty to remove it.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $group A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
     * @param string|NotGiven $description The words under the name of the group. Empty takes them away.
     * @return Done
     */
    public function describe(string $device, string $group, string|NotGiven $description = NotGiven::Value, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('PUT', '/v1/devices/{device}/groups/{group}/description', get_defined_vars());
    }

    /**
     * Read one group with its participants and settings.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $group A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
     * @return Group
     */
    public function get(string $device, string $group): array
    {
        return $this->gateway->call('GET', '/v1/devices/{device}/groups/{group}', get_defined_vars());
    }

    /**
     * Read the invite link of a group.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $group A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
     * @return Invite
     */
    public function invite(string $device, string $group): array
    {
        return $this->gateway->call('GET', '/v1/devices/{device}/groups/{group}/invite', get_defined_vars());
    }

    /**
     * Join a group with an invite link.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $invite The link of the group, or the code at its end.
     * @return Joined
     */
    public function join(string $device, string $invite, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/groups/join', get_defined_vars());
    }

    /**
     * Join a group with a private invitation that an admin sent to this number.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param Address $admin
     * @param string $code The code of the invitation, from the message with it.
     * @param int $expires_at When the invitation ends, from the message with it.
     * @param Address $group
     * @return Joined
     */
    public function joinPrivate(string $device, string $admin, string $code, int $expires_at, string $group, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/groups/join-private', get_defined_vars());
    }

    /**
     * Leave a group.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $group A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
     * @return Done
     */
    public function leave(string $device, string $group, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/groups/{group}/leave', get_defined_vars());
    }

    /**
     * List the groups this number is in.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param bool|NotGiven $details Also ask for the people, the settings and the dates.
     * @param int|null|NotGiven $limit 1 or more, in the order of their names. All of them when left out. A shorter answer is the last one.
     * @param string|null|NotGiven $member Only groups with this person in them.
     * @param int|null|NotGiven $offset How many to leave out from the beginning, for the next page.
     * @param string|null|NotGiven $search Only groups with these words in their name.
     * @return list<Group>
     */
    public function list(string $device, bool|NotGiven $details = NotGiven::Value, int|null|NotGiven $limit = NotGiven::Value, string|null|NotGiven $member = NotGiven::Value, int|null|NotGiven $offset = NotGiven::Value, string|null|NotGiven $search = NotGiven::Value): array
    {
        return $this->gateway->call('GET', '/v1/devices/{device}/groups', get_defined_vars());
    }

    /**
     * Set the label that members see next to this number in a group.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $group A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
     * @param string|NotGiven $label The words beside your name in this group. Empty takes them away.
     * @return Done
     */
    public function memberLabel(string $device, string $group, string|NotGiven $label = NotGiven::Value, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('PUT', '/v1/devices/{device}/groups/{group}/member-label', get_defined_vars());
    }

    /**
     * Download the members of a group as a table: phone, name, role, label, username and id.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $group A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
     * @return resource An open stream with the file
     */
    public function membersFile(string $device, string $group)
    {
        return $this->gateway->call('GET', '/v1/devices/{device}/groups/{group}/members.csv', get_defined_vars(), file: true);
    }

    /**
     * Read the address of a group's picture.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $group A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
     * @param bool|NotGiven $community Read the picture of the community itself.
     * @param bool|NotGiven $small The small picture, which arrives faster.
     * @return Picture
     */
    public function picture(string $device, string $group, bool|NotGiven $community = NotGiven::Value, bool|NotGiven $small = NotGiven::Value): array
    {
        return $this->gateway->call('GET', '/v1/devices/{device}/groups/{group}/picture', get_defined_vars());
    }

    /**
     * Look at a group behind an invite link without joining it.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $invite The link, or only the code at its end.
     * @return Group
     */
    public function preview(string $device, string $invite): array
    {
        return $this->gateway->call('GET', '/v1/devices/{device}/groups/preview', get_defined_vars());
    }

    /**
     * Make people admin of a group.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $group A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
     * @param list<string> $participants The people it is about: phone numbers or ids.
     * @return list<Change>
     */
    public function promote(string $device, string $group, array $participants, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/groups/{group}/participants/promote', get_defined_vars());
    }

    /**
     * Refuse people who asked to join a group.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $group A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
     * @param list<string> $participants The people it is about: phone numbers or ids.
     * @return list<Change>
     */
    public function reject(string $device, string $group, array $participants, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/groups/{group}/requests/reject', get_defined_vars());
    }

    /**
     * Remove people from a group.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $group A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
     * @param list<string> $participants The people it is about: phone numbers or ids.
     * @return list<Change>
     */
    public function remove(string $device, string $group, array $participants, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/groups/{group}/participants/remove', get_defined_vars());
    }

    /**
     * Remove the picture of a group.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $group A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
     * @return Done
     */
    public function removePicture(string $device, string $group, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('DELETE', '/v1/devices/{device}/groups/{group}/picture', get_defined_vars());
    }

    /**
     * Rename a group.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $group A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
     * @param string $name The name of the group.
     * @return Done
     */
    public function rename(string $device, string $group, string $name, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('PUT', '/v1/devices/{device}/groups/{group}/name', get_defined_vars());
    }

    /**
     * Report messages to the admins of a group.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $group A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
     * @param list<string> $message_ids The ids of the messages to report.
     * @return Done
     */
    public function report(string $device, string $group, array $message_ids, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/groups/{group}/reports', get_defined_vars());
    }

    /**
     * Report a group to WhatsApp, with its newest message as the proof.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $group A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
     * @return Done
     */
    public function reportToWhatsapp(string $device, string $group, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/groups/{group}/report-to-whatsapp', get_defined_vars());
    }

    /**
     * List the messages that members reported to the admins.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $group A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
     * @return list<Report>
     */
    public function reports(string $device, string $group): array
    {
        return $this->gateway->call('GET', '/v1/devices/{device}/groups/{group}/reports', get_defined_vars());
    }

    /**
     * List the people who asked to join a group.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $group A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
     * @return list<JoinRequest>
     */
    public function requests(string $device, string $group): array
    {
        return $this->gateway->call('GET', '/v1/devices/{device}/groups/{group}/requests', get_defined_vars());
    }

    /**
     * Replace the invite link of a group. The old link stops working.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $group A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
     * @return Invite
     */
    public function resetInvite(string $device, string $group, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/groups/{group}/invite/reset', get_defined_vars());
    }

    /**
     * Change the picture of a group.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $group A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
     * @param array{base64?: string|null, id?: string|null, mime?: string|null, name?: string|null, url?: string|null} $picture A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself.
     * @return Done
     */
    public function setPicture(string $device, string $group, array $picture, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('PUT', '/v1/devices/{device}/groups/{group}/picture', get_defined_vars());
    }

    /**
     * Change the settings of a group. Only the fields you send change.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $group A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
     * @param bool|null|NotGiven $admin_reports Members can report messages to the admins.
     * @param bool|null|NotGiven $approve_members An admin decides about everybody who wants to join.
     * @param bool|null|NotGiven $block_frequently_forwarded Messages that were forwarded many times cannot be sent here.
     * @param int|null|NotGiven $disappearing_seconds 0 turns disappearing messages off.
     * @param bool|null|NotGiven $limit_sharing Stop people from saving media and sharing messages outside the group.
     * @param bool|null|NotGiven $members_can_add Every member may add people, not only admins.
     * @param bool|null|NotGiven $members_can_share_link Every member may see and share the link.
     * @param bool|null|NotGiven $only_admins_edit Only admins change the name, the picture and the description.
     * @param bool|null|NotGiven $only_admins_send Only admins write.
     * @param bool|null|NotGiven $share_history New members can read earlier messages.
     * @return Done
     */
    public function settings(string $device, string $group, bool|null|NotGiven $admin_reports = NotGiven::Value, bool|null|NotGiven $approve_members = NotGiven::Value, bool|null|NotGiven $block_frequently_forwarded = NotGiven::Value, int|null|NotGiven $disappearing_seconds = NotGiven::Value, bool|null|NotGiven $limit_sharing = NotGiven::Value, bool|null|NotGiven $members_can_add = NotGiven::Value, bool|null|NotGiven $members_can_share_link = NotGiven::Value, bool|null|NotGiven $only_admins_edit = NotGiven::Value, bool|null|NotGiven $only_admins_send = NotGiven::Value, bool|null|NotGiven $share_history = NotGiven::Value, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('PATCH', '/v1/devices/{device}/groups/{group}/settings', get_defined_vars());
    }

    /**
     * Count what each member of a group wrote, when each wrote last, and who stays silent.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $group The address of the group.
     * @param int|NotGiven $days How many days back, today included, up to 366.
     * @return GroupStats
     */
    public function stats(string $device, string $group, int|NotGiven $days = NotGiven::Value): array
    {
        return $this->gateway->call('GET', '/v1/devices/{device}/groups/{group}/stats', get_defined_vars());
    }
}
