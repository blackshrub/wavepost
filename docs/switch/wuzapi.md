<!-- Made by scripts/routes.mjs from docs/switch/routes. Change the table there and run the script. -->

# From WuzAPI to Wigwag

[WuzAPI](https://github.com/asternic/wuzapi) has 131 routes. For 130 of them Wigwag has an operation, and for 1 another way, such as an address or a command.

Counted: every route in its route file, in commit a44a408 of 2026-12-22. The Wigwag side follows the main branch, so an operation can be newer than the last release.

Names of fields and the shape of an answer differ. Follow a link to see the fields. Where we know that a part is missing in Wigwag, the note says so.
Found a mistake? [Open an issue](https://github.com/blackshrub/wigwag/issues/new) with the route, or correct [the table](routes/wuzapi.tsv).

## Numbers

| WuzAPI | Wigwag | Note |
| --- | --- | --- |
| `DELETE /session/hmac/config` | [`PATCH /v1/devices/{device}/webhook`](https://wigwag.tesarg.com/api#devices_set_webhook) |  |
| `DELETE /session/s3/config` | [`DELETE /v1/devices/{device}/bucket`](https://wigwag.tesarg.com/api#devices_remove_bucket) |  |
| `DELETE /users/{id}` | [`DELETE /v1/devices/{device}`](https://wigwag.tesarg.com/api#devices_delete) |  |
| `DELETE /users/{id}/full` | [`DELETE /v1/devices/{device}`](https://wigwag.tesarg.com/api#devices_delete) |  |
| `DELETE /users/{id}/preserve-devices` | [`DELETE /v1/devices/{device}`](https://wigwag.tesarg.com/api#devices_delete) | The field `keep_link` |
| `DELETE /webhook` | [`PATCH /v1/devices/{device}/webhook`](https://wigwag.tesarg.com/api#devices_set_webhook) |  |
| `GET /group/stats` | [`GET /v1/devices/{device}/stats`](https://wigwag.tesarg.com/api#devices_stats) |  |
| `GET /session/hmac/config` | [`GET /v1/devices/{device}/webhook`](https://wigwag.tesarg.com/api#devices_webhook) |  |
| `GET /session/passkey-status` | [`GET /v1/devices/{device}/passkey`](https://wigwag.tesarg.com/api#devices_passkey) |  |
| `GET /session/qr` | [`GET /v1/devices/{device}/qr`](https://wigwag.tesarg.com/api#devices_qr) |  |
| `GET /session/s3/config` | [`GET /v1/devices/{device}/bucket`](https://wigwag.tesarg.com/api#devices_bucket) |  |
| `GET /session/status` | [`GET /v1/devices/{device}`](https://wigwag.tesarg.com/api#devices_get) |  |
| `GET /users` | [`GET /v1/devices`](https://wigwag.tesarg.com/api#devices_list) |  |
| `GET /users/{id}` | [`GET /v1/devices/{device}`](https://wigwag.tesarg.com/api#devices_get) |  |
| `GET /webhook` | [`GET /v1/devices/{device}/webhook`](https://wigwag.tesarg.com/api#devices_webhook) |  |
| `POST /session/appstate/reset` | [`POST /v1/devices/{device}/resync`](https://wigwag.tesarg.com/api#devices_resync) |  |
| `POST /session/connect` | [`POST /v1/devices/{device}/start`](https://wigwag.tesarg.com/api#devices_start) |  |
| `POST /session/disconnect` | [`POST /v1/devices/{device}/stop`](https://wigwag.tesarg.com/api#devices_stop) |  |
| `POST /session/history` | [`PATCH /v1/devices/{device}/settings`](https://wigwag.tesarg.com/api#devices_change_settings) | The field `keep_per_chat` |
| `POST /session/hmac/config` | [`PATCH /v1/devices/{device}/webhook`](https://wigwag.tesarg.com/api#devices_set_webhook) |  |
| `POST /session/logout` | [`POST /v1/devices/{device}/logout`](https://wigwag.tesarg.com/api#devices_logout) |  |
| `POST /session/pairphone` | [`POST /v1/devices/{device}/pair-code`](https://wigwag.tesarg.com/api#devices_pair_code) |  |
| `POST /session/passkey-confirm` | [`POST /v1/devices/{device}/passkey/confirm`](https://wigwag.tesarg.com/api#devices_confirm_passkey) |  |
| `POST /session/passkey-response` | [`POST /v1/devices/{device}/passkey`](https://wigwag.tesarg.com/api#devices_answer_passkey) |  |
| `POST /session/proxy` | [`PUT /v1/devices/{device}/proxy`](https://wigwag.tesarg.com/api#devices_set_proxy) |  |
| `POST /session/s3/config` | [`PUT /v1/devices/{device}/bucket`](https://wigwag.tesarg.com/api#devices_set_bucket) |  |
| `POST /session/s3/test` | [`POST /v1/devices/{device}/bucket/test`](https://wigwag.tesarg.com/api#devices_test_bucket) |  |
| `POST /users` | [`POST /v1/devices`](https://wigwag.tesarg.com/api#devices_create)<br>[`POST /v1/keys`](https://wigwag.tesarg.com/api#keys_create) |  |
| `POST /users/{id}/proxy-pool/release` | [`PUT /v1/devices/{device}/proxy`](https://wigwag.tesarg.com/api#devices_set_proxy) |  |
| `POST /webhook` | [`PATCH /v1/devices/{device}/webhook`](https://wigwag.tesarg.com/api#devices_set_webhook) |  |
| `PUT /webhook` | [`PATCH /v1/devices/{device}/webhook`](https://wigwag.tesarg.com/api#devices_set_webhook) |  |

## Messages

| WuzAPI | Wigwag |
| --- | --- |
| `GET /chat/history` | [`GET /v1/devices/{device}/messages`](https://wigwag.tesarg.com/api#messages_list) |
| `GET /chat/messages` | [`GET /v1/devices/{device}/messages`](https://wigwag.tesarg.com/api#messages_list) |
| `POST /chat/delete` | [`DELETE /v1/devices/{device}/messages/{id}`](https://wigwag.tesarg.com/api#messages_revoke) |
| `POST /chat/downloadaudio` | [`GET /v1/devices/{device}/messages/{id}/file`](https://wigwag.tesarg.com/api#messages_file) |
| `POST /chat/downloaddocument` | [`GET /v1/devices/{device}/messages/{id}/file`](https://wigwag.tesarg.com/api#messages_file) |
| `POST /chat/downloadimage` | [`GET /v1/devices/{device}/messages/{id}/file`](https://wigwag.tesarg.com/api#messages_file) |
| `POST /chat/downloadsticker` | [`GET /v1/devices/{device}/messages/{id}/file`](https://wigwag.tesarg.com/api#messages_file) |
| `POST /chat/downloadvideo` | [`GET /v1/devices/{device}/messages/{id}/file`](https://wigwag.tesarg.com/api#messages_file) |
| `POST /chat/markplayed` | [`POST /v1/devices/{device}/messages/{id}/played`](https://wigwag.tesarg.com/api#messages_played) |
| `POST /chat/markread` | [`POST /v1/devices/{device}/messages/{id}/read`](https://wigwag.tesarg.com/api#messages_read) |
| `POST /chat/pin` | [`POST /v1/devices/{device}/messages/{id}/pin`](https://wigwag.tesarg.com/api#messages_pin)<br>[`DELETE /v1/devices/{device}/messages/{id}/pin`](https://wigwag.tesarg.com/api#messages_unpin) |
| `POST /chat/poll/vote` | [`PUT /v1/devices/{device}/messages/{id}/vote`](https://wigwag.tesarg.com/api#messages_vote) |
| `POST /chat/react` | [`PUT /v1/devices/{device}/messages/{id}/reaction`](https://wigwag.tesarg.com/api#messages_react)<br>[`DELETE /v1/devices/{device}/messages/{id}/reaction`](https://wigwag.tesarg.com/api#messages_unreact) |
| `POST /chat/request-unavailable-message` | [`POST /v1/devices/{device}/messages/{id}/ask-again`](https://wigwag.tesarg.com/api#messages_ask_again) |
| `POST /chat/send/audio` | [`POST /v1/devices/{device}/messages/audio`](https://wigwag.tesarg.com/api#messages_send_audio)<br>[`POST /v1/devices/{device}/messages/voice`](https://wigwag.tesarg.com/api#messages_send_voice) |
| `POST /chat/send/buttons` | [`POST /v1/devices/{device}/messages/buttons`](https://wigwag.tesarg.com/api#messages_send_buttons) |
| `POST /chat/send/carousel` | [`POST /v1/devices/{device}/messages/carousel`](https://wigwag.tesarg.com/api#messages_send_carousel) |
| `POST /chat/send/contact` | [`POST /v1/devices/{device}/messages/contacts`](https://wigwag.tesarg.com/api#messages_send_contacts) |
| `POST /chat/send/document` | [`POST /v1/devices/{device}/messages/document`](https://wigwag.tesarg.com/api#messages_send_document) |
| `POST /chat/send/edit` | [`PUT /v1/devices/{device}/messages/{id}`](https://wigwag.tesarg.com/api#messages_edit) |
| `POST /chat/send/image` | [`POST /v1/devices/{device}/messages/image`](https://wigwag.tesarg.com/api#messages_send_image) |
| `POST /chat/send/list` | [`POST /v1/devices/{device}/messages/list`](https://wigwag.tesarg.com/api#messages_send_list) |
| `POST /chat/send/location` | [`POST /v1/devices/{device}/messages/location`](https://wigwag.tesarg.com/api#messages_send_location) |
| `POST /chat/send/poll` | [`POST /v1/devices/{device}/messages/poll`](https://wigwag.tesarg.com/api#messages_send_poll) |
| `POST /chat/send/raw` | [`POST /v1/devices/{device}/messages/raw`](https://wigwag.tesarg.com/api#messages_send_raw) |
| `POST /chat/send/sticker` | [`POST /v1/devices/{device}/messages/sticker`](https://wigwag.tesarg.com/api#messages_send_sticker) |
| `POST /chat/send/template` | [`POST /v1/devices/{device}/messages/buttons`](https://wigwag.tesarg.com/api#messages_send_buttons) |
| `POST /chat/send/text` | [`POST /v1/devices/{device}/messages/text`](https://wigwag.tesarg.com/api#messages_send_text) |
| `POST /chat/send/video` | [`POST /v1/devices/{device}/messages/video`](https://wigwag.tesarg.com/api#messages_send_video) |
| `POST /chat/send/voice` | [`POST /v1/devices/{device}/messages/voice`](https://wigwag.tesarg.com/api#messages_send_voice) |
| `POST /chat/star` | [`POST /v1/devices/{device}/messages/{id}/star`](https://wigwag.tesarg.com/api#messages_star)<br>[`DELETE /v1/devices/{device}/messages/{id}/star`](https://wigwag.tesarg.com/api#messages_unstar) |

## Chats

| WuzAPI | Wigwag |
| --- | --- |
| `GET /chat/conversations` | [`GET /v1/devices/{device}/chats`](https://wigwag.tesarg.com/api#chats_list) |
| `GET /session/history` | [`POST /v1/devices/{device}/chats/{chat}/history`](https://wigwag.tesarg.com/api#chats_load_history) |
| `POST /chat/archive` | [`POST /v1/devices/{device}/chats/{chat}/archive`](https://wigwag.tesarg.com/api#chats_archive)<br>[`DELETE /v1/devices/{device}/chats/{chat}/archive`](https://wigwag.tesarg.com/api#chats_unarchive) |
| `POST /chat/deletechat` | [`DELETE /v1/devices/{device}/chats/{chat}`](https://wigwag.tesarg.com/api#chats_delete) |
| `POST /chat/mute` | [`POST /v1/devices/{device}/chats/{chat}/mute`](https://wigwag.tesarg.com/api#chats_mute)<br>[`DELETE /v1/devices/{device}/chats/{chat}/mute`](https://wigwag.tesarg.com/api#chats_unmute) |
| `POST /chat/pinchat` | [`POST /v1/devices/{device}/chats/{chat}/pin`](https://wigwag.tesarg.com/api#chats_pin)<br>[`DELETE /v1/devices/{device}/chats/{chat}/pin`](https://wigwag.tesarg.com/api#chats_unpin) |
| `POST /chat/presence` | [`POST /v1/devices/{device}/chats/{chat}/typing`](https://wigwag.tesarg.com/api#chats_typing) |
| `POST /chat/unread` | [`POST /v1/devices/{device}/chats/{chat}/unread`](https://wigwag.tesarg.com/api#chats_unread)<br>[`DELETE /v1/devices/{device}/chats/{chat}/unread`](https://wigwag.tesarg.com/api#chats_read) |

## Contacts

| WuzAPI | Wigwag |
| --- | --- |
| `GET /user/blocklist` | [`GET /v1/devices/{device}/blocks`](https://wigwag.tesarg.com/api#contacts_blocked) |
| `GET /user/contacts` | [`GET /v1/devices/{device}/contacts`](https://wigwag.tesarg.com/api#contacts_list) |
| `GET /user/lid/{jid}` | [`POST /v1/devices/{device}/contacts/check`](https://wigwag.tesarg.com/api#contacts_check) |
| `GET /user/pn/{lid}` | [`GET /v1/devices/{device}/contacts/{contact}/info`](https://wigwag.tesarg.com/api#contacts_info) |
| `POST /user/avatar` | [`GET /v1/devices/{device}/contacts/{contact}/picture`](https://wigwag.tesarg.com/api#contacts_picture) |
| `POST /user/block` | [`POST /v1/devices/{device}/contacts/{contact}/block`](https://wigwag.tesarg.com/api#contacts_block) |
| `POST /user/check` | [`POST /v1/devices/{device}/contacts/check`](https://wigwag.tesarg.com/api#contacts_check) |
| `POST /user/info` | [`GET /v1/devices/{device}/contacts/{contact}/info`](https://wigwag.tesarg.com/api#contacts_info) |
| `POST /user/presence/subscribe` | [`POST /v1/devices/{device}/contacts/{contact}/watch`](https://wigwag.tesarg.com/api#contacts_watch) |
| `POST /user/unblock` | [`DELETE /v1/devices/{device}/contacts/{contact}/block`](https://wigwag.tesarg.com/api#contacts_unblock) |

## Groups

| WuzAPI | Wigwag |
| --- | --- |
| `GET /group/info` | [`GET /v1/devices/{device}/groups/{group}`](https://wigwag.tesarg.com/api#groups_get) |
| `GET /group/invitelink` | [`GET /v1/devices/{device}/groups/{group}/invite`](https://wigwag.tesarg.com/api#groups_invite)<br>[`POST /v1/devices/{device}/groups/{group}/invite/reset`](https://wigwag.tesarg.com/api#groups_reset_invite) |
| `GET /group/list` | [`GET /v1/devices/{device}/groups`](https://wigwag.tesarg.com/api#groups_list) |
| `GET /group/members/export` | [`GET /v1/devices/{device}/groups/{group}/members.csv`](https://wigwag.tesarg.com/api#groups_members_file) |
| `GET /group/requestparticipants` | [`GET /v1/devices/{device}/groups/{group}/requests`](https://wigwag.tesarg.com/api#groups_requests) |
| `POST /group/announce` | [`PATCH /v1/devices/{device}/groups/{group}/settings`](https://wigwag.tesarg.com/api#groups_settings) |
| `POST /group/create` | [`POST /v1/devices/{device}/groups`](https://wigwag.tesarg.com/api#groups_create) |
| `POST /group/ephemeral` | [`PATCH /v1/devices/{device}/groups/{group}/settings`](https://wigwag.tesarg.com/api#groups_settings) |
| `POST /group/inviteinfo` | [`GET /v1/devices/{device}/groups/preview`](https://wigwag.tesarg.com/api#groups_preview) |
| `POST /group/join` | [`POST /v1/devices/{device}/groups/join`](https://wigwag.tesarg.com/api#groups_join) |
| `POST /group/joinapprovalmode` | [`PATCH /v1/devices/{device}/groups/{group}/settings`](https://wigwag.tesarg.com/api#groups_settings) |
| `POST /group/leave` | [`POST /v1/devices/{device}/groups/{group}/leave`](https://wigwag.tesarg.com/api#groups_leave) |
| `POST /group/locked` | [`PATCH /v1/devices/{device}/groups/{group}/settings`](https://wigwag.tesarg.com/api#groups_settings) |
| `POST /group/memberaddmode` | [`PATCH /v1/devices/{device}/groups/{group}/settings`](https://wigwag.tesarg.com/api#groups_settings) |
| `POST /group/name` | [`PUT /v1/devices/{device}/groups/{group}/name`](https://wigwag.tesarg.com/api#groups_rename) |
| `POST /group/photo` | [`PUT /v1/devices/{device}/groups/{group}/picture`](https://wigwag.tesarg.com/api#groups_set_picture) |
| `POST /group/photo/remove` | [`DELETE /v1/devices/{device}/groups/{group}/picture`](https://wigwag.tesarg.com/api#groups_remove_picture) |
| `POST /group/topic` | [`PUT /v1/devices/{device}/groups/{group}/description`](https://wigwag.tesarg.com/api#groups_describe) |
| `POST /group/updateparticipants` | [`POST /v1/devices/{device}/groups/{group}/participants`](https://wigwag.tesarg.com/api#groups_add)<br>[`POST /v1/devices/{device}/groups/{group}/participants/remove`](https://wigwag.tesarg.com/api#groups_remove)<br>[`POST /v1/devices/{device}/groups/{group}/participants/promote`](https://wigwag.tesarg.com/api#groups_promote)<br>[`POST /v1/devices/{device}/groups/{group}/participants/demote`](https://wigwag.tesarg.com/api#groups_demote) |
| `POST /group/updaterequestparticipants` | [`POST /v1/devices/{device}/groups/{group}/requests/approve`](https://wigwag.tesarg.com/api#groups_approve)<br>[`POST /v1/devices/{device}/groups/{group}/requests/reject`](https://wigwag.tesarg.com/api#groups_reject) |

## Communities

| WuzAPI | Wigwag |
| --- | --- |
| `GET /community/list` | [`GET /v1/devices/{device}/communities`](https://wigwag.tesarg.com/api#communities_list) |
| `GET /community/participants` | [`GET /v1/devices/{device}/communities/{community}/participants`](https://wigwag.tesarg.com/api#communities_participants) |
| `GET /community/subgroups` | [`GET /v1/devices/{device}/communities/{community}/groups`](https://wigwag.tesarg.com/api#communities_groups) |
| `POST /community/link` | [`POST /v1/devices/{device}/communities/{community}/groups`](https://wigwag.tesarg.com/api#communities_link) |
| `POST /community/unlink` | [`POST /v1/devices/{device}/communities/{community}/groups/unlink`](https://wigwag.tesarg.com/api#communities_unlink) |

## Channels

| WuzAPI | Wigwag |
| --- | --- |
| `GET /newsletter/info` | [`GET /v1/devices/{device}/channels/{channel}`](https://wigwag.tesarg.com/api#channels_get) |
| `GET /newsletter/list` | [`GET /v1/devices/{device}/channels`](https://wigwag.tesarg.com/api#channels_list) |
| `GET /newsletter/messages` | [`GET /v1/devices/{device}/channels/{channel}/messages`](https://wigwag.tesarg.com/api#channels_messages) |
| `GET /newsletter/updates` | [`GET /v1/devices/{device}/channels/{channel}/counts`](https://wigwag.tesarg.com/api#channels_counts) |
| `POST /newsletter/create` | [`POST /v1/devices/{device}/channels`](https://wigwag.tesarg.com/api#channels_create) |
| `POST /newsletter/join` | [`POST /v1/devices/{device}/channels/{channel}/follow`](https://wigwag.tesarg.com/api#channels_follow) |
| `POST /newsletter/leave` | [`DELETE /v1/devices/{device}/channels/{channel}/follow`](https://wigwag.tesarg.com/api#channels_unfollow) |
| `POST /newsletter/markviewed` | [`POST /v1/devices/{device}/channels/{channel}/seen`](https://wigwag.tesarg.com/api#channels_seen) |
| `POST /newsletter/mute` | [`POST /v1/devices/{device}/channels/{channel}/mute`](https://wigwag.tesarg.com/api#channels_mute)<br>[`DELETE /v1/devices/{device}/channels/{channel}/mute`](https://wigwag.tesarg.com/api#channels_unmute) |
| `POST /newsletter/react` | [`POST /v1/devices/{device}/channels/{channel}/messages/{server_id}/reaction`](https://wigwag.tesarg.com/api#channels_react) |
| `POST /newsletter/subscribe` | [`POST /v1/devices/{device}/channels/{channel}/live`](https://wigwag.tesarg.com/api#channels_live) |

## Calls

| WuzAPI | Wigwag |
| --- | --- |
| `POST /call/reject` | [`POST /v1/devices/{device}/calls/{call}/reject`](https://wigwag.tesarg.com/api#calls_reject) |

## Labels

| WuzAPI | Wigwag |
| --- | --- |
| `POST /labels/chat` | [`POST /v1/devices/{device}/labels/{label}/chats/{chat}`](https://wigwag.tesarg.com/api#labels_add)<br>[`DELETE /v1/devices/{device}/labels/{label}/chats/{chat}`](https://wigwag.tesarg.com/api#labels_take) |
| `POST /labels/edit` | [`PUT /v1/devices/{device}/labels/{label}`](https://wigwag.tesarg.com/api#labels_save)<br>[`DELETE /v1/devices/{device}/labels/{label}`](https://wigwag.tesarg.com/api#labels_delete) |
| `POST /labels/message` | [`POST /v1/devices/{device}/labels/{label}/messages/{id}`](https://wigwag.tesarg.com/api#labels_add_message) |

## Profile

| WuzAPI | Wigwag |
| --- | --- |
| `POST /status/set/text` | [`PUT /v1/devices/{device}/profile/about`](https://wigwag.tesarg.com/api#profile_set_about) |
| `POST /user/presence` | [`PUT /v1/devices/{device}/profile/presence`](https://wigwag.tesarg.com/api#profile_presence) |

## Privacy

| WuzAPI | Wigwag |
| --- | --- |
| `GET /user/privacy` | [`GET /v1/devices/{device}/privacy`](https://wigwag.tesarg.com/api#privacy_get) |
| `POST /user/privacy` | [`PUT /v1/devices/{device}/privacy/{setting}`](https://wigwag.tesarg.com/api#privacy_change) |

## Business and catalog

| WuzAPI | Wigwag |
| --- | --- |
| `POST /user/business-profile` | [`GET /v1/devices/{device}/business/{business}`](https://wigwag.tesarg.com/api#business_get) |

## Keys

| WuzAPI | Wigwag | Note |
| --- | --- | --- |
| `PUT /users/{id}` | [`PATCH /v1/keys/{id}`](https://wigwag.tesarg.com/api#keys_change)<br>[`POST /v1/keys`](https://wigwag.tesarg.com/api#keys_create)<br>[`DELETE /v1/keys/{id}`](https://wigwag.tesarg.com/api#keys_revoke) | A new secret is a new key, and the old one is revoked |

## Proxies

| WuzAPI | Wigwag |
| --- | --- |
| `DELETE /proxy-pool/{id}` | [`DELETE /v1/proxies/{proxy}`](https://wigwag.tesarg.com/api#proxies_remove) |
| `GET /proxy-pool` | [`GET /v1/proxies`](https://wigwag.tesarg.com/api#proxies_list) |
| `POST /proxy-pool` | [`POST /v1/proxies`](https://wigwag.tesarg.com/api#proxies_add) |
| `PUT /proxy-pool/{id}` | [`PUT /v1/proxies/{proxy}`](https://wigwag.tesarg.com/api#proxies_change) |

## Server

| WuzAPI | Wigwag |
| --- | --- |
| `GET /health` | `/health` |
