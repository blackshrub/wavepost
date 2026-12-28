<?php
// Made by clients/make.mjs from /v1/openapi.json. Do not change it by hand.

namespace WavePost;

/**
 * Every operation of the gateway, in groups. A group is loaded when it is first used.
 *
 * @property-read Api\Blasts $blasts
 * @property-read Api\Bots $bots
 * @property-read Api\Business $business
 * @property-read Api\Calls $calls
 * @property-read Api\Channels $channels
 * @property-read Api\Chats $chats
 * @property-read Api\Chatwoot $chatwoot
 * @property-read Api\Cloud $cloud
 * @property-read Api\Codes $codes
 * @property-read Api\Communities $communities
 * @property-read Api\Contacts $contacts
 * @property-read Api\Devices $devices
 * @property-read Api\Events $events
 * @property-read Api\FollowUps $followUps
 * @property-read Api\Groups $groups
 * @property-read Api\Incoming $incoming
 * @property-read Api\Keys $keys
 * @property-read Api\Labels $labels
 * @property-read Api\Media $media
 * @property-read Api\Messages $messages
 * @property-read Api\OptOuts $optOuts
 * @property-read Api\Plugins $plugins
 * @property-read Api\Privacy $privacy
 * @property-read Api\Profile $profile
 * @property-read Api\Proxies $proxies
 * @property-read Api\QuickReplies $quickReplies
 * @property-read Api\Relay $relay
 * @property-read Api\Rules $rules
 * @property-read Api\Schedules $schedules
 * @property-read Api\Server $server
 * @property-read Api\Speech $speech
 * @property-read Api\Status $status
 * @property-read Api\Templates $templates
 * @property-read Api\Webhooks $webhooks
 * @property-read Api\Whatsapp $whatsapp
 */
abstract class Api
{
    private const GROUPS = ['blasts' => Api\Blasts::class, 'bots' => Api\Bots::class, 'business' => Api\Business::class, 'calls' => Api\Calls::class, 'channels' => Api\Channels::class, 'chats' => Api\Chats::class, 'chatwoot' => Api\Chatwoot::class, 'cloud' => Api\Cloud::class, 'codes' => Api\Codes::class, 'communities' => Api\Communities::class, 'contacts' => Api\Contacts::class, 'devices' => Api\Devices::class, 'events' => Api\Events::class, 'followUps' => Api\FollowUps::class, 'groups' => Api\Groups::class, 'incoming' => Api\Incoming::class, 'keys' => Api\Keys::class, 'labels' => Api\Labels::class, 'media' => Api\Media::class, 'messages' => Api\Messages::class, 'optOuts' => Api\OptOuts::class, 'plugins' => Api\Plugins::class, 'privacy' => Api\Privacy::class, 'profile' => Api\Profile::class, 'proxies' => Api\Proxies::class, 'quickReplies' => Api\QuickReplies::class, 'relay' => Api\Relay::class, 'rules' => Api\Rules::class, 'schedules' => Api\Schedules::class, 'server' => Api\Server::class, 'speech' => Api\Speech::class, 'status' => Api\Status::class, 'templates' => Api\Templates::class, 'webhooks' => Api\Webhooks::class, 'whatsapp' => Api\Whatsapp::class];

    /** @var array<string, object> */
    private array $groups = [];

    public function __construct(protected readonly Gateway $gateway)
    {
    }

    public function __get(string $name): object
    {
        $group = self::GROUPS[$name] ?? throw new \Error("There is no group $name");

        return $this->groups[$name] ??= new $group($this->gateway);
    }
}
