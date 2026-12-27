<?php
// Made by clients/make.mjs from /v1/openapi.json. Do not change it by hand.

namespace WavePost\Api;

use WavePost\{File, Gateway, NotGiven, Types};

/**
 * @phpstan-import-type AdminInvite from Types
 * @phpstan-import-type Channel from Types
 * @phpstan-import-type ChannelMessage from Types
 * @phpstan-import-type ChannelTeam from Types
 * @phpstan-import-type Country from Types
 * @phpstan-import-type Directory from Types
 * @phpstan-import-type Done from Types
 * @phpstan-import-type Follower from Types
 * @phpstan-import-type LiveChannel from Types
 */
final class Channels
{
    public function __construct(private readonly Gateway $gateway)
    {
    }

    /**
     * Read how many admins a channel has, and how this number shows itself as one of them.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $channel A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
     * @return ChannelTeam
     */
    public function admins(string $device, string $channel): array
    {
        return $this->gateway->call('GET', '/v1/devices/{device}/channels/{channel}/admins', get_defined_vars());
    }

    /**
     * Accept an invitation to become an admin of a channel.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $channel A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
     * @return Done
     */
    public function becomeAdmin(string $device, string $channel, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/channels/{channel}/admins/accept', get_defined_vars());
    }

    /**
     * List the countries that channels can be searched in.
     *
     * @return list<Country>
     */
    public function countries(): array
    {
        return $this->gateway->call('GET', '/v1/channels/countries', get_defined_vars());
    }

    /**
     * Read how the views and reactions of a channel's messages changed.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $channel A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
     * @param int $after Only messages after this `server_id`.
     * @param int|null|NotGiven $limit 1 to 100, 50 when left out.
     * @param int|null|NotGiven $since Only changes since this time, in Unix seconds.
     * @return list<ChannelMessage>
     */
    public function counts(string $device, string $channel, int $after, int|null|NotGiven $limit = NotGiven::Value, int|null|NotGiven $since = NotGiven::Value): array
    {
        return $this->gateway->call('GET', '/v1/devices/{device}/channels/{channel}/counts', get_defined_vars());
    }

    /**
     * Create a channel.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $name The name of the channel.
     * @param string|null|NotGiven $description What the channel is about.
     * @return Channel
     */
    public function create(string $device, string $name, string|null|NotGiven $description = NotGiven::Value, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/channels', get_defined_vars());
    }

    /**
     * Delete a channel for everyone.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $channel A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
     * @return Done
     */
    public function delete(string $device, string $channel, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('DELETE', '/v1/devices/{device}/channels/{channel}', get_defined_vars());
    }

    /**
     * Take the admin role from a person in a channel.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $channel A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
     * @param string $user A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
     * @return Done
     */
    public function demote(string $device, string $channel, string $user, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/channels/{channel}/admins/demote', get_defined_vars());
    }

    /**
     * Find public channels by words, or browse them.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string|null|NotGiven $after `next` of the previous page.
     * @param list<'business'|'entertainment'|'lifestyle'|'news'|'organizations'|'people'|'sports'>|NotGiven $categories Only channels about these things.
     * @param list<string>|NotGiven $countries Two letters each, such as ID or US. Only for browsing.
     * @param int|null|NotGiven $limit 1 to 100, 50 when left out.
     * @param string|null|NotGiven $query Words to search for. Without them the channels of `view` are listed.
     * @param 'recommended'|'trending'|'popular'|'new'|'featured'|NotGiven $view Which public channels to show.
     * @return Directory
     */
    public function directory(string $device, string|null|NotGiven $after = NotGiven::Value, array|NotGiven $categories = NotGiven::Value, array|NotGiven $countries = NotGiven::Value, int|null|NotGiven $limit = NotGiven::Value, string|null|NotGiven $query = NotGiven::Value, string|NotGiven $view = NotGiven::Value): array
    {
        return $this->gateway->call('GET', '/v1/devices/{device}/channels/directory', get_defined_vars());
    }

    /**
     * Download the file of a message in a channel.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $channel A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
     * @param int $server_id The number of the post in its channel, from `channels.messages`.
     * @return resource An open stream with the file
     */
    public function file(string $device, string $channel, int $server_id)
    {
        return $this->gateway->call('GET', '/v1/devices/{device}/channels/{channel}/messages/{server_id}/file', get_defined_vars(), file: true);
    }

    /**
     * Follow a channel.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $channel A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
     * @return Channel
     */
    public function follow(string $device, string $channel, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/channels/{channel}/follow', get_defined_vars());
    }

    /**
     * List the followers of a channel this number runs.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $channel A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
     * @param int|null|NotGiven $limit 1 to 1000, 100 when left out.
     * @return list<Follower>
     */
    public function followers(string $device, string $channel, int|null|NotGiven $limit = NotGiven::Value): array
    {
        return $this->gateway->call('GET', '/v1/devices/{device}/channels/{channel}/followers', get_defined_vars());
    }

    /**
     * Read one channel.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $channel A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
     * @return Channel
     */
    public function get(string $device, string $channel): array
    {
        return $this->gateway->call('GET', '/v1/devices/{device}/channels/{channel}', get_defined_vars());
    }

    /**
     * Allow a person to become an admin of a channel. Send them the answer with `messages.send_channel_admin_invite`.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $channel A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
     * @param string $user A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
     * @return AdminInvite
     */
    public function inviteAdmin(string $device, string $channel, string $user, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/channels/{channel}/admins/invites', get_defined_vars());
    }

    /**
     * List the channels this number follows or owns.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @return list<Channel>
     */
    public function list(string $device): array
    {
        return $this->gateway->call('GET', '/v1/devices/{device}/channels', get_defined_vars());
    }

    /**
     * Follow the views and reactions of a channel live, until you stop it.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $channel A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
     * @return LiveChannel
     */
    public function live(string $device, string $channel, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/channels/{channel}/live', get_defined_vars());
    }

    /**
     * List the channels that are followed live.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @return list<LiveChannel>
     */
    public function liveList(string $device): array
    {
        return $this->gateway->call('GET', '/v1/devices/{device}/live-channels', get_defined_vars());
    }

    /**
     * Stop following a channel live.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $channel A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
     * @return Done
     */
    public function liveStop(string $device, string $channel, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('DELETE', '/v1/devices/{device}/channels/{channel}/live', get_defined_vars());
    }

    /**
     * Read the messages of a channel, newest first.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $channel A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
     * @param int|null|NotGiven $before Only messages before this `server_id`.
     * @param int|null|NotGiven $limit 1 to 100, 50 when left out.
     * @return list<ChannelMessage>
     */
    public function messages(string $device, string $channel, int|null|NotGiven $before = NotGiven::Value, int|null|NotGiven $limit = NotGiven::Value): array
    {
        return $this->gateway->call('GET', '/v1/devices/{device}/channels/{channel}/messages', get_defined_vars());
    }

    /**
     * Turn notifications of a channel off.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $channel A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
     * @return Done
     */
    public function mute(string $device, string $channel, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/channels/{channel}/mute', get_defined_vars());
    }

    /**
     * Look at a channel behind a link without following it.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $invite The link of the channel, or the code at its end.
     * @return Channel
     */
    public function preview(string $device, string $invite): array
    {
        return $this->gateway->call('GET', '/v1/devices/{device}/channels/preview', get_defined_vars());
    }

    /**
     * React to a message in a channel. An empty emoji takes the reaction back.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $channel A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
     * @param int $server_id The number of the post in its channel, from `channels.messages`.
     * @param string|NotGiven $emoji One emoji. Empty takes your reaction back.
     * @return Done
     */
    public function react(string $device, string $channel, int $server_id, string|NotGiven $emoji = NotGiven::Value, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/channels/{channel}/messages/{server_id}/reaction', get_defined_vars());
    }

    /**
     * Remove the picture of a channel.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $channel A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
     * @return Channel
     */
    public function removePicture(string $device, string $channel, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('DELETE', '/v1/devices/{device}/channels/{channel}/picture', get_defined_vars());
    }

    /**
     * Count posts of a channel as seen by this number.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $channel A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
     * @param list<int> $posts The `server_id` of each post.
     * @return Done
     */
    public function seen(string $device, string $channel, array $posts, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/channels/{channel}/seen', get_defined_vars());
    }

    /**
     * Change the picture of a channel.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $channel A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
     * @param array{base64?: string|null, id?: string|null, mime?: string|null, name?: string|null, url?: string|null} $picture A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself.
     * @return Channel
     */
    public function setPicture(string $device, string $channel, array $picture, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('PUT', '/v1/devices/{device}/channels/{channel}/picture', get_defined_vars());
    }

    /**
     * Give a channel to one of its admins.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $channel A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
     * @param string $user A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
     * @return Done
     */
    public function transfer(string $device, string $channel, string $user, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/channels/{channel}/owner', get_defined_vars());
    }

    /**
     * Stop following a channel.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $channel A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
     * @return Done
     */
    public function unfollow(string $device, string $channel, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('DELETE', '/v1/devices/{device}/channels/{channel}/follow', get_defined_vars());
    }

    /**
     * Take back such an invitation.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $channel A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
     * @param string $user A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
     * @return Done
     */
    public function uninviteAdmin(string $device, string $channel, string $user, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('DELETE', '/v1/devices/{device}/channels/{channel}/admins/invites/{user}', get_defined_vars());
    }

    /**
     * Turn notifications of a channel on.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $channel A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
     * @return Done
     */
    public function unmute(string $device, string $channel, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('DELETE', '/v1/devices/{device}/channels/{channel}/mute', get_defined_vars());
    }

    /**
     * Change the name or description of a channel.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $channel A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
     * @param string|null|NotGiven $description What the channel is about.
     * @param string|null|NotGiven $name The name of the channel.
     * @return Channel
     */
    public function update(string $device, string $channel, string|null|NotGiven $description = NotGiven::Value, string|null|NotGiven $name = NotGiven::Value, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('PATCH', '/v1/devices/{device}/channels/{channel}', get_defined_vars());
    }
}
