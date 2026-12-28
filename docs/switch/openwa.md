<!-- Made by scripts/routes.mjs from docs/switch/routes. Change the table there and run the script. -->

# From OpenWA to WavePost

[OpenWA](https://github.com/rmyndharis/OpenWA) has 208 routes. For 169 of them WavePost has an operation, and for 11 another way, such as an address or a command. The other 28 have [no counterpart](#no-counterpart-in-wavepost).

## At a glance

| | OpenWA | WavePost |
| --- | --- | --- |
| Version | 0.42 | 1.3 |
| Runs beside it | a browser, or none with the other engine | nothing |
| Works without registering online | yes | yes |
| A plain send after a crash | marked failed | goes out |
| Failed webhook | tries again, on disk | tries for hours, on disk |
| Signed webhooks | yes | yes |
| Limit on new chats | setting, refuses | on by default, waits |
| Send with an idempotency key | yes | yes |
| Memory at rest | 182 MB | 30 MB |
| First answer after a start | 1.6 s | 0.14 s |

How each line was read or measured stands in [the comparison](../comparison.md), with everything else the two can do.

**Your numbers move without a new QR code when they run on Baileys.** `wavepost move` reads them from OpenWA, with their chats, contacts and webhooks. With an engine that runs a browser each number needs one QR code, and the rest comes along. [How it goes](../move.md).

## Route by route

Counted: every route in its controllers, in version 0.42.0, commit e16fa52 of 2026-12-25. The WavePost side follows the main branch, so an operation can be newer than the last release.

**The 45 routes most apps use answer here under the address they have in OpenWA, behind `/openwa`** and are marked "same address" below. [What stays the same](../openwa.md). For the others:

Names of fields and the shape of an answer differ. Follow a link to see the fields. Where we know that a part is missing in WavePost, the note says so.
Found a mistake? [Open an issue](https://github.com/blackshrub/wavepost/issues/new) with the route, or correct [the table](routes/openwa.tsv).

## Numbers

| OpenWA | WavePost | Note |
| --- | --- | --- |
| `DELETE /api/sessions/{sessionId}` | Same address, or [`DELETE /v1/devices/{device}`](https://wavepost.dev/api#devices_delete) |  |
| `GET /api/sessions` | Same address, or [`GET /v1/devices`](https://wavepost.dev/api#devices_list) |  |
| `GET /api/sessions/stats/overview` | [`GET /v1/devices`](https://wavepost.dev/api#devices_list) |  |
| `GET /api/sessions/{sessionId}` | Same address, or [`GET /v1/devices/{device}`](https://wavepost.dev/api#devices_get) |  |
| `GET /api/sessions/{sessionId}/config` | [`GET /v1/devices/{device}/settings`](https://wavepost.dev/api#devices_settings) | The fields `link_previews` and `reconnect_tries` |
| `GET /api/sessions/{sessionId}/proxy` | [`GET /v1/devices/{device}/proxy`](https://wavepost.dev/api#devices_proxy) |  |
| `GET /api/sessions/{sessionId}/qr` | Same address, or [`GET /v1/devices/{device}/qr`](https://wavepost.dev/api#devices_qr) |  |
| `GET /api/stats/sessions/{sessionId}` | [`GET /v1/devices/{device}/stats`](https://wavepost.dev/api#devices_stats) |  |
| `PATCH /api/sessions/{sessionId}/config` | [`PATCH /v1/devices/{device}/settings`](https://wavepost.dev/api#devices_change_settings) | The fields `link_previews` and `reconnect_tries` |
| `PATCH /api/sessions/{sessionId}/proxy` | [`PUT /v1/devices/{device}/proxy`](https://wavepost.dev/api#devices_set_proxy) |  |
| `POST /api/sessions` | Same address, or [`POST /v1/devices`](https://wavepost.dev/api#devices_create) |  |
| `POST /api/sessions/{sessionId}/force-kill` | [`POST /v1/devices/{device}/stop`](https://wavepost.dev/api#devices_stop) |  |
| `POST /api/sessions/{sessionId}/logout` | Same address, or [`POST /v1/devices/{device}/logout`](https://wavepost.dev/api#devices_logout) |  |
| `POST /api/sessions/{sessionId}/pairing-code` | Same address, or [`POST /v1/devices/{device}/pair-code`](https://wavepost.dev/api#devices_pair_code) |  |
| `POST /api/sessions/{sessionId}/start` | Same address, or [`POST /v1/devices/{device}/start`](https://wavepost.dev/api#devices_start) |  |
| `POST /api/sessions/{sessionId}/stop` | Same address, or [`POST /v1/devices/{device}/stop`](https://wavepost.dev/api#devices_stop) |  |

## Messages

| OpenWA | WavePost |
| --- | --- |
| `GET /api/search` | [`GET /v1/messages`](https://wavepost.dev/api#messages_everywhere) |
| `GET /api/sessions/{sessionId}/messages` | Same address, or [`GET /v1/devices/{device}/messages`](https://wavepost.dev/api#messages_list) |
| `GET /api/sessions/{sessionId}/messages/{chatId}/{messageId}/media` | [`GET /v1/devices/{device}/messages/{id}/file`](https://wavepost.dev/api#messages_file) |
| `GET /api/sessions/{sessionId}/messages/{chatId}/{messageId}/reactions` | [`GET /v1/devices/{device}/messages/{id}/reactions`](https://wavepost.dev/api#messages_reactions) |
| `GET /api/sessions/{sessionId}/messages/{chatId}/{messageId}/receipts` | [`GET /v1/devices/{device}/messages/{id}/receipts`](https://wavepost.dev/api#messages_receipts) |
| `GET /api/sessions/{sessionId}/status/{statusId}/media` | [`GET /v1/devices/{device}/messages/{id}/file`](https://wavepost.dev/api#messages_file) |
| `POST /api/sessions/{sessionId}/messages/click-button` | [`POST /v1/devices/{device}/messages/{id}/press`](https://wavepost.dev/api#messages_press) |
| `POST /api/sessions/{sessionId}/messages/delete` | Same address, or [`DELETE /v1/devices/{device}/messages/{id}`](https://wavepost.dev/api#messages_revoke)<br>[`POST /v1/devices/{device}/messages/{id}/delete-for-me`](https://wavepost.dev/api#messages_delete_for_me) |
| `POST /api/sessions/{sessionId}/messages/edit` | Same address, or [`PUT /v1/devices/{device}/messages/{id}`](https://wavepost.dev/api#messages_edit) |
| `POST /api/sessions/{sessionId}/messages/forward` | Same address, or [`POST /v1/devices/{device}/messages/{id}/forward`](https://wavepost.dev/api#messages_forward) |
| `POST /api/sessions/{sessionId}/messages/pin` | [`POST /v1/devices/{device}/messages/{id}/pin`](https://wavepost.dev/api#messages_pin) |
| `POST /api/sessions/{sessionId}/messages/react` | Same address, or [`PUT /v1/devices/{device}/messages/{id}/reaction`](https://wavepost.dev/api#messages_react)<br>[`DELETE /v1/devices/{device}/messages/{id}/reaction`](https://wavepost.dev/api#messages_unreact) |
| `POST /api/sessions/{sessionId}/messages/reply` | Same address, or [`POST /v1/devices/{device}/messages/text`](https://wavepost.dev/api#messages_send_text) |
| `POST /api/sessions/{sessionId}/messages/send-album` | [`POST /v1/devices/{device}/messages/album`](https://wavepost.dev/api#messages_send_album) |
| `POST /api/sessions/{sessionId}/messages/send-audio` | Same address, or [`POST /v1/devices/{device}/messages/audio`](https://wavepost.dev/api#messages_send_audio)<br>[`POST /v1/devices/{device}/messages/voice`](https://wavepost.dev/api#messages_send_voice) |
| `POST /api/sessions/{sessionId}/messages/send-contact` | Same address, or [`POST /v1/devices/{device}/messages/contacts`](https://wavepost.dev/api#messages_send_contacts) |
| `POST /api/sessions/{sessionId}/messages/send-document` | Same address, or [`POST /v1/devices/{device}/messages/document`](https://wavepost.dev/api#messages_send_document) |
| `POST /api/sessions/{sessionId}/messages/send-image` | Same address, or [`POST /v1/devices/{device}/messages/image`](https://wavepost.dev/api#messages_send_image) |
| `POST /api/sessions/{sessionId}/messages/send-location` | Same address, or [`POST /v1/devices/{device}/messages/location`](https://wavepost.dev/api#messages_send_location) |
| `POST /api/sessions/{sessionId}/messages/send-poll` | Same address, or [`POST /v1/devices/{device}/messages/poll`](https://wavepost.dev/api#messages_send_poll) |
| `POST /api/sessions/{sessionId}/messages/send-product` | [`POST /v1/devices/{device}/messages/product`](https://wavepost.dev/api#messages_send_product) |
| `POST /api/sessions/{sessionId}/messages/send-sticker` | Same address, or [`POST /v1/devices/{device}/messages/sticker`](https://wavepost.dev/api#messages_send_sticker) |
| `POST /api/sessions/{sessionId}/messages/send-text` | Same address, or [`POST /v1/devices/{device}/messages/text`](https://wavepost.dev/api#messages_send_text) |
| `POST /api/sessions/{sessionId}/messages/send-video` | Same address, or [`POST /v1/devices/{device}/messages/video`](https://wavepost.dev/api#messages_send_video) |
| `POST /api/sessions/{sessionId}/messages/star` | [`POST /v1/devices/{device}/messages/{id}/star`](https://wavepost.dev/api#messages_star)<br>[`DELETE /v1/devices/{device}/messages/{id}/star`](https://wavepost.dev/api#messages_unstar) |
| `POST /api/sessions/{sessionId}/messages/unpin` | [`DELETE /v1/devices/{device}/messages/{id}/pin`](https://wavepost.dev/api#messages_unpin) |
| `POST /api/sessions/{sessionId}/messages/vote-poll` | [`PUT /v1/devices/{device}/messages/{id}/vote`](https://wavepost.dev/api#messages_vote) |

## Chats

| OpenWA | WavePost |
| --- | --- |
| `DELETE /api/sessions/{sessionId}/chats/{chatId}/messages` | [`POST /v1/devices/{device}/chats/{chat}/clear`](https://wavepost.dev/api#chats_clear) |
| `GET /api/sessions/{sessionId}/chats` | Same address, or [`GET /v1/devices/{device}/chats`](https://wavepost.dev/api#chats_list) |
| `GET /api/sessions/{sessionId}/messages/{chatId}/history` | Same address, or [`POST /v1/devices/{device}/chats/{chat}/history`](https://wavepost.dev/api#chats_load_history)<br>[`GET /v1/devices/{device}/messages`](https://wavepost.dev/api#messages_list) |
| `POST /api/sessions/{sessionId}/chats/archive` | [`POST /v1/devices/{device}/chats/{chat}/archive`](https://wavepost.dev/api#chats_archive)<br>[`DELETE /v1/devices/{device}/chats/{chat}/archive`](https://wavepost.dev/api#chats_unarchive) |
| `POST /api/sessions/{sessionId}/chats/delete` | [`DELETE /v1/devices/{device}/chats/{chat}`](https://wavepost.dev/api#chats_delete) |
| `POST /api/sessions/{sessionId}/chats/mute` | [`POST /v1/devices/{device}/chats/{chat}/mute`](https://wavepost.dev/api#chats_mute)<br>[`DELETE /v1/devices/{device}/chats/{chat}/mute`](https://wavepost.dev/api#chats_unmute) |
| `POST /api/sessions/{sessionId}/chats/pin` | [`POST /v1/devices/{device}/chats/{chat}/pin`](https://wavepost.dev/api#chats_pin)<br>[`DELETE /v1/devices/{device}/chats/{chat}/pin`](https://wavepost.dev/api#chats_unpin) |
| `POST /api/sessions/{sessionId}/chats/read` | Same address, or [`DELETE /v1/devices/{device}/chats/{chat}/unread`](https://wavepost.dev/api#chats_read)<br>[`POST /v1/devices/{device}/messages/{id}/read`](https://wavepost.dev/api#messages_read) |
| `POST /api/sessions/{sessionId}/chats/typing` | Same address, or [`POST /v1/devices/{device}/chats/{chat}/typing`](https://wavepost.dev/api#chats_typing) |
| `POST /api/sessions/{sessionId}/chats/unread` | [`POST /v1/devices/{device}/chats/{chat}/unread`](https://wavepost.dev/api#chats_unread) |

## Contacts

| OpenWA | WavePost |
| --- | --- |
| `DELETE /api/sessions/{sessionId}/contacts/{contactId}` | [`DELETE /v1/devices/{device}/contacts/{contact}`](https://wavepost.dev/api#contacts_remove) |
| `DELETE /api/sessions/{sessionId}/contacts/{contactId}/block` | [`DELETE /v1/devices/{device}/contacts/{contact}/block`](https://wavepost.dev/api#contacts_unblock) |
| `GET /api/sessions/{sessionId}/contacts` | Same address, or [`GET /v1/devices/{device}/contacts`](https://wavepost.dev/api#contacts_list) |
| `GET /api/sessions/{sessionId}/contacts/blocked` | [`GET /v1/devices/{device}/blocks`](https://wavepost.dev/api#contacts_blocked) |
| `GET /api/sessions/{sessionId}/contacts/check/{number}` | Same address, or [`POST /v1/devices/{device}/contacts/check`](https://wavepost.dev/api#contacts_check) |
| `GET /api/sessions/{sessionId}/contacts/profile-pictures` | [`GET /v1/devices/{device}/contacts/{contact}/picture`](https://wavepost.dev/api#contacts_picture) |
| `GET /api/sessions/{sessionId}/contacts/{contactId}` | [`GET /v1/devices/{device}/contacts/{contact}`](https://wavepost.dev/api#contacts_get) |
| `GET /api/sessions/{sessionId}/contacts/{contactId}/phone` | [`GET /v1/devices/{device}/contacts/{contact}/info`](https://wavepost.dev/api#contacts_info) |
| `GET /api/sessions/{sessionId}/contacts/{contactId}/profile-picture` | Same address, or [`GET /v1/devices/{device}/contacts/{contact}/picture`](https://wavepost.dev/api#contacts_picture) |
| `GET /api/sessions/{sessionId}/contacts/{number}/lid` | [`POST /v1/devices/{device}/contacts/check`](https://wavepost.dev/api#contacts_check) |
| `GET /api/sessions/{sessionId}/presence/{chatId}` | [`GET /v1/devices/{device}/contacts/{contact}/presence`](https://wavepost.dev/api#contacts_presence) |
| `POST /api/sessions/{sessionId}/contacts/{contactId}/block` | [`POST /v1/devices/{device}/contacts/{contact}/block`](https://wavepost.dev/api#contacts_block) |
| `POST /api/sessions/{sessionId}/presence/subscribe` | [`POST /v1/devices/{device}/contacts/{contact}/watch`](https://wavepost.dev/api#contacts_watch) |
| `PUT /api/sessions/{sessionId}/contacts/{contactId}` | [`PUT /v1/devices/{device}/contacts/{contact}`](https://wavepost.dev/api#contacts_save) |

## Groups

| OpenWA | WavePost |
| --- | --- |
| `DELETE /api/sessions/{sessionId}/groups/{groupId}/participants` | Same address, or [`POST /v1/devices/{device}/groups/{group}/participants/remove`](https://wavepost.dev/api#groups_remove) |
| `DELETE /api/sessions/{sessionId}/groups/{groupId}/picture` | [`DELETE /v1/devices/{device}/groups/{group}/picture`](https://wavepost.dev/api#groups_remove_picture) |
| `GET /api/sessions/{sessionId}/groups` | Same address, or [`GET /v1/devices/{device}/groups`](https://wavepost.dev/api#groups_list) |
| `GET /api/sessions/{sessionId}/groups/join-info` | [`GET /v1/devices/{device}/groups/preview`](https://wavepost.dev/api#groups_preview) |
| `GET /api/sessions/{sessionId}/groups/{groupId}` | Same address, or [`GET /v1/devices/{device}/groups/{group}`](https://wavepost.dev/api#groups_get) |
| `GET /api/sessions/{sessionId}/groups/{groupId}/invite-code` | [`GET /v1/devices/{device}/groups/{group}/invite`](https://wavepost.dev/api#groups_invite) |
| `GET /api/sessions/{sessionId}/groups/{groupId}/membership-requests` | [`GET /v1/devices/{device}/groups/{group}/requests`](https://wavepost.dev/api#groups_requests) |
| `GET /api/sessions/{sessionId}/groups/{groupId}/picture` | [`GET /v1/devices/{device}/groups/{group}/picture`](https://wavepost.dev/api#groups_picture) |
| `GET /api/sessions/{sessionId}/groups/{groupId}/settings` | [`GET /v1/devices/{device}/groups/{group}`](https://wavepost.dev/api#groups_get) |
| `POST /api/sessions/{sessionId}/groups` | Same address, or [`POST /v1/devices/{device}/groups`](https://wavepost.dev/api#groups_create) |
| `POST /api/sessions/{sessionId}/groups/join` | [`POST /v1/devices/{device}/groups/join`](https://wavepost.dev/api#groups_join) |
| `POST /api/sessions/{sessionId}/groups/{groupId}/invite-code/revoke` | [`POST /v1/devices/{device}/groups/{group}/invite/reset`](https://wavepost.dev/api#groups_reset_invite) |
| `POST /api/sessions/{sessionId}/groups/{groupId}/leave` | [`POST /v1/devices/{device}/groups/{group}/leave`](https://wavepost.dev/api#groups_leave) |
| `POST /api/sessions/{sessionId}/groups/{groupId}/membership-requests/approve` | [`POST /v1/devices/{device}/groups/{group}/requests/approve`](https://wavepost.dev/api#groups_approve) |
| `POST /api/sessions/{sessionId}/groups/{groupId}/membership-requests/reject` | [`POST /v1/devices/{device}/groups/{group}/requests/reject`](https://wavepost.dev/api#groups_reject) |
| `POST /api/sessions/{sessionId}/groups/{groupId}/participants` | Same address, or [`POST /v1/devices/{device}/groups/{group}/participants`](https://wavepost.dev/api#groups_add) |
| `POST /api/sessions/{sessionId}/groups/{groupId}/participants/demote` | Same address, or [`POST /v1/devices/{device}/groups/{group}/participants/demote`](https://wavepost.dev/api#groups_demote) |
| `POST /api/sessions/{sessionId}/groups/{groupId}/participants/promote` | Same address, or [`POST /v1/devices/{device}/groups/{group}/participants/promote`](https://wavepost.dev/api#groups_promote) |
| `PUT /api/sessions/{sessionId}/groups/{groupId}/description` | [`PUT /v1/devices/{device}/groups/{group}/description`](https://wavepost.dev/api#groups_describe) |
| `PUT /api/sessions/{sessionId}/groups/{groupId}/member-label` | [`PUT /v1/devices/{device}/groups/{group}/member-label`](https://wavepost.dev/api#groups_member_label) |
| `PUT /api/sessions/{sessionId}/groups/{groupId}/picture` | [`PUT /v1/devices/{device}/groups/{group}/picture`](https://wavepost.dev/api#groups_set_picture) |
| `PUT /api/sessions/{sessionId}/groups/{groupId}/settings` | [`PATCH /v1/devices/{device}/groups/{group}/settings`](https://wavepost.dev/api#groups_settings) |
| `PUT /api/sessions/{sessionId}/groups/{groupId}/subject` | [`PUT /v1/devices/{device}/groups/{group}/name`](https://wavepost.dev/api#groups_rename) |

## Channels

| OpenWA | WavePost |
| --- | --- |
| `DELETE /api/sessions/{sessionId}/channels/{channelId}` | [`DELETE /v1/devices/{device}/channels/{channel}/follow`](https://wavepost.dev/api#channels_unfollow) |
| `GET /api/sessions/{sessionId}/channels` | [`GET /v1/devices/{device}/channels`](https://wavepost.dev/api#channels_list) |
| `GET /api/sessions/{sessionId}/channels/{channelId}` | [`GET /v1/devices/{device}/channels/{channel}`](https://wavepost.dev/api#channels_get) |
| `GET /api/sessions/{sessionId}/channels/{channelId}/messages` | [`GET /v1/devices/{device}/channels/{channel}/messages`](https://wavepost.dev/api#channels_messages) |
| `POST /api/sessions/{sessionId}/channels` | [`POST /v1/devices/{device}/channels`](https://wavepost.dev/api#channels_create) |
| `POST /api/sessions/{sessionId}/channels/subscribe` | [`POST /v1/devices/{device}/channels/{channel}/follow`](https://wavepost.dev/api#channels_follow) |
| `POST /api/sessions/{sessionId}/channels/{channelId}/admins/demote` | [`POST /v1/devices/{device}/channels/{channel}/admins/demote`](https://wavepost.dev/api#channels_demote) |
| `POST /api/sessions/{sessionId}/channels/{channelId}/delete` | [`DELETE /v1/devices/{device}/channels/{channel}`](https://wavepost.dev/api#channels_delete) |
| `POST /api/sessions/{sessionId}/channels/{channelId}/mute` | [`POST /v1/devices/{device}/channels/{channel}/mute`](https://wavepost.dev/api#channels_mute)<br>[`DELETE /v1/devices/{device}/channels/{channel}/mute`](https://wavepost.dev/api#channels_unmute) |
| `POST /api/sessions/{sessionId}/channels/{channelId}/owner/transfer` | [`POST /v1/devices/{device}/channels/{channel}/owner`](https://wavepost.dev/api#channels_transfer) |

## Status

| OpenWA | WavePost |
| --- | --- |
| `DELETE /api/sessions/{sessionId}/status/{id}` | [`DELETE /v1/devices/{device}/status/{id}`](https://wavepost.dev/api#status_delete) |
| `GET /api/sessions/{sessionId}/status` | [`GET /v1/devices/{device}/status`](https://wavepost.dev/api#status_list) |
| `GET /api/sessions/{sessionId}/status/{id}` | [`GET /v1/devices/{device}/status`](https://wavepost.dev/api#status_list) |
| `POST /api/sessions/{sessionId}/status/send-image` | [`POST /v1/devices/{device}/status/image`](https://wavepost.dev/api#status_post_image) |
| `POST /api/sessions/{sessionId}/status/send-text` | [`POST /v1/devices/{device}/status/text`](https://wavepost.dev/api#status_post_text) |
| `POST /api/sessions/{sessionId}/status/send-video` | [`POST /v1/devices/{device}/status/video`](https://wavepost.dev/api#status_post_video) |
| `POST /api/sessions/{sessionId}/status/send-voice` | [`POST /v1/devices/{device}/status/voice`](https://wavepost.dev/api#status_post_voice) |

## Calls

| OpenWA | WavePost |
| --- | --- |
| `POST /api/sessions/{sessionId}/calls/link` | [`POST /v1/devices/{device}/calls/link`](https://wavepost.dev/api#calls_link) |
| `POST /api/sessions/{sessionId}/calls/{callId}/reject` | [`POST /v1/devices/{device}/calls/{call}/reject`](https://wavepost.dev/api#calls_reject) |

## Labels

| OpenWA | WavePost |
| --- | --- |
| `DELETE /api/sessions/{sessionId}/labels/chat/{chatId}/{labelId}` | [`DELETE /v1/devices/{device}/labels/{label}/chats/{chat}`](https://wavepost.dev/api#labels_take) |
| `DELETE /api/sessions/{sessionId}/labels/{labelId}` | [`DELETE /v1/devices/{device}/labels/{label}`](https://wavepost.dev/api#labels_delete) |
| `GET /api/sessions/{sessionId}/labels` | [`GET /v1/devices/{device}/labels`](https://wavepost.dev/api#labels_list) |
| `GET /api/sessions/{sessionId}/labels/chat/{chatId}` | [`GET /v1/devices/{device}/labels`](https://wavepost.dev/api#labels_list) |
| `GET /api/sessions/{sessionId}/labels/{labelId}` | [`GET /v1/devices/{device}/labels`](https://wavepost.dev/api#labels_list) |
| `GET /api/sessions/{sessionId}/labels/{labelId}/chats` | [`GET /v1/devices/{device}/labels`](https://wavepost.dev/api#labels_list) |
| `POST /api/sessions/{sessionId}/labels/chat/{chatId}` | [`POST /v1/devices/{device}/labels/{label}/chats/{chat}`](https://wavepost.dev/api#labels_add) |
| `PUT /api/sessions/{sessionId}/labels/{labelId}` | [`PUT /v1/devices/{device}/labels/{label}`](https://wavepost.dev/api#labels_save) |

## Profile

| OpenWA | WavePost |
| --- | --- |
| `DELETE /api/sessions/{sessionId}/profile/picture` | [`DELETE /v1/devices/{device}/profile/picture`](https://wavepost.dev/api#profile_remove_picture) |
| `PUT /api/sessions/{sessionId}/presence` | [`PUT /v1/devices/{device}/profile/presence`](https://wavepost.dev/api#profile_presence) |
| `PUT /api/sessions/{sessionId}/profile/name` | [`PUT /v1/devices/{device}/profile/name`](https://wavepost.dev/api#profile_set_name) |
| `PUT /api/sessions/{sessionId}/profile/picture` | [`PUT /v1/devices/{device}/profile/picture`](https://wavepost.dev/api#profile_set_picture) |
| `PUT /api/sessions/{sessionId}/profile/status` | [`PUT /v1/devices/{device}/profile/about`](https://wavepost.dev/api#profile_set_about) |

## Business and catalog

| OpenWA | WavePost |
| --- | --- |
| `GET /api/sessions/{sessionId}/catalog` | [`GET /v1/devices/{device}/business/{business}/products`](https://wavepost.dev/api#business_products) |
| `GET /api/sessions/{sessionId}/catalog/products` | [`GET /v1/devices/{device}/business/{business}/products`](https://wavepost.dev/api#business_products) |
| `GET /api/sessions/{sessionId}/catalog/products/{productId}` | [`GET /v1/devices/{device}/business/{business}/products`](https://wavepost.dev/api#business_products) |

## Webhooks

| OpenWA | WavePost |
| --- | --- |
| `DELETE /api/sessions/{sessionId}/webhooks/{id}` | Same address, or [`DELETE /v1/webhooks/{id}`](https://wavepost.dev/api#webhooks_delete) |
| `GET /api/sessions/{sessionId}/webhooks` | Same address, or [`GET /v1/webhooks`](https://wavepost.dev/api#webhooks_list) |
| `GET /api/sessions/{sessionId}/webhooks/{id}` | Same address, or [`GET /v1/webhooks/{id}`](https://wavepost.dev/api#webhooks_get) |
| `GET /api/webhooks` | [`GET /v1/webhooks`](https://wavepost.dev/api#webhooks_list) |
| `GET /api/webhooks/delivery-failures` | [`GET /v1/webhooks/{id}/deliveries`](https://wavepost.dev/api#webhooks_deliveries) |
| `POST /api/sessions/{sessionId}/webhooks` | Same address, or [`POST /v1/webhooks`](https://wavepost.dev/api#webhooks_create) |
| `POST /api/sessions/{sessionId}/webhooks/{id}/test` | Same address, or [`POST /v1/webhooks/{id}/test`](https://wavepost.dev/api#webhooks_test) |
| `POST /api/webhooks/delivery-failures/redrive` | [`POST /v1/webhooks/{id}/resend`](https://wavepost.dev/api#webhooks_resend_failed) |
| `PUT /api/sessions/{sessionId}/webhooks/{id}` | Same address, or [`PATCH /v1/webhooks/{id}`](https://wavepost.dev/api#webhooks_update) |

## Blasts

| OpenWA | WavePost |
| --- | --- |
| `GET /api/sessions/{sessionId}/messages/batch/{batchId}` | [`GET /v1/devices/{device}/blasts/{id}`](https://wavepost.dev/api#blasts_get) |
| `POST /api/sessions/{sessionId}/messages/batch/{batchId}/cancel` | [`POST /v1/devices/{device}/blasts/{id}/cancel`](https://wavepost.dev/api#blasts_cancel) |
| `POST /api/sessions/{sessionId}/messages/send-bulk` | [`POST /v1/devices/{device}/blasts`](https://wavepost.dev/api#blasts_create)<br>[`POST /v1/devices/{device}/messages`](https://wavepost.dev/api#messages_send) |

## Templates

| OpenWA | WavePost |
| --- | --- |
| `DELETE /api/sessions/{sessionId}/templates/{id}` | [`DELETE /v1/templates/{id}`](https://wavepost.dev/api#templates_delete) |
| `GET /api/sessions/{sessionId}/templates` | [`GET /v1/templates`](https://wavepost.dev/api#templates_list) |
| `GET /api/sessions/{sessionId}/templates/{id}` | [`GET /v1/templates/{id}`](https://wavepost.dev/api#templates_get) |
| `POST /api/sessions/{sessionId}/messages/send-template` | [`POST /v1/devices/{device}/templates/{template}/send`](https://wavepost.dev/api#templates_send) |
| `POST /api/sessions/{sessionId}/templates` | [`PUT /v1/templates/{id}`](https://wavepost.dev/api#templates_save) |
| `PUT /api/sessions/{sessionId}/templates/{id}` | [`PUT /v1/templates/{id}`](https://wavepost.dev/api#templates_save) |

## Rules

| OpenWA | WavePost |
| --- | --- |
| `DELETE /api/sessions/{sessionId}/automation-rules/{ruleId}` | [`DELETE /v1/devices/{device}/rules/{id}`](https://wavepost.dev/api#rules_delete) |
| `GET /api/sessions/{sessionId}/automation-rules` | [`GET /v1/devices/{device}/rules`](https://wavepost.dev/api#rules_list) |
| `GET /api/sessions/{sessionId}/automation-rules/{ruleId}` | [`GET /v1/devices/{device}/rules/{id}`](https://wavepost.dev/api#rules_get) |
| `POST /api/sessions/{sessionId}/automation-rules` | [`POST /v1/devices/{device}/rules`](https://wavepost.dev/api#rules_create) |
| `PUT /api/sessions/{sessionId}/automation-rules/{ruleId}` | [`PATCH /v1/devices/{device}/rules/{id}`](https://wavepost.dev/api#rules_update) |

## Files

| OpenWA | WavePost |
| --- | --- |
| `POST /api/sessions/{sessionId}/media/convert/video` | [`POST /v1/media/convert`](https://wavepost.dev/api#media_convert) |
| `POST /api/sessions/{sessionId}/media/convert/voice` | [`POST /v1/media/convert`](https://wavepost.dev/api#media_convert) |

## Keys

| OpenWA | WavePost |
| --- | --- |
| `DELETE /api/auth/api-keys/{id}` | [`DELETE /v1/keys/{id}`](https://wavepost.dev/api#keys_revoke) |
| `GET /api/auth/api-keys` | [`GET /v1/keys`](https://wavepost.dev/api#keys_list) |
| `GET /api/auth/api-keys/{id}` | [`GET /v1/keys`](https://wavepost.dev/api#keys_list) |
| `POST /api/auth/api-keys` | [`POST /v1/keys`](https://wavepost.dev/api#keys_create) |
| `POST /api/auth/api-keys/{id}/revoke` | [`DELETE /v1/keys/{id}`](https://wavepost.dev/api#keys_revoke) |
| `PUT /api/auth/api-keys/{id}` | [`PATCH /v1/keys/{id}`](https://wavepost.dev/api#keys_change) |

## Server

| OpenWA | WavePost | Note |
| --- | --- | --- |
| `DELETE /api/auth/session` | `/v1/session` |  |
| `GET /api/audit` | [`GET /v1/server/audit`](https://wavepost.dev/api#server_audit) |  |
| `GET /api/auth/session` | `/v1/session` |  |
| `GET /api/health` | Same address, or `/health` |  |
| `GET /api/health/live` | `/health` |  |
| `GET /api/health/ready` | [`GET /v1/server/health`](https://wavepost.dev/api#server_health) |  |
| `GET /api/infra/config` | [`GET /v1/server/settings`](https://wavepost.dev/api#server_settings) |  |
| `GET /api/infra/export-data` | `wavepost backup` |  |
| `GET /api/infra/health` | [`GET /v1/server/health`](https://wavepost.dev/api#server_health) |  |
| `GET /api/infra/status` | [`GET /v1/server/health`](https://wavepost.dev/api#server_health) |  |
| `GET /api/infra/storage/export` | `wavepost backup` |  |
| `GET /api/infra/storage/files/count` | [`GET /v1/server/metrics`](https://wavepost.dev/api#server_metrics) | The figure `system.files` |
| `GET /api/infra/update-check` | [`GET /v1/server`](https://wavepost.dev/api#server_info) |  |
| `GET /api/metrics` | `/metrics` |  |
| `GET /api/sessions/{sessionId}/media/convert` | [`GET /v1/server`](https://wavepost.dev/api#server_info) | The field `can_convert` |
| `GET /api/settings` | [`GET /v1/server/settings`](https://wavepost.dev/api#server_settings) |  |
| `GET /api/stats/messages` | [`GET /v1/server/stats`](https://wavepost.dev/api#server_stats) |  |
| `GET /api/stats/overview` | [`GET /v1/server/metrics`](https://wavepost.dev/api#server_metrics) |  |
| `POST /api/auth/session` | `/v1/session` |  |
| `POST /api/auth/validate` | `/v1/session` |  |
| `POST /api/infra/import-data` | `wavepost restore` |  |
| `POST /api/infra/restart` | [`POST /v1/server/restart`](https://wavepost.dev/api#server_restart) |  |
| `POST /api/infra/storage/import` | `wavepost restore` |  |
| `PUT /api/infra/config` | [`PATCH /v1/server/settings`](https://wavepost.dev/api#server_change_settings) |  |

## No counterpart in WavePost

WavePost has nothing like these routes. Do you use a plugin of OpenWA? See whether a webhook or a bot can do its work before you switch.

| OpenWA | What it is |
| --- | --- |
| `DELETE /api/ingress/{pluginId}/{instanceId}/{path}` | Address through which its plugins receive webhooks |
| `DELETE /api/integration/plugins/{pluginId}/instances/{instanceId}` | Settings of one instance in its plugin loader |
| `DELETE /api/plugins/{id}` | Part of its plugin loader |
| `GET /api/infra/engines` | Lists the two WhatsApp libraries it can run on |
| `GET /api/infra/engines/current` | Says which of its two WhatsApp libraries runs |
| `GET /api/ingress/{pluginId}/{instanceId}/{path}` | Address through which its plugins receive webhooks |
| `GET /api/integration/plugins/{pluginId}/instances` | Instances in its plugin loader |
| `GET /api/integration/plugins/{pluginId}/instances/{instanceId}` | One instance in its plugin loader |
| `GET /api/plugins` | Part of its plugin loader |
| `GET /api/plugins/catalog` | List of plugins for its plugin loader |
| `GET /api/plugins/{id}` | Part of its plugin loader |
| `GET /api/plugins/{id}/config-ui` | Settings page of a plugin |
| `GET /api/plugins/{id}/health` | State of a plugin |
| `PATCH /api/ingress/{pluginId}/{instanceId}/{path}` | Address through which its plugins receive webhooks |
| `PATCH /api/integration/plugins/{pluginId}/instances/{instanceId}` | Settings of one instance in its plugin loader |
| `POST /api/ingress/{pluginId}/{instanceId}/{path}` | Address through which its plugins receive webhooks |
| `POST /api/integration/instances/{pluginId}/{instanceId}/redrive` | Repeats what a plugin instance did not take |
| `POST /api/integration/plugins/{pluginId}/instances` | Instances in its plugin loader |
| `POST /api/integration/plugins/{pluginId}/instances/{instanceId}/regenerate-secret` | Secret of a plugin instance |
| `POST /api/plugins/install` | Part of its plugin loader |
| `POST /api/plugins/install-url` | Part of its plugin loader |
| `POST /api/plugins/{id}/disable` | Part of its plugin loader |
| `POST /api/plugins/{id}/enable` | Part of its plugin loader |
| `POST /api/plugins/{id}/update` | Part of its plugin loader |
| `PUT /api/ingress/{pluginId}/{instanceId}/{path}` | Address through which its plugins receive webhooks |
| `PUT /api/plugins/{id}/config` | Settings of a plugin |
| `PUT /api/plugins/{id}/config/{sessionId}` | Settings of a plugin for one number |
| `PUT /api/plugins/{id}/sessions` | Which numbers a plugin works for |
