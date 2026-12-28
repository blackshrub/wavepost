<!-- Made by scripts/routes.mjs from docs/switch/routes. Change the table there and run the script. -->

# From WuzAPI to WavePost

[WuzAPI](https://github.com/asternic/wuzapi) has 131 routes. For 130 of them WavePost has an operation, and for 1 another way, such as an address or a command.

## At a glance

| | WuzAPI | WavePost |
| --- | --- | --- |
| Version | 1.1 | 1.3 |
| Runs beside it | nothing | nothing |
| Works without registering online | yes | yes |
| A plain send after a crash | lost | goes out |
| Failed webhook | 2 tries, then a file or queue | tries for hours, on disk |
| Signed webhooks | yes | yes |
| Limit on new chats | no | on by default, waits |
| Send with an idempotency key | no | yes |
| Memory at rest | 28 MB | 30 MB |
| First answer after a start | 0.14 s | 0.14 s |

How each line was read or measured stands in [the comparison](../comparison.md), with everything else the two can do.

**Your numbers move without a new QR code.** `wavepost move` reads them from WuzAPI, with their chats, contacts and webhooks. [How it goes](../move.md).

## Route by route

Counted: every route in its route file, in commit a44a408 of 2026-12-22. The WavePost side follows the main branch, so an operation can be newer than the last release.

**The 72 routes most apps use answer here under the address they have in WuzAPI** and are marked "same address" below. [What stays the same](../wuzapi.md). For the others:

Names of fields and the shape of an answer differ. Follow a link to see the fields. Where we know that a part is missing in WavePost, the note says so.
Found a mistake? [Open an issue](https://github.com/blackshrub/wavepost/issues/new) with the route, or correct [the table](routes/wuzapi.tsv).

## Numbers

| WuzAPI | WavePost | Note |
| --- | --- | --- |
| `DELETE /session/hmac/config` | Same address, or [`PATCH /v1/devices/{device}/webhook`](https://wavepost.dev/api#devices_set_webhook) |  |
| `DELETE /session/s3/config` | [`DELETE /v1/devices/{device}/bucket`](https://wavepost.dev/api#devices_remove_bucket) |  |
| `DELETE /users/{id}` | [`DELETE /v1/devices/{device}`](https://wavepost.dev/api#devices_delete) |  |
| `DELETE /users/{id}/full` | [`DELETE /v1/devices/{device}`](https://wavepost.dev/api#devices_delete) |  |
| `DELETE /users/{id}/preserve-devices` | [`DELETE /v1/devices/{device}`](https://wavepost.dev/api#devices_delete) | The field `keep_link` |
| `DELETE /webhook` | Same address, or [`PATCH /v1/devices/{device}/webhook`](https://wavepost.dev/api#devices_set_webhook) |  |
| `GET /group/stats` | [`GET /v1/devices/{device}/stats`](https://wavepost.dev/api#devices_stats) |  |
| `GET /session/hmac/config` | Same address, or [`GET /v1/devices/{device}/webhook`](https://wavepost.dev/api#devices_webhook) |  |
| `GET /session/passkey-status` | [`GET /v1/devices/{device}/passkey`](https://wavepost.dev/api#devices_passkey) |  |
| `GET /session/qr` | Same address, or [`GET /v1/devices/{device}/qr`](https://wavepost.dev/api#devices_qr) |  |
| `GET /session/s3/config` | [`GET /v1/devices/{device}/bucket`](https://wavepost.dev/api#devices_bucket) |  |
| `GET /session/status` | Same address, or [`GET /v1/devices/{device}`](https://wavepost.dev/api#devices_get) |  |
| `GET /users` | [`GET /v1/devices`](https://wavepost.dev/api#devices_list) |  |
| `GET /users/{id}` | [`GET /v1/devices/{device}`](https://wavepost.dev/api#devices_get) |  |
| `GET /webhook` | Same address, or [`GET /v1/devices/{device}/webhook`](https://wavepost.dev/api#devices_webhook) |  |
| `POST /session/appstate/reset` | [`POST /v1/devices/{device}/resync`](https://wavepost.dev/api#devices_resync) |  |
| `POST /session/connect` | Same address, or [`POST /v1/devices/{device}/start`](https://wavepost.dev/api#devices_start) |  |
| `POST /session/disconnect` | Same address, or [`POST /v1/devices/{device}/stop`](https://wavepost.dev/api#devices_stop) |  |
| `POST /session/history` | [`PATCH /v1/devices/{device}/settings`](https://wavepost.dev/api#devices_change_settings) | The field `keep_per_chat` |
| `POST /session/hmac/config` | Same address, or [`PATCH /v1/devices/{device}/webhook`](https://wavepost.dev/api#devices_set_webhook) |  |
| `POST /session/logout` | Same address, or [`POST /v1/devices/{device}/logout`](https://wavepost.dev/api#devices_logout) |  |
| `POST /session/pairphone` | Same address, or [`POST /v1/devices/{device}/pair-code`](https://wavepost.dev/api#devices_pair_code) |  |
| `POST /session/passkey-confirm` | [`POST /v1/devices/{device}/passkey/confirm`](https://wavepost.dev/api#devices_confirm_passkey) |  |
| `POST /session/passkey-response` | [`POST /v1/devices/{device}/passkey`](https://wavepost.dev/api#devices_answer_passkey) |  |
| `POST /session/proxy` | Same address, or [`PUT /v1/devices/{device}/proxy`](https://wavepost.dev/api#devices_set_proxy) |  |
| `POST /session/s3/config` | [`PUT /v1/devices/{device}/bucket`](https://wavepost.dev/api#devices_set_bucket) |  |
| `POST /session/s3/test` | [`POST /v1/devices/{device}/bucket/test`](https://wavepost.dev/api#devices_test_bucket) |  |
| `POST /users` | [`POST /v1/devices`](https://wavepost.dev/api#devices_create)<br>[`POST /v1/keys`](https://wavepost.dev/api#keys_create) |  |
| `POST /users/{id}/proxy-pool/release` | [`PUT /v1/devices/{device}/proxy`](https://wavepost.dev/api#devices_set_proxy) |  |
| `POST /webhook` | Same address, or [`PATCH /v1/devices/{device}/webhook`](https://wavepost.dev/api#devices_set_webhook) |  |
| `PUT /webhook` | Same address, or [`PATCH /v1/devices/{device}/webhook`](https://wavepost.dev/api#devices_set_webhook) |  |

## Messages

| WuzAPI | WavePost |
| --- | --- |
| `GET /chat/history` | Same address, or [`GET /v1/devices/{device}/messages`](https://wavepost.dev/api#messages_list) |
| `GET /chat/messages` | [`GET /v1/devices/{device}/messages`](https://wavepost.dev/api#messages_list) |
| `POST /chat/delete` | Same address, or [`DELETE /v1/devices/{device}/messages/{id}`](https://wavepost.dev/api#messages_revoke) |
| `POST /chat/downloadaudio` | Same address, or [`GET /v1/devices/{device}/messages/{id}/file`](https://wavepost.dev/api#messages_file) |
| `POST /chat/downloaddocument` | Same address, or [`GET /v1/devices/{device}/messages/{id}/file`](https://wavepost.dev/api#messages_file) |
| `POST /chat/downloadimage` | Same address, or [`GET /v1/devices/{device}/messages/{id}/file`](https://wavepost.dev/api#messages_file) |
| `POST /chat/downloadsticker` | Same address, or [`GET /v1/devices/{device}/messages/{id}/file`](https://wavepost.dev/api#messages_file) |
| `POST /chat/downloadvideo` | Same address, or [`GET /v1/devices/{device}/messages/{id}/file`](https://wavepost.dev/api#messages_file) |
| `POST /chat/markplayed` | Same address, or [`POST /v1/devices/{device}/messages/{id}/played`](https://wavepost.dev/api#messages_played) |
| `POST /chat/markread` | Same address, or [`POST /v1/devices/{device}/messages/{id}/read`](https://wavepost.dev/api#messages_read) |
| `POST /chat/pin` | [`POST /v1/devices/{device}/messages/{id}/pin`](https://wavepost.dev/api#messages_pin)<br>[`DELETE /v1/devices/{device}/messages/{id}/pin`](https://wavepost.dev/api#messages_unpin) |
| `POST /chat/poll/vote` | [`PUT /v1/devices/{device}/messages/{id}/vote`](https://wavepost.dev/api#messages_vote) |
| `POST /chat/react` | Same address, or [`PUT /v1/devices/{device}/messages/{id}/reaction`](https://wavepost.dev/api#messages_react)<br>[`DELETE /v1/devices/{device}/messages/{id}/reaction`](https://wavepost.dev/api#messages_unreact) |
| `POST /chat/request-unavailable-message` | [`POST /v1/devices/{device}/messages/{id}/ask-again`](https://wavepost.dev/api#messages_ask_again) |
| `POST /chat/send/audio` | Same address, or [`POST /v1/devices/{device}/messages/audio`](https://wavepost.dev/api#messages_send_audio)<br>[`POST /v1/devices/{device}/messages/voice`](https://wavepost.dev/api#messages_send_voice) |
| `POST /chat/send/buttons` | Same address, or [`POST /v1/devices/{device}/messages/buttons`](https://wavepost.dev/api#messages_send_buttons) |
| `POST /chat/send/carousel` | [`POST /v1/devices/{device}/messages/carousel`](https://wavepost.dev/api#messages_send_carousel) |
| `POST /chat/send/contact` | Same address, or [`POST /v1/devices/{device}/messages/contacts`](https://wavepost.dev/api#messages_send_contacts) |
| `POST /chat/send/document` | Same address, or [`POST /v1/devices/{device}/messages/document`](https://wavepost.dev/api#messages_send_document) |
| `POST /chat/send/edit` | Same address, or [`PUT /v1/devices/{device}/messages/{id}`](https://wavepost.dev/api#messages_edit) |
| `POST /chat/send/image` | Same address, or [`POST /v1/devices/{device}/messages/image`](https://wavepost.dev/api#messages_send_image) |
| `POST /chat/send/list` | Same address, or [`POST /v1/devices/{device}/messages/list`](https://wavepost.dev/api#messages_send_list) |
| `POST /chat/send/location` | Same address, or [`POST /v1/devices/{device}/messages/location`](https://wavepost.dev/api#messages_send_location) |
| `POST /chat/send/poll` | Same address, or [`POST /v1/devices/{device}/messages/poll`](https://wavepost.dev/api#messages_send_poll) |
| `POST /chat/send/raw` | [`POST /v1/devices/{device}/messages/raw`](https://wavepost.dev/api#messages_send_raw) |
| `POST /chat/send/sticker` | Same address, or [`POST /v1/devices/{device}/messages/sticker`](https://wavepost.dev/api#messages_send_sticker) |
| `POST /chat/send/template` | [`POST /v1/devices/{device}/messages/buttons`](https://wavepost.dev/api#messages_send_buttons) |
| `POST /chat/send/text` | Same address, or [`POST /v1/devices/{device}/messages/text`](https://wavepost.dev/api#messages_send_text) |
| `POST /chat/send/video` | Same address, or [`POST /v1/devices/{device}/messages/video`](https://wavepost.dev/api#messages_send_video) |
| `POST /chat/send/voice` | Same address, or [`POST /v1/devices/{device}/messages/voice`](https://wavepost.dev/api#messages_send_voice) |
| `POST /chat/star` | [`POST /v1/devices/{device}/messages/{id}/star`](https://wavepost.dev/api#messages_star)<br>[`DELETE /v1/devices/{device}/messages/{id}/star`](https://wavepost.dev/api#messages_unstar) |

## Chats

| WuzAPI | WavePost |
| --- | --- |
| `GET /chat/conversations` | [`GET /v1/devices/{device}/chats`](https://wavepost.dev/api#chats_list) |
| `GET /session/history` | [`POST /v1/devices/{device}/chats/{chat}/history`](https://wavepost.dev/api#chats_load_history) |
| `POST /chat/archive` | Same address, or [`POST /v1/devices/{device}/chats/{chat}/archive`](https://wavepost.dev/api#chats_archive)<br>[`DELETE /v1/devices/{device}/chats/{chat}/archive`](https://wavepost.dev/api#chats_unarchive) |
| `POST /chat/deletechat` | [`DELETE /v1/devices/{device}/chats/{chat}`](https://wavepost.dev/api#chats_delete) |
| `POST /chat/mute` | [`POST /v1/devices/{device}/chats/{chat}/mute`](https://wavepost.dev/api#chats_mute)<br>[`DELETE /v1/devices/{device}/chats/{chat}/mute`](https://wavepost.dev/api#chats_unmute) |
| `POST /chat/pinchat` | [`POST /v1/devices/{device}/chats/{chat}/pin`](https://wavepost.dev/api#chats_pin)<br>[`DELETE /v1/devices/{device}/chats/{chat}/pin`](https://wavepost.dev/api#chats_unpin) |
| `POST /chat/presence` | Same address, or [`POST /v1/devices/{device}/chats/{chat}/typing`](https://wavepost.dev/api#chats_typing) |
| `POST /chat/unread` | [`POST /v1/devices/{device}/chats/{chat}/unread`](https://wavepost.dev/api#chats_unread)<br>[`DELETE /v1/devices/{device}/chats/{chat}/unread`](https://wavepost.dev/api#chats_read) |

## Contacts

| WuzAPI | WavePost |
| --- | --- |
| `GET /user/blocklist` | Same address, or [`GET /v1/devices/{device}/blocks`](https://wavepost.dev/api#contacts_blocked) |
| `GET /user/contacts` | Same address, or [`GET /v1/devices/{device}/contacts`](https://wavepost.dev/api#contacts_list) |
| `GET /user/lid/{jid}` | Same address, or [`POST /v1/devices/{device}/contacts/check`](https://wavepost.dev/api#contacts_check) |
| `GET /user/pn/{lid}` | [`GET /v1/devices/{device}/contacts/{contact}/info`](https://wavepost.dev/api#contacts_info) |
| `POST /user/avatar` | Same address, or [`GET /v1/devices/{device}/contacts/{contact}/picture`](https://wavepost.dev/api#contacts_picture) |
| `POST /user/block` | Same address, or [`POST /v1/devices/{device}/contacts/{contact}/block`](https://wavepost.dev/api#contacts_block) |
| `POST /user/check` | Same address, or [`POST /v1/devices/{device}/contacts/check`](https://wavepost.dev/api#contacts_check) |
| `POST /user/info` | Same address, or [`GET /v1/devices/{device}/contacts/{contact}/info`](https://wavepost.dev/api#contacts_info) |
| `POST /user/presence/subscribe` | [`POST /v1/devices/{device}/contacts/{contact}/watch`](https://wavepost.dev/api#contacts_watch) |
| `POST /user/unblock` | Same address, or [`DELETE /v1/devices/{device}/contacts/{contact}/block`](https://wavepost.dev/api#contacts_unblock) |

## Groups

| WuzAPI | WavePost |
| --- | --- |
| `GET /group/info` | Same address, or [`GET /v1/devices/{device}/groups/{group}`](https://wavepost.dev/api#groups_get) |
| `GET /group/invitelink` | Same address, or [`GET /v1/devices/{device}/groups/{group}/invite`](https://wavepost.dev/api#groups_invite)<br>[`POST /v1/devices/{device}/groups/{group}/invite/reset`](https://wavepost.dev/api#groups_reset_invite) |
| `GET /group/list` | Same address, or [`GET /v1/devices/{device}/groups`](https://wavepost.dev/api#groups_list) |
| `GET /group/members/export` | [`GET /v1/devices/{device}/groups/{group}/members.csv`](https://wavepost.dev/api#groups_members_file) |
| `GET /group/requestparticipants` | [`GET /v1/devices/{device}/groups/{group}/requests`](https://wavepost.dev/api#groups_requests) |
| `POST /group/announce` | Same address, or [`PATCH /v1/devices/{device}/groups/{group}/settings`](https://wavepost.dev/api#groups_settings) |
| `POST /group/create` | Same address, or [`POST /v1/devices/{device}/groups`](https://wavepost.dev/api#groups_create) |
| `POST /group/ephemeral` | Same address, or [`PATCH /v1/devices/{device}/groups/{group}/settings`](https://wavepost.dev/api#groups_settings) |
| `POST /group/inviteinfo` | Same address, or [`GET /v1/devices/{device}/groups/preview`](https://wavepost.dev/api#groups_preview) |
| `POST /group/join` | Same address, or [`POST /v1/devices/{device}/groups/join`](https://wavepost.dev/api#groups_join) |
| `POST /group/joinapprovalmode` | [`PATCH /v1/devices/{device}/groups/{group}/settings`](https://wavepost.dev/api#groups_settings) |
| `POST /group/leave` | Same address, or [`POST /v1/devices/{device}/groups/{group}/leave`](https://wavepost.dev/api#groups_leave) |
| `POST /group/locked` | Same address, or [`PATCH /v1/devices/{device}/groups/{group}/settings`](https://wavepost.dev/api#groups_settings) |
| `POST /group/memberaddmode` | [`PATCH /v1/devices/{device}/groups/{group}/settings`](https://wavepost.dev/api#groups_settings) |
| `POST /group/name` | Same address, or [`PUT /v1/devices/{device}/groups/{group}/name`](https://wavepost.dev/api#groups_rename) |
| `POST /group/photo` | Same address, or [`PUT /v1/devices/{device}/groups/{group}/picture`](https://wavepost.dev/api#groups_set_picture) |
| `POST /group/photo/remove` | Same address, or [`DELETE /v1/devices/{device}/groups/{group}/picture`](https://wavepost.dev/api#groups_remove_picture) |
| `POST /group/topic` | Same address, or [`PUT /v1/devices/{device}/groups/{group}/description`](https://wavepost.dev/api#groups_describe) |
| `POST /group/updateparticipants` | Same address, or [`POST /v1/devices/{device}/groups/{group}/participants`](https://wavepost.dev/api#groups_add)<br>[`POST /v1/devices/{device}/groups/{group}/participants/remove`](https://wavepost.dev/api#groups_remove)<br>[`POST /v1/devices/{device}/groups/{group}/participants/promote`](https://wavepost.dev/api#groups_promote)<br>[`POST /v1/devices/{device}/groups/{group}/participants/demote`](https://wavepost.dev/api#groups_demote) |
| `POST /group/updaterequestparticipants` | [`POST /v1/devices/{device}/groups/{group}/requests/approve`](https://wavepost.dev/api#groups_approve)<br>[`POST /v1/devices/{device}/groups/{group}/requests/reject`](https://wavepost.dev/api#groups_reject) |

## Communities

| WuzAPI | WavePost |
| --- | --- |
| `GET /community/list` | [`GET /v1/devices/{device}/communities`](https://wavepost.dev/api#communities_list) |
| `GET /community/participants` | [`GET /v1/devices/{device}/communities/{community}/participants`](https://wavepost.dev/api#communities_participants) |
| `GET /community/subgroups` | [`GET /v1/devices/{device}/communities/{community}/groups`](https://wavepost.dev/api#communities_groups) |
| `POST /community/link` | [`POST /v1/devices/{device}/communities/{community}/groups`](https://wavepost.dev/api#communities_link) |
| `POST /community/unlink` | [`POST /v1/devices/{device}/communities/{community}/groups/unlink`](https://wavepost.dev/api#communities_unlink) |

## Channels

| WuzAPI | WavePost |
| --- | --- |
| `GET /newsletter/info` | [`GET /v1/devices/{device}/channels/{channel}`](https://wavepost.dev/api#channels_get) |
| `GET /newsletter/list` | [`GET /v1/devices/{device}/channels`](https://wavepost.dev/api#channels_list) |
| `GET /newsletter/messages` | [`GET /v1/devices/{device}/channels/{channel}/messages`](https://wavepost.dev/api#channels_messages) |
| `GET /newsletter/updates` | [`GET /v1/devices/{device}/channels/{channel}/counts`](https://wavepost.dev/api#channels_counts) |
| `POST /newsletter/create` | [`POST /v1/devices/{device}/channels`](https://wavepost.dev/api#channels_create) |
| `POST /newsletter/join` | [`POST /v1/devices/{device}/channels/{channel}/follow`](https://wavepost.dev/api#channels_follow) |
| `POST /newsletter/leave` | [`DELETE /v1/devices/{device}/channels/{channel}/follow`](https://wavepost.dev/api#channels_unfollow) |
| `POST /newsletter/markviewed` | [`POST /v1/devices/{device}/channels/{channel}/seen`](https://wavepost.dev/api#channels_seen) |
| `POST /newsletter/mute` | [`POST /v1/devices/{device}/channels/{channel}/mute`](https://wavepost.dev/api#channels_mute)<br>[`DELETE /v1/devices/{device}/channels/{channel}/mute`](https://wavepost.dev/api#channels_unmute) |
| `POST /newsletter/react` | [`POST /v1/devices/{device}/channels/{channel}/messages/{server_id}/reaction`](https://wavepost.dev/api#channels_react) |
| `POST /newsletter/subscribe` | [`POST /v1/devices/{device}/channels/{channel}/live`](https://wavepost.dev/api#channels_live) |

## Calls

| WuzAPI | WavePost |
| --- | --- |
| `POST /call/reject` | Same address, or [`POST /v1/devices/{device}/calls/{call}/reject`](https://wavepost.dev/api#calls_reject) |

## Labels

| WuzAPI | WavePost |
| --- | --- |
| `POST /labels/chat` | [`POST /v1/devices/{device}/labels/{label}/chats/{chat}`](https://wavepost.dev/api#labels_add)<br>[`DELETE /v1/devices/{device}/labels/{label}/chats/{chat}`](https://wavepost.dev/api#labels_take) |
| `POST /labels/edit` | [`PUT /v1/devices/{device}/labels/{label}`](https://wavepost.dev/api#labels_save)<br>[`DELETE /v1/devices/{device}/labels/{label}`](https://wavepost.dev/api#labels_delete) |
| `POST /labels/message` | [`POST /v1/devices/{device}/labels/{label}/messages/{id}`](https://wavepost.dev/api#labels_add_message) |

## Profile

| WuzAPI | WavePost |
| --- | --- |
| `POST /status/set/text` | Same address, or [`PUT /v1/devices/{device}/profile/about`](https://wavepost.dev/api#profile_set_about) |
| `POST /user/presence` | Same address, or [`PUT /v1/devices/{device}/profile/presence`](https://wavepost.dev/api#profile_presence) |

## Privacy

| WuzAPI | WavePost |
| --- | --- |
| `GET /user/privacy` | [`GET /v1/devices/{device}/privacy`](https://wavepost.dev/api#privacy_get) |
| `POST /user/privacy` | [`PUT /v1/devices/{device}/privacy/{setting}`](https://wavepost.dev/api#privacy_change) |

## Business and catalog

| WuzAPI | WavePost |
| --- | --- |
| `POST /user/business-profile` | [`GET /v1/devices/{device}/business/{business}`](https://wavepost.dev/api#business_get) |

## Keys

| WuzAPI | WavePost | Note |
| --- | --- | --- |
| `PUT /users/{id}` | [`PATCH /v1/keys/{id}`](https://wavepost.dev/api#keys_change)<br>[`POST /v1/keys`](https://wavepost.dev/api#keys_create)<br>[`DELETE /v1/keys/{id}`](https://wavepost.dev/api#keys_revoke) | A new secret is a new key, and the old one is revoked |

## Proxies

| WuzAPI | WavePost |
| --- | --- |
| `DELETE /proxy-pool/{id}` | [`DELETE /v1/proxies/{proxy}`](https://wavepost.dev/api#proxies_remove) |
| `GET /proxy-pool` | [`GET /v1/proxies`](https://wavepost.dev/api#proxies_list) |
| `POST /proxy-pool` | [`POST /v1/proxies`](https://wavepost.dev/api#proxies_add) |
| `PUT /proxy-pool/{id}` | [`PUT /v1/proxies/{proxy}`](https://wavepost.dev/api#proxies_change) |

## Server

| WuzAPI | WavePost |
| --- | --- |
| `GET /health` | `/health` |
