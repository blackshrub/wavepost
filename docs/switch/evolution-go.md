<!-- Made by scripts/routes.mjs from docs/switch/routes. Change the table there and run the script. -->

# From Evolution Go to Wigwag

[Evolution Go](https://github.com/EvolutionAPI/evolution-go) has 91 routes. For 88 of them Wigwag has an operation. The other 3 have [no counterpart](#no-counterpart-in-wigwag).

Counted: every route that its program registers, in version 0.7.3, commit 80d7c72 of 2026-11-12. The Wigwag side follows the main branch, so an operation can be newer than the last release.

Names of fields and the shape of an answer differ. Follow a link to see the fields. Where we know that a part is missing in Wigwag, the note says so.
Found a mistake? [Open an issue](https://github.com/blackshrub/wigwag/issues/new) with the route, or correct [the table](routes/evolution-go.tsv).

## Numbers

| Evolution Go | Wigwag |
| --- | --- |
| `DELETE /instance/delete/{instanceId}` | [`DELETE /v1/devices/{device}`](https://wigwag.tesarg.com/api#devices_delete) |
| `DELETE /instance/logout` | [`POST /v1/devices/{device}/logout`](https://wigwag.tesarg.com/api#devices_logout) |
| `DELETE /instance/proxy/{instanceId}` | [`PUT /v1/devices/{device}/proxy`](https://wigwag.tesarg.com/api#devices_set_proxy) |
| `GET /instance/all` | [`GET /v1/devices`](https://wigwag.tesarg.com/api#devices_list) |
| `GET /instance/info/{instanceId}` | [`GET /v1/devices/{device}`](https://wigwag.tesarg.com/api#devices_get) |
| `GET /instance/logs/{instanceId}` | [`GET /v1/devices/{device}/log`](https://wigwag.tesarg.com/api#devices_log) |
| `GET /instance/qr` | [`GET /v1/devices/{device}/qr`](https://wigwag.tesarg.com/api#devices_qr) |
| `GET /instance/status` | [`GET /v1/devices/{device}`](https://wigwag.tesarg.com/api#devices_get) |
| `GET /instance/{instanceId}/advanced-settings` | [`GET /v1/devices/{device}/settings`](https://wigwag.tesarg.com/api#devices_settings) |
| `GET /passkey-ceremony/{token}` | [`GET /v1/devices/{device}/passkey`](https://wigwag.tesarg.com/api#devices_passkey) |
| `POST /instance/connect` | [`POST /v1/devices/{device}/start`](https://wigwag.tesarg.com/api#devices_start)<br>[`PATCH /v1/devices/{device}/webhook`](https://wigwag.tesarg.com/api#devices_set_webhook) |
| `POST /instance/create` | [`POST /v1/devices`](https://wigwag.tesarg.com/api#devices_create) |
| `POST /instance/disconnect` | [`POST /v1/devices/{device}/stop`](https://wigwag.tesarg.com/api#devices_stop) |
| `POST /instance/forcereconnect/{instanceId}` | [`POST /v1/devices/{device}/reconnect`](https://wigwag.tesarg.com/api#devices_reconnect) |
| `POST /instance/pair` | [`POST /v1/devices/{device}/pair-code`](https://wigwag.tesarg.com/api#devices_pair_code) |
| `POST /instance/proxy/{instanceId}` | [`PUT /v1/devices/{device}/proxy`](https://wigwag.tesarg.com/api#devices_set_proxy) |
| `POST /instance/reconnect` | [`POST /v1/devices/{device}/reconnect`](https://wigwag.tesarg.com/api#devices_reconnect) |
| `POST /passkey-ceremony/{token}/confirm` | [`POST /v1/devices/{device}/passkey/confirm`](https://wigwag.tesarg.com/api#devices_confirm_passkey) |
| `POST /passkey-ceremony/{token}/response` | [`POST /v1/devices/{device}/passkey`](https://wigwag.tesarg.com/api#devices_answer_passkey) |
| `PUT /instance/{instanceId}/advanced-settings` | [`PATCH /v1/devices/{device}/settings`](https://wigwag.tesarg.com/api#devices_change_settings) |

## Messages

| Evolution Go | Wigwag | Note |
| --- | --- | --- |
| `GET /polls/{pollMessageId}/results` | [`GET /v1/devices/{device}/messages/{id}/votes`](https://wigwag.tesarg.com/api#messages_votes) |  |
| `POST /message/delete` | [`DELETE /v1/devices/{device}/messages/{id}`](https://wigwag.tesarg.com/api#messages_revoke) |  |
| `POST /message/downloadmedia` | [`GET /v1/devices/{device}/messages/{id}/file`](https://wigwag.tesarg.com/api#messages_file) |  |
| `POST /message/edit` | [`PUT /v1/devices/{device}/messages/{id}`](https://wigwag.tesarg.com/api#messages_edit) |  |
| `POST /message/markplayed` | [`POST /v1/devices/{device}/messages/{id}/played`](https://wigwag.tesarg.com/api#messages_played) |  |
| `POST /message/markread` | [`POST /v1/devices/{device}/messages/{id}/read`](https://wigwag.tesarg.com/api#messages_read) |  |
| `POST /message/react` | [`PUT /v1/devices/{device}/messages/{id}/reaction`](https://wigwag.tesarg.com/api#messages_react)<br>[`DELETE /v1/devices/{device}/messages/{id}/reaction`](https://wigwag.tesarg.com/api#messages_unreact) |  |
| `POST /message/status` | [`GET /v1/devices/{device}/messages/{id}`](https://wigwag.tesarg.com/api#messages_get) |  |
| `POST /send/button` | [`POST /v1/devices/{device}/messages/buttons`](https://wigwag.tesarg.com/api#messages_send_buttons) | A button of the kind `pix` |
| `POST /send/carousel` | [`POST /v1/devices/{device}/messages/carousel`](https://wigwag.tesarg.com/api#messages_send_carousel) |  |
| `POST /send/contact` | [`POST /v1/devices/{device}/messages/contacts`](https://wigwag.tesarg.com/api#messages_send_contacts) |  |
| `POST /send/link` | [`POST /v1/devices/{device}/messages/link`](https://wigwag.tesarg.com/api#messages_send_link) |  |
| `POST /send/list` | [`POST /v1/devices/{device}/messages/list`](https://wigwag.tesarg.com/api#messages_send_list) |  |
| `POST /send/location` | [`POST /v1/devices/{device}/messages/location`](https://wigwag.tesarg.com/api#messages_send_location) |  |
| `POST /send/media` | [`POST /v1/devices/{device}/messages/image`](https://wigwag.tesarg.com/api#messages_send_image)<br>[`POST /v1/devices/{device}/messages/video`](https://wigwag.tesarg.com/api#messages_send_video)<br>[`POST /v1/devices/{device}/messages/audio`](https://wigwag.tesarg.com/api#messages_send_audio)<br>[`POST /v1/devices/{device}/messages/voice`](https://wigwag.tesarg.com/api#messages_send_voice)<br>[`POST /v1/devices/{device}/messages/document`](https://wigwag.tesarg.com/api#messages_send_document) |  |
| `POST /send/poll` | [`POST /v1/devices/{device}/messages/poll`](https://wigwag.tesarg.com/api#messages_send_poll) |  |
| `POST /send/sticker` | [`POST /v1/devices/{device}/messages/sticker`](https://wigwag.tesarg.com/api#messages_send_sticker) |  |
| `POST /send/text` | [`POST /v1/devices/{device}/messages/text`](https://wigwag.tesarg.com/api#messages_send_text) |  |

## Chats

| Evolution Go | Wigwag |
| --- | --- |
| `POST /chat/archive` | [`POST /v1/devices/{device}/chats/{chat}/archive`](https://wigwag.tesarg.com/api#chats_archive) |
| `POST /chat/history-sync` | [`POST /v1/devices/{device}/chats/{chat}/history`](https://wigwag.tesarg.com/api#chats_load_history) |
| `POST /chat/mute` | [`POST /v1/devices/{device}/chats/{chat}/mute`](https://wigwag.tesarg.com/api#chats_mute) |
| `POST /chat/pin` | [`POST /v1/devices/{device}/chats/{chat}/pin`](https://wigwag.tesarg.com/api#chats_pin) |
| `POST /chat/unarchive` | [`DELETE /v1/devices/{device}/chats/{chat}/archive`](https://wigwag.tesarg.com/api#chats_unarchive) |
| `POST /chat/unmute` | [`DELETE /v1/devices/{device}/chats/{chat}/mute`](https://wigwag.tesarg.com/api#chats_unmute) |
| `POST /chat/unpin` | [`DELETE /v1/devices/{device}/chats/{chat}/pin`](https://wigwag.tesarg.com/api#chats_unpin) |
| `POST /message/presence` | [`POST /v1/devices/{device}/chats/{chat}/typing`](https://wigwag.tesarg.com/api#chats_typing) |

## Contacts

| Evolution Go | Wigwag |
| --- | --- |
| `GET /user/blocklist` | [`GET /v1/devices/{device}/blocks`](https://wigwag.tesarg.com/api#contacts_blocked) |
| `GET /user/contacts` | [`GET /v1/devices/{device}/contacts`](https://wigwag.tesarg.com/api#contacts_list) |
| `POST /user/avatar` | [`GET /v1/devices/{device}/contacts/{contact}/picture`](https://wigwag.tesarg.com/api#contacts_picture) |
| `POST /user/block` | [`POST /v1/devices/{device}/contacts/{contact}/block`](https://wigwag.tesarg.com/api#contacts_block) |
| `POST /user/check` | [`POST /v1/devices/{device}/contacts/check`](https://wigwag.tesarg.com/api#contacts_check) |
| `POST /user/info` | [`GET /v1/devices/{device}/contacts/{contact}/info`](https://wigwag.tesarg.com/api#contacts_info) |
| `POST /user/unblock` | [`DELETE /v1/devices/{device}/contacts/{contact}/block`](https://wigwag.tesarg.com/api#contacts_unblock) |

## Groups

| Evolution Go | Wigwag |
| --- | --- |
| `GET /group/list` | [`GET /v1/devices/{device}/groups`](https://wigwag.tesarg.com/api#groups_list) |
| `GET /group/myall` | [`GET /v1/devices/{device}/groups`](https://wigwag.tesarg.com/api#groups_list) |
| `POST /group/create` | [`POST /v1/devices/{device}/groups`](https://wigwag.tesarg.com/api#groups_create) |
| `POST /group/description` | [`PUT /v1/devices/{device}/groups/{group}/description`](https://wigwag.tesarg.com/api#groups_describe) |
| `POST /group/info` | [`GET /v1/devices/{device}/groups/{group}`](https://wigwag.tesarg.com/api#groups_get) |
| `POST /group/invitelink` | [`GET /v1/devices/{device}/groups/{group}/invite`](https://wigwag.tesarg.com/api#groups_invite)<br>[`POST /v1/devices/{device}/groups/{group}/invite/reset`](https://wigwag.tesarg.com/api#groups_reset_invite) |
| `POST /group/join` | [`POST /v1/devices/{device}/groups/join`](https://wigwag.tesarg.com/api#groups_join) |
| `POST /group/leave` | [`POST /v1/devices/{device}/groups/{group}/leave`](https://wigwag.tesarg.com/api#groups_leave) |
| `POST /group/name` | [`PUT /v1/devices/{device}/groups/{group}/name`](https://wigwag.tesarg.com/api#groups_rename) |
| `POST /group/participant` | [`POST /v1/devices/{device}/groups/{group}/participants`](https://wigwag.tesarg.com/api#groups_add)<br>[`POST /v1/devices/{device}/groups/{group}/participants/remove`](https://wigwag.tesarg.com/api#groups_remove)<br>[`POST /v1/devices/{device}/groups/{group}/participants/promote`](https://wigwag.tesarg.com/api#groups_promote)<br>[`POST /v1/devices/{device}/groups/{group}/participants/demote`](https://wigwag.tesarg.com/api#groups_demote) |
| `POST /group/photo` | [`PUT /v1/devices/{device}/groups/{group}/picture`](https://wigwag.tesarg.com/api#groups_set_picture) |
| `POST /group/settings` | [`PATCH /v1/devices/{device}/groups/{group}/settings`](https://wigwag.tesarg.com/api#groups_settings) |

## Communities

| Evolution Go | Wigwag |
| --- | --- |
| `POST /community/add` | [`POST /v1/devices/{device}/communities/{community}/groups`](https://wigwag.tesarg.com/api#communities_link) |
| `POST /community/create` | [`POST /v1/devices/{device}/communities`](https://wigwag.tesarg.com/api#communities_create) |
| `POST /community/remove` | [`POST /v1/devices/{device}/communities/{community}/groups/unlink`](https://wigwag.tesarg.com/api#communities_unlink) |

## Channels

| Evolution Go | Wigwag |
| --- | --- |
| `GET /newsletter/list` | [`GET /v1/devices/{device}/channels`](https://wigwag.tesarg.com/api#channels_list) |
| `POST /newsletter/create` | [`POST /v1/devices/{device}/channels`](https://wigwag.tesarg.com/api#channels_create) |
| `POST /newsletter/info` | [`GET /v1/devices/{device}/channels/{channel}`](https://wigwag.tesarg.com/api#channels_get) |
| `POST /newsletter/link` | [`GET /v1/devices/{device}/channels/preview`](https://wigwag.tesarg.com/api#channels_preview) |
| `POST /newsletter/messages` | [`GET /v1/devices/{device}/channels/{channel}/messages`](https://wigwag.tesarg.com/api#channels_messages) |
| `POST /newsletter/subscribe` | [`POST /v1/devices/{device}/channels/{channel}/follow`](https://wigwag.tesarg.com/api#channels_follow) |

## Status

| Evolution Go | Wigwag |
| --- | --- |
| `POST /send/status/media` | [`POST /v1/devices/{device}/status/image`](https://wigwag.tesarg.com/api#status_post_image)<br>[`POST /v1/devices/{device}/status/video`](https://wigwag.tesarg.com/api#status_post_video)<br>[`POST /v1/devices/{device}/status/voice`](https://wigwag.tesarg.com/api#status_post_voice) |
| `POST /send/status/text` | [`POST /v1/devices/{device}/status/text`](https://wigwag.tesarg.com/api#status_post_text) |

## Calls

| Evolution Go | Wigwag |
| --- | --- |
| `POST /call/reject` | [`POST /v1/devices/{device}/calls/{call}/reject`](https://wigwag.tesarg.com/api#calls_reject) |

## Labels

| Evolution Go | Wigwag |
| --- | --- |
| `GET /label/list` | [`GET /v1/devices/{device}/labels`](https://wigwag.tesarg.com/api#labels_list) |
| `POST /label/chat` | [`POST /v1/devices/{device}/labels/{label}/chats/{chat}`](https://wigwag.tesarg.com/api#labels_add) |
| `POST /label/edit` | [`PUT /v1/devices/{device}/labels/{label}`](https://wigwag.tesarg.com/api#labels_save)<br>[`DELETE /v1/devices/{device}/labels/{label}`](https://wigwag.tesarg.com/api#labels_delete) |
| `POST /label/message` | [`POST /v1/devices/{device}/labels/{label}/messages/{id}`](https://wigwag.tesarg.com/api#labels_add_message) |
| `POST /unlabel/chat` | [`DELETE /v1/devices/{device}/labels/{label}/chats/{chat}`](https://wigwag.tesarg.com/api#labels_take) |
| `POST /unlabel/message` | [`DELETE /v1/devices/{device}/labels/{label}/messages/{id}`](https://wigwag.tesarg.com/api#labels_take_message) |

## Profile

| Evolution Go | Wigwag |
| --- | --- |
| `POST /user/profileName` | [`PUT /v1/devices/{device}/profile/name`](https://wigwag.tesarg.com/api#profile_set_name) |
| `POST /user/profilePicture` | [`PUT /v1/devices/{device}/profile/picture`](https://wigwag.tesarg.com/api#profile_set_picture) |
| `POST /user/profileStatus` | [`PUT /v1/devices/{device}/profile/about`](https://wigwag.tesarg.com/api#profile_set_about) |

## Privacy

| Evolution Go | Wigwag |
| --- | --- |
| `GET /user/privacy` | [`GET /v1/devices/{device}/privacy`](https://wigwag.tesarg.com/api#privacy_get) |
| `POST /user/privacy` | [`PUT /v1/devices/{device}/privacy/{setting}`](https://wigwag.tesarg.com/api#privacy_change) |

## No counterpart in Wigwag

Wigwag has nothing like these routes. They belong to the way Evolution Go is built.

| Evolution Go | What it is |
| --- | --- |
| `GET /license/activate` | Activation of its own license |
| `GET /license/register` | Activation of its own license |
| `GET /license/status` | Activation of its own license |
