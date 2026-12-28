<!-- Made by scripts/routes.mjs from docs/switch/routes. Change the table there and run the script. -->

# From Evolution Go to WavePost

[Evolution Go](https://github.com/EvolutionAPI/evolution-go) has 91 routes. For 88 of them WavePost has an operation. The other 3 have [no counterpart](#no-counterpart-in-wavepost).

## At a glance

| | Evolution Go | WavePost |
| --- | --- | --- |
| Version | 0.7 | 1.3 |
| Runs beside it | PostgreSQL | nothing |
| Works without registering online | no | yes |
| A plain send after a crash | lost | goes out |
| Failed webhook | 5 tries, in memory | tries for hours, on disk |
| Signed webhooks | no | yes |
| Limit on new chats | no | on by default, waits |
| Send with an idempotency key | no | yes |
| Memory at rest | 92 MB | 30 MB |
| First answer after a start | 1.6 s | 0.14 s |

How each line was read or measured stands in [the comparison](../comparison.md), with everything else the two can do.

**Your numbers move without a new QR code.** `wavepost move` reads them from Evolution Go, with their chats, contacts and webhooks. [How it goes](../move.md).

## Route by route

Counted: every route that its program registers, in version 0.7.3, commit 80d7c72 of 2026-11-12. The WavePost side follows the main branch, so an operation can be newer than the last release.

Names of fields and the shape of an answer differ. Follow a link to see the fields. Where we know that a part is missing in WavePost, the note says so.
Found a mistake? [Open an issue](https://github.com/blackshrub/wavepost/issues/new) with the route, or correct [the table](routes/evolution-go.tsv).

## Numbers

| Evolution Go | WavePost |
| --- | --- |
| `DELETE /instance/delete/{instanceId}` | [`DELETE /v1/devices/{device}`](https://wavepost.dev/api#devices_delete) |
| `DELETE /instance/logout` | [`POST /v1/devices/{device}/logout`](https://wavepost.dev/api#devices_logout) |
| `DELETE /instance/proxy/{instanceId}` | [`PUT /v1/devices/{device}/proxy`](https://wavepost.dev/api#devices_set_proxy) |
| `GET /instance/all` | [`GET /v1/devices`](https://wavepost.dev/api#devices_list) |
| `GET /instance/info/{instanceId}` | [`GET /v1/devices/{device}`](https://wavepost.dev/api#devices_get) |
| `GET /instance/logs/{instanceId}` | [`GET /v1/devices/{device}/log`](https://wavepost.dev/api#devices_log) |
| `GET /instance/qr` | [`GET /v1/devices/{device}/qr`](https://wavepost.dev/api#devices_qr) |
| `GET /instance/status` | [`GET /v1/devices/{device}`](https://wavepost.dev/api#devices_get) |
| `GET /instance/{instanceId}/advanced-settings` | [`GET /v1/devices/{device}/settings`](https://wavepost.dev/api#devices_settings) |
| `GET /passkey-ceremony/{token}` | [`GET /v1/devices/{device}/passkey`](https://wavepost.dev/api#devices_passkey) |
| `POST /instance/connect` | [`POST /v1/devices/{device}/start`](https://wavepost.dev/api#devices_start)<br>[`PATCH /v1/devices/{device}/webhook`](https://wavepost.dev/api#devices_set_webhook) |
| `POST /instance/create` | [`POST /v1/devices`](https://wavepost.dev/api#devices_create) |
| `POST /instance/disconnect` | [`POST /v1/devices/{device}/stop`](https://wavepost.dev/api#devices_stop) |
| `POST /instance/forcereconnect/{instanceId}` | [`POST /v1/devices/{device}/reconnect`](https://wavepost.dev/api#devices_reconnect) |
| `POST /instance/pair` | [`POST /v1/devices/{device}/pair-code`](https://wavepost.dev/api#devices_pair_code) |
| `POST /instance/proxy/{instanceId}` | [`PUT /v1/devices/{device}/proxy`](https://wavepost.dev/api#devices_set_proxy) |
| `POST /instance/reconnect` | [`POST /v1/devices/{device}/reconnect`](https://wavepost.dev/api#devices_reconnect) |
| `POST /passkey-ceremony/{token}/confirm` | [`POST /v1/devices/{device}/passkey/confirm`](https://wavepost.dev/api#devices_confirm_passkey) |
| `POST /passkey-ceremony/{token}/response` | [`POST /v1/devices/{device}/passkey`](https://wavepost.dev/api#devices_answer_passkey) |
| `PUT /instance/{instanceId}/advanced-settings` | [`PATCH /v1/devices/{device}/settings`](https://wavepost.dev/api#devices_change_settings) |

## Messages

| Evolution Go | WavePost | Note |
| --- | --- | --- |
| `GET /polls/{pollMessageId}/results` | [`GET /v1/devices/{device}/messages/{id}/votes`](https://wavepost.dev/api#messages_votes) |  |
| `POST /message/delete` | [`DELETE /v1/devices/{device}/messages/{id}`](https://wavepost.dev/api#messages_revoke) |  |
| `POST /message/downloadmedia` | [`GET /v1/devices/{device}/messages/{id}/file`](https://wavepost.dev/api#messages_file) |  |
| `POST /message/edit` | [`PUT /v1/devices/{device}/messages/{id}`](https://wavepost.dev/api#messages_edit) |  |
| `POST /message/markplayed` | [`POST /v1/devices/{device}/messages/{id}/played`](https://wavepost.dev/api#messages_played) |  |
| `POST /message/markread` | [`POST /v1/devices/{device}/messages/{id}/read`](https://wavepost.dev/api#messages_read) |  |
| `POST /message/react` | [`PUT /v1/devices/{device}/messages/{id}/reaction`](https://wavepost.dev/api#messages_react)<br>[`DELETE /v1/devices/{device}/messages/{id}/reaction`](https://wavepost.dev/api#messages_unreact) |  |
| `POST /message/status` | [`GET /v1/devices/{device}/messages/{id}`](https://wavepost.dev/api#messages_get) |  |
| `POST /send/button` | [`POST /v1/devices/{device}/messages/buttons`](https://wavepost.dev/api#messages_send_buttons) | A button of the kind `pix` |
| `POST /send/carousel` | [`POST /v1/devices/{device}/messages/carousel`](https://wavepost.dev/api#messages_send_carousel) |  |
| `POST /send/contact` | [`POST /v1/devices/{device}/messages/contacts`](https://wavepost.dev/api#messages_send_contacts) |  |
| `POST /send/link` | [`POST /v1/devices/{device}/messages/link`](https://wavepost.dev/api#messages_send_link) |  |
| `POST /send/list` | [`POST /v1/devices/{device}/messages/list`](https://wavepost.dev/api#messages_send_list) |  |
| `POST /send/location` | [`POST /v1/devices/{device}/messages/location`](https://wavepost.dev/api#messages_send_location) |  |
| `POST /send/media` | [`POST /v1/devices/{device}/messages/image`](https://wavepost.dev/api#messages_send_image)<br>[`POST /v1/devices/{device}/messages/video`](https://wavepost.dev/api#messages_send_video)<br>[`POST /v1/devices/{device}/messages/audio`](https://wavepost.dev/api#messages_send_audio)<br>[`POST /v1/devices/{device}/messages/voice`](https://wavepost.dev/api#messages_send_voice)<br>[`POST /v1/devices/{device}/messages/document`](https://wavepost.dev/api#messages_send_document) |  |
| `POST /send/poll` | [`POST /v1/devices/{device}/messages/poll`](https://wavepost.dev/api#messages_send_poll) |  |
| `POST /send/sticker` | [`POST /v1/devices/{device}/messages/sticker`](https://wavepost.dev/api#messages_send_sticker) |  |
| `POST /send/text` | [`POST /v1/devices/{device}/messages/text`](https://wavepost.dev/api#messages_send_text) |  |

## Chats

| Evolution Go | WavePost |
| --- | --- |
| `POST /chat/archive` | [`POST /v1/devices/{device}/chats/{chat}/archive`](https://wavepost.dev/api#chats_archive) |
| `POST /chat/history-sync` | [`POST /v1/devices/{device}/chats/{chat}/history`](https://wavepost.dev/api#chats_load_history) |
| `POST /chat/mute` | [`POST /v1/devices/{device}/chats/{chat}/mute`](https://wavepost.dev/api#chats_mute) |
| `POST /chat/pin` | [`POST /v1/devices/{device}/chats/{chat}/pin`](https://wavepost.dev/api#chats_pin) |
| `POST /chat/unarchive` | [`DELETE /v1/devices/{device}/chats/{chat}/archive`](https://wavepost.dev/api#chats_unarchive) |
| `POST /chat/unmute` | [`DELETE /v1/devices/{device}/chats/{chat}/mute`](https://wavepost.dev/api#chats_unmute) |
| `POST /chat/unpin` | [`DELETE /v1/devices/{device}/chats/{chat}/pin`](https://wavepost.dev/api#chats_unpin) |
| `POST /message/presence` | [`POST /v1/devices/{device}/chats/{chat}/typing`](https://wavepost.dev/api#chats_typing) |

## Contacts

| Evolution Go | WavePost |
| --- | --- |
| `GET /user/blocklist` | [`GET /v1/devices/{device}/blocks`](https://wavepost.dev/api#contacts_blocked) |
| `GET /user/contacts` | [`GET /v1/devices/{device}/contacts`](https://wavepost.dev/api#contacts_list) |
| `POST /user/avatar` | [`GET /v1/devices/{device}/contacts/{contact}/picture`](https://wavepost.dev/api#contacts_picture) |
| `POST /user/block` | [`POST /v1/devices/{device}/contacts/{contact}/block`](https://wavepost.dev/api#contacts_block) |
| `POST /user/check` | [`POST /v1/devices/{device}/contacts/check`](https://wavepost.dev/api#contacts_check) |
| `POST /user/info` | [`GET /v1/devices/{device}/contacts/{contact}/info`](https://wavepost.dev/api#contacts_info) |
| `POST /user/unblock` | [`DELETE /v1/devices/{device}/contacts/{contact}/block`](https://wavepost.dev/api#contacts_unblock) |

## Groups

| Evolution Go | WavePost |
| --- | --- |
| `GET /group/list` | [`GET /v1/devices/{device}/groups`](https://wavepost.dev/api#groups_list) |
| `GET /group/myall` | [`GET /v1/devices/{device}/groups`](https://wavepost.dev/api#groups_list) |
| `POST /group/create` | [`POST /v1/devices/{device}/groups`](https://wavepost.dev/api#groups_create) |
| `POST /group/description` | [`PUT /v1/devices/{device}/groups/{group}/description`](https://wavepost.dev/api#groups_describe) |
| `POST /group/info` | [`GET /v1/devices/{device}/groups/{group}`](https://wavepost.dev/api#groups_get) |
| `POST /group/invitelink` | [`GET /v1/devices/{device}/groups/{group}/invite`](https://wavepost.dev/api#groups_invite)<br>[`POST /v1/devices/{device}/groups/{group}/invite/reset`](https://wavepost.dev/api#groups_reset_invite) |
| `POST /group/join` | [`POST /v1/devices/{device}/groups/join`](https://wavepost.dev/api#groups_join) |
| `POST /group/leave` | [`POST /v1/devices/{device}/groups/{group}/leave`](https://wavepost.dev/api#groups_leave) |
| `POST /group/name` | [`PUT /v1/devices/{device}/groups/{group}/name`](https://wavepost.dev/api#groups_rename) |
| `POST /group/participant` | [`POST /v1/devices/{device}/groups/{group}/participants`](https://wavepost.dev/api#groups_add)<br>[`POST /v1/devices/{device}/groups/{group}/participants/remove`](https://wavepost.dev/api#groups_remove)<br>[`POST /v1/devices/{device}/groups/{group}/participants/promote`](https://wavepost.dev/api#groups_promote)<br>[`POST /v1/devices/{device}/groups/{group}/participants/demote`](https://wavepost.dev/api#groups_demote) |
| `POST /group/photo` | [`PUT /v1/devices/{device}/groups/{group}/picture`](https://wavepost.dev/api#groups_set_picture) |
| `POST /group/settings` | [`PATCH /v1/devices/{device}/groups/{group}/settings`](https://wavepost.dev/api#groups_settings) |

## Communities

| Evolution Go | WavePost |
| --- | --- |
| `POST /community/add` | [`POST /v1/devices/{device}/communities/{community}/groups`](https://wavepost.dev/api#communities_link) |
| `POST /community/create` | [`POST /v1/devices/{device}/communities`](https://wavepost.dev/api#communities_create) |
| `POST /community/remove` | [`POST /v1/devices/{device}/communities/{community}/groups/unlink`](https://wavepost.dev/api#communities_unlink) |

## Channels

| Evolution Go | WavePost |
| --- | --- |
| `GET /newsletter/list` | [`GET /v1/devices/{device}/channels`](https://wavepost.dev/api#channels_list) |
| `POST /newsletter/create` | [`POST /v1/devices/{device}/channels`](https://wavepost.dev/api#channels_create) |
| `POST /newsletter/info` | [`GET /v1/devices/{device}/channels/{channel}`](https://wavepost.dev/api#channels_get) |
| `POST /newsletter/link` | [`GET /v1/devices/{device}/channels/preview`](https://wavepost.dev/api#channels_preview) |
| `POST /newsletter/messages` | [`GET /v1/devices/{device}/channels/{channel}/messages`](https://wavepost.dev/api#channels_messages) |
| `POST /newsletter/subscribe` | [`POST /v1/devices/{device}/channels/{channel}/follow`](https://wavepost.dev/api#channels_follow) |

## Status

| Evolution Go | WavePost |
| --- | --- |
| `POST /send/status/media` | [`POST /v1/devices/{device}/status/image`](https://wavepost.dev/api#status_post_image)<br>[`POST /v1/devices/{device}/status/video`](https://wavepost.dev/api#status_post_video)<br>[`POST /v1/devices/{device}/status/voice`](https://wavepost.dev/api#status_post_voice) |
| `POST /send/status/text` | [`POST /v1/devices/{device}/status/text`](https://wavepost.dev/api#status_post_text) |

## Calls

| Evolution Go | WavePost |
| --- | --- |
| `POST /call/reject` | [`POST /v1/devices/{device}/calls/{call}/reject`](https://wavepost.dev/api#calls_reject) |

## Labels

| Evolution Go | WavePost |
| --- | --- |
| `GET /label/list` | [`GET /v1/devices/{device}/labels`](https://wavepost.dev/api#labels_list) |
| `POST /label/chat` | [`POST /v1/devices/{device}/labels/{label}/chats/{chat}`](https://wavepost.dev/api#labels_add) |
| `POST /label/edit` | [`PUT /v1/devices/{device}/labels/{label}`](https://wavepost.dev/api#labels_save)<br>[`DELETE /v1/devices/{device}/labels/{label}`](https://wavepost.dev/api#labels_delete) |
| `POST /label/message` | [`POST /v1/devices/{device}/labels/{label}/messages/{id}`](https://wavepost.dev/api#labels_add_message) |
| `POST /unlabel/chat` | [`DELETE /v1/devices/{device}/labels/{label}/chats/{chat}`](https://wavepost.dev/api#labels_take) |
| `POST /unlabel/message` | [`DELETE /v1/devices/{device}/labels/{label}/messages/{id}`](https://wavepost.dev/api#labels_take_message) |

## Profile

| Evolution Go | WavePost |
| --- | --- |
| `POST /user/profileName` | [`PUT /v1/devices/{device}/profile/name`](https://wavepost.dev/api#profile_set_name) |
| `POST /user/profilePicture` | [`PUT /v1/devices/{device}/profile/picture`](https://wavepost.dev/api#profile_set_picture) |
| `POST /user/profileStatus` | [`PUT /v1/devices/{device}/profile/about`](https://wavepost.dev/api#profile_set_about) |

## Privacy

| Evolution Go | WavePost |
| --- | --- |
| `GET /user/privacy` | [`GET /v1/devices/{device}/privacy`](https://wavepost.dev/api#privacy_get) |
| `POST /user/privacy` | [`PUT /v1/devices/{device}/privacy/{setting}`](https://wavepost.dev/api#privacy_change) |

## No counterpart in WavePost

WavePost has nothing like these routes. They belong to the way Evolution Go is built.

| Evolution Go | What it is |
| --- | --- |
| `GET /license/activate` | Activation of its own license |
| `GET /license/register` | Activation of its own license |
| `GET /license/status` | Activation of its own license |
