<!-- Made by scripts/routes.mjs from docs/switch/routes. Change the table there and run the script. -->

# From OpenWA to Wigwag

[OpenWA](https://github.com/rmyndharis/OpenWA) has 208 routes. For 169 of them Wigwag has an operation, and for 11 another way, such as an address or a command. The other 28 have [no counterpart](#no-counterpart-in-wigwag).

Counted: every route in its controllers, in version 0.42.0, commit e16fa52 of 2026-12-25. The Wigwag side follows the main branch, so an operation can be newer than the last release.

Names of fields and the shape of an answer differ. Follow a link to see the fields. Where we know that a part is missing in Wigwag, the note says so.
Found a mistake? [Open an issue](https://github.com/blackshrub/wigwag/issues/new) with the route, or correct [the table](routes/openwa.tsv).

## Numbers

| OpenWA | Wigwag | Note |
| --- | --- | --- |
| `DELETE /api/sessions/{sessionId}` | [`DELETE /v1/devices/{device}`](https://wigwag.tesarg.com/api#devices_delete) |  |
| `GET /api/sessions` | [`GET /v1/devices`](https://wigwag.tesarg.com/api#devices_list) |  |
| `GET /api/sessions/stats/overview` | [`GET /v1/devices`](https://wigwag.tesarg.com/api#devices_list) |  |
| `GET /api/sessions/{sessionId}` | [`GET /v1/devices/{device}`](https://wigwag.tesarg.com/api#devices_get) |  |
| `GET /api/sessions/{sessionId}/config` | [`GET /v1/devices/{device}/settings`](https://wigwag.tesarg.com/api#devices_settings) | The fields `link_previews` and `reconnect_tries` |
| `GET /api/sessions/{sessionId}/proxy` | [`GET /v1/devices/{device}/proxy`](https://wigwag.tesarg.com/api#devices_proxy) |  |
| `GET /api/sessions/{sessionId}/qr` | [`GET /v1/devices/{device}/qr`](https://wigwag.tesarg.com/api#devices_qr) |  |
| `GET /api/stats/sessions/{sessionId}` | [`GET /v1/devices/{device}/stats`](https://wigwag.tesarg.com/api#devices_stats) |  |
| `PATCH /api/sessions/{sessionId}/config` | [`PATCH /v1/devices/{device}/settings`](https://wigwag.tesarg.com/api#devices_change_settings) | The fields `link_previews` and `reconnect_tries` |
| `PATCH /api/sessions/{sessionId}/proxy` | [`PUT /v1/devices/{device}/proxy`](https://wigwag.tesarg.com/api#devices_set_proxy) |  |
| `POST /api/sessions` | [`POST /v1/devices`](https://wigwag.tesarg.com/api#devices_create) |  |
| `POST /api/sessions/{sessionId}/force-kill` | [`POST /v1/devices/{device}/stop`](https://wigwag.tesarg.com/api#devices_stop) |  |
| `POST /api/sessions/{sessionId}/logout` | [`POST /v1/devices/{device}/logout`](https://wigwag.tesarg.com/api#devices_logout) |  |
| `POST /api/sessions/{sessionId}/pairing-code` | [`POST /v1/devices/{device}/pair-code`](https://wigwag.tesarg.com/api#devices_pair_code) |  |
| `POST /api/sessions/{sessionId}/start` | [`POST /v1/devices/{device}/start`](https://wigwag.tesarg.com/api#devices_start) |  |
| `POST /api/sessions/{sessionId}/stop` | [`POST /v1/devices/{device}/stop`](https://wigwag.tesarg.com/api#devices_stop) |  |

## Messages

| OpenWA | Wigwag |
| --- | --- |
| `GET /api/search` | [`GET /v1/messages`](https://wigwag.tesarg.com/api#messages_everywhere) |
| `GET /api/sessions/{sessionId}/messages` | [`GET /v1/devices/{device}/messages`](https://wigwag.tesarg.com/api#messages_list) |
| `GET /api/sessions/{sessionId}/messages/{chatId}/{messageId}/media` | [`GET /v1/devices/{device}/messages/{id}/file`](https://wigwag.tesarg.com/api#messages_file) |
| `GET /api/sessions/{sessionId}/messages/{chatId}/{messageId}/reactions` | [`GET /v1/devices/{device}/messages/{id}/reactions`](https://wigwag.tesarg.com/api#messages_reactions) |
| `GET /api/sessions/{sessionId}/messages/{chatId}/{messageId}/receipts` | [`GET /v1/devices/{device}/messages/{id}/receipts`](https://wigwag.tesarg.com/api#messages_receipts) |
| `GET /api/sessions/{sessionId}/status/{statusId}/media` | [`GET /v1/devices/{device}/messages/{id}/file`](https://wigwag.tesarg.com/api#messages_file) |
| `POST /api/sessions/{sessionId}/messages/click-button` | [`POST /v1/devices/{device}/messages/{id}/press`](https://wigwag.tesarg.com/api#messages_press) |
| `POST /api/sessions/{sessionId}/messages/delete` | [`DELETE /v1/devices/{device}/messages/{id}`](https://wigwag.tesarg.com/api#messages_revoke)<br>[`POST /v1/devices/{device}/messages/{id}/delete-for-me`](https://wigwag.tesarg.com/api#messages_delete_for_me) |
| `POST /api/sessions/{sessionId}/messages/edit` | [`PUT /v1/devices/{device}/messages/{id}`](https://wigwag.tesarg.com/api#messages_edit) |
| `POST /api/sessions/{sessionId}/messages/forward` | [`POST /v1/devices/{device}/messages/{id}/forward`](https://wigwag.tesarg.com/api#messages_forward) |
| `POST /api/sessions/{sessionId}/messages/pin` | [`POST /v1/devices/{device}/messages/{id}/pin`](https://wigwag.tesarg.com/api#messages_pin) |
| `POST /api/sessions/{sessionId}/messages/react` | [`PUT /v1/devices/{device}/messages/{id}/reaction`](https://wigwag.tesarg.com/api#messages_react)<br>[`DELETE /v1/devices/{device}/messages/{id}/reaction`](https://wigwag.tesarg.com/api#messages_unreact) |
| `POST /api/sessions/{sessionId}/messages/reply` | [`POST /v1/devices/{device}/messages/text`](https://wigwag.tesarg.com/api#messages_send_text) |
| `POST /api/sessions/{sessionId}/messages/send-album` | [`POST /v1/devices/{device}/messages/album`](https://wigwag.tesarg.com/api#messages_send_album) |
| `POST /api/sessions/{sessionId}/messages/send-audio` | [`POST /v1/devices/{device}/messages/audio`](https://wigwag.tesarg.com/api#messages_send_audio)<br>[`POST /v1/devices/{device}/messages/voice`](https://wigwag.tesarg.com/api#messages_send_voice) |
| `POST /api/sessions/{sessionId}/messages/send-contact` | [`POST /v1/devices/{device}/messages/contacts`](https://wigwag.tesarg.com/api#messages_send_contacts) |
| `POST /api/sessions/{sessionId}/messages/send-document` | [`POST /v1/devices/{device}/messages/document`](https://wigwag.tesarg.com/api#messages_send_document) |
| `POST /api/sessions/{sessionId}/messages/send-image` | [`POST /v1/devices/{device}/messages/image`](https://wigwag.tesarg.com/api#messages_send_image) |
| `POST /api/sessions/{sessionId}/messages/send-location` | [`POST /v1/devices/{device}/messages/location`](https://wigwag.tesarg.com/api#messages_send_location) |
| `POST /api/sessions/{sessionId}/messages/send-poll` | [`POST /v1/devices/{device}/messages/poll`](https://wigwag.tesarg.com/api#messages_send_poll) |
| `POST /api/sessions/{sessionId}/messages/send-product` | [`POST /v1/devices/{device}/messages/product`](https://wigwag.tesarg.com/api#messages_send_product) |
| `POST /api/sessions/{sessionId}/messages/send-sticker` | [`POST /v1/devices/{device}/messages/sticker`](https://wigwag.tesarg.com/api#messages_send_sticker) |
| `POST /api/sessions/{sessionId}/messages/send-text` | [`POST /v1/devices/{device}/messages/text`](https://wigwag.tesarg.com/api#messages_send_text) |
| `POST /api/sessions/{sessionId}/messages/send-video` | [`POST /v1/devices/{device}/messages/video`](https://wigwag.tesarg.com/api#messages_send_video) |
| `POST /api/sessions/{sessionId}/messages/star` | [`POST /v1/devices/{device}/messages/{id}/star`](https://wigwag.tesarg.com/api#messages_star)<br>[`DELETE /v1/devices/{device}/messages/{id}/star`](https://wigwag.tesarg.com/api#messages_unstar) |
| `POST /api/sessions/{sessionId}/messages/unpin` | [`DELETE /v1/devices/{device}/messages/{id}/pin`](https://wigwag.tesarg.com/api#messages_unpin) |
| `POST /api/sessions/{sessionId}/messages/vote-poll` | [`PUT /v1/devices/{device}/messages/{id}/vote`](https://wigwag.tesarg.com/api#messages_vote) |

## Chats

| OpenWA | Wigwag |
| --- | --- |
| `DELETE /api/sessions/{sessionId}/chats/{chatId}/messages` | [`POST /v1/devices/{device}/chats/{chat}/clear`](https://wigwag.tesarg.com/api#chats_clear) |
| `GET /api/sessions/{sessionId}/chats` | [`GET /v1/devices/{device}/chats`](https://wigwag.tesarg.com/api#chats_list) |
| `GET /api/sessions/{sessionId}/messages/{chatId}/history` | [`POST /v1/devices/{device}/chats/{chat}/history`](https://wigwag.tesarg.com/api#chats_load_history)<br>[`GET /v1/devices/{device}/messages`](https://wigwag.tesarg.com/api#messages_list) |
| `POST /api/sessions/{sessionId}/chats/archive` | [`POST /v1/devices/{device}/chats/{chat}/archive`](https://wigwag.tesarg.com/api#chats_archive)<br>[`DELETE /v1/devices/{device}/chats/{chat}/archive`](https://wigwag.tesarg.com/api#chats_unarchive) |
| `POST /api/sessions/{sessionId}/chats/delete` | [`DELETE /v1/devices/{device}/chats/{chat}`](https://wigwag.tesarg.com/api#chats_delete) |
| `POST /api/sessions/{sessionId}/chats/mute` | [`POST /v1/devices/{device}/chats/{chat}/mute`](https://wigwag.tesarg.com/api#chats_mute)<br>[`DELETE /v1/devices/{device}/chats/{chat}/mute`](https://wigwag.tesarg.com/api#chats_unmute) |
| `POST /api/sessions/{sessionId}/chats/pin` | [`POST /v1/devices/{device}/chats/{chat}/pin`](https://wigwag.tesarg.com/api#chats_pin)<br>[`DELETE /v1/devices/{device}/chats/{chat}/pin`](https://wigwag.tesarg.com/api#chats_unpin) |
| `POST /api/sessions/{sessionId}/chats/read` | [`DELETE /v1/devices/{device}/chats/{chat}/unread`](https://wigwag.tesarg.com/api#chats_read)<br>[`POST /v1/devices/{device}/messages/{id}/read`](https://wigwag.tesarg.com/api#messages_read) |
| `POST /api/sessions/{sessionId}/chats/typing` | [`POST /v1/devices/{device}/chats/{chat}/typing`](https://wigwag.tesarg.com/api#chats_typing) |
| `POST /api/sessions/{sessionId}/chats/unread` | [`POST /v1/devices/{device}/chats/{chat}/unread`](https://wigwag.tesarg.com/api#chats_unread) |

## Contacts

| OpenWA | Wigwag |
| --- | --- |
| `DELETE /api/sessions/{sessionId}/contacts/{contactId}` | [`DELETE /v1/devices/{device}/contacts/{contact}`](https://wigwag.tesarg.com/api#contacts_remove) |
| `DELETE /api/sessions/{sessionId}/contacts/{contactId}/block` | [`DELETE /v1/devices/{device}/contacts/{contact}/block`](https://wigwag.tesarg.com/api#contacts_unblock) |
| `GET /api/sessions/{sessionId}/contacts` | [`GET /v1/devices/{device}/contacts`](https://wigwag.tesarg.com/api#contacts_list) |
| `GET /api/sessions/{sessionId}/contacts/blocked` | [`GET /v1/devices/{device}/blocks`](https://wigwag.tesarg.com/api#contacts_blocked) |
| `GET /api/sessions/{sessionId}/contacts/check/{number}` | [`POST /v1/devices/{device}/contacts/check`](https://wigwag.tesarg.com/api#contacts_check) |
| `GET /api/sessions/{sessionId}/contacts/profile-pictures` | [`GET /v1/devices/{device}/contacts/{contact}/picture`](https://wigwag.tesarg.com/api#contacts_picture) |
| `GET /api/sessions/{sessionId}/contacts/{contactId}` | [`GET /v1/devices/{device}/contacts/{contact}`](https://wigwag.tesarg.com/api#contacts_get) |
| `GET /api/sessions/{sessionId}/contacts/{contactId}/phone` | [`GET /v1/devices/{device}/contacts/{contact}/info`](https://wigwag.tesarg.com/api#contacts_info) |
| `GET /api/sessions/{sessionId}/contacts/{contactId}/profile-picture` | [`GET /v1/devices/{device}/contacts/{contact}/picture`](https://wigwag.tesarg.com/api#contacts_picture) |
| `GET /api/sessions/{sessionId}/contacts/{number}/lid` | [`POST /v1/devices/{device}/contacts/check`](https://wigwag.tesarg.com/api#contacts_check) |
| `GET /api/sessions/{sessionId}/presence/{chatId}` | [`GET /v1/devices/{device}/contacts/{contact}/presence`](https://wigwag.tesarg.com/api#contacts_presence) |
| `POST /api/sessions/{sessionId}/contacts/{contactId}/block` | [`POST /v1/devices/{device}/contacts/{contact}/block`](https://wigwag.tesarg.com/api#contacts_block) |
| `POST /api/sessions/{sessionId}/presence/subscribe` | [`POST /v1/devices/{device}/contacts/{contact}/watch`](https://wigwag.tesarg.com/api#contacts_watch) |
| `PUT /api/sessions/{sessionId}/contacts/{contactId}` | [`PUT /v1/devices/{device}/contacts/{contact}`](https://wigwag.tesarg.com/api#contacts_save) |

## Groups

| OpenWA | Wigwag |
| --- | --- |
| `DELETE /api/sessions/{sessionId}/groups/{groupId}/participants` | [`POST /v1/devices/{device}/groups/{group}/participants/remove`](https://wigwag.tesarg.com/api#groups_remove) |
| `DELETE /api/sessions/{sessionId}/groups/{groupId}/picture` | [`DELETE /v1/devices/{device}/groups/{group}/picture`](https://wigwag.tesarg.com/api#groups_remove_picture) |
| `GET /api/sessions/{sessionId}/groups` | [`GET /v1/devices/{device}/groups`](https://wigwag.tesarg.com/api#groups_list) |
| `GET /api/sessions/{sessionId}/groups/join-info` | [`GET /v1/devices/{device}/groups/preview`](https://wigwag.tesarg.com/api#groups_preview) |
| `GET /api/sessions/{sessionId}/groups/{groupId}` | [`GET /v1/devices/{device}/groups/{group}`](https://wigwag.tesarg.com/api#groups_get) |
| `GET /api/sessions/{sessionId}/groups/{groupId}/invite-code` | [`GET /v1/devices/{device}/groups/{group}/invite`](https://wigwag.tesarg.com/api#groups_invite) |
| `GET /api/sessions/{sessionId}/groups/{groupId}/membership-requests` | [`GET /v1/devices/{device}/groups/{group}/requests`](https://wigwag.tesarg.com/api#groups_requests) |
| `GET /api/sessions/{sessionId}/groups/{groupId}/picture` | [`GET /v1/devices/{device}/groups/{group}/picture`](https://wigwag.tesarg.com/api#groups_picture) |
| `GET /api/sessions/{sessionId}/groups/{groupId}/settings` | [`GET /v1/devices/{device}/groups/{group}`](https://wigwag.tesarg.com/api#groups_get) |
| `POST /api/sessions/{sessionId}/groups` | [`POST /v1/devices/{device}/groups`](https://wigwag.tesarg.com/api#groups_create) |
| `POST /api/sessions/{sessionId}/groups/join` | [`POST /v1/devices/{device}/groups/join`](https://wigwag.tesarg.com/api#groups_join) |
| `POST /api/sessions/{sessionId}/groups/{groupId}/invite-code/revoke` | [`POST /v1/devices/{device}/groups/{group}/invite/reset`](https://wigwag.tesarg.com/api#groups_reset_invite) |
| `POST /api/sessions/{sessionId}/groups/{groupId}/leave` | [`POST /v1/devices/{device}/groups/{group}/leave`](https://wigwag.tesarg.com/api#groups_leave) |
| `POST /api/sessions/{sessionId}/groups/{groupId}/membership-requests/approve` | [`POST /v1/devices/{device}/groups/{group}/requests/approve`](https://wigwag.tesarg.com/api#groups_approve) |
| `POST /api/sessions/{sessionId}/groups/{groupId}/membership-requests/reject` | [`POST /v1/devices/{device}/groups/{group}/requests/reject`](https://wigwag.tesarg.com/api#groups_reject) |
| `POST /api/sessions/{sessionId}/groups/{groupId}/participants` | [`POST /v1/devices/{device}/groups/{group}/participants`](https://wigwag.tesarg.com/api#groups_add) |
| `POST /api/sessions/{sessionId}/groups/{groupId}/participants/demote` | [`POST /v1/devices/{device}/groups/{group}/participants/demote`](https://wigwag.tesarg.com/api#groups_demote) |
| `POST /api/sessions/{sessionId}/groups/{groupId}/participants/promote` | [`POST /v1/devices/{device}/groups/{group}/participants/promote`](https://wigwag.tesarg.com/api#groups_promote) |
| `PUT /api/sessions/{sessionId}/groups/{groupId}/description` | [`PUT /v1/devices/{device}/groups/{group}/description`](https://wigwag.tesarg.com/api#groups_describe) |
| `PUT /api/sessions/{sessionId}/groups/{groupId}/member-label` | [`PUT /v1/devices/{device}/groups/{group}/member-label`](https://wigwag.tesarg.com/api#groups_member_label) |
| `PUT /api/sessions/{sessionId}/groups/{groupId}/picture` | [`PUT /v1/devices/{device}/groups/{group}/picture`](https://wigwag.tesarg.com/api#groups_set_picture) |
| `PUT /api/sessions/{sessionId}/groups/{groupId}/settings` | [`PATCH /v1/devices/{device}/groups/{group}/settings`](https://wigwag.tesarg.com/api#groups_settings) |
| `PUT /api/sessions/{sessionId}/groups/{groupId}/subject` | [`PUT /v1/devices/{device}/groups/{group}/name`](https://wigwag.tesarg.com/api#groups_rename) |

## Channels

| OpenWA | Wigwag |
| --- | --- |
| `DELETE /api/sessions/{sessionId}/channels/{channelId}` | [`DELETE /v1/devices/{device}/channels/{channel}/follow`](https://wigwag.tesarg.com/api#channels_unfollow) |
| `GET /api/sessions/{sessionId}/channels` | [`GET /v1/devices/{device}/channels`](https://wigwag.tesarg.com/api#channels_list) |
| `GET /api/sessions/{sessionId}/channels/{channelId}` | [`GET /v1/devices/{device}/channels/{channel}`](https://wigwag.tesarg.com/api#channels_get) |
| `GET /api/sessions/{sessionId}/channels/{channelId}/messages` | [`GET /v1/devices/{device}/channels/{channel}/messages`](https://wigwag.tesarg.com/api#channels_messages) |
| `POST /api/sessions/{sessionId}/channels` | [`POST /v1/devices/{device}/channels`](https://wigwag.tesarg.com/api#channels_create) |
| `POST /api/sessions/{sessionId}/channels/subscribe` | [`POST /v1/devices/{device}/channels/{channel}/follow`](https://wigwag.tesarg.com/api#channels_follow) |
| `POST /api/sessions/{sessionId}/channels/{channelId}/admins/demote` | [`POST /v1/devices/{device}/channels/{channel}/admins/demote`](https://wigwag.tesarg.com/api#channels_demote) |
| `POST /api/sessions/{sessionId}/channels/{channelId}/delete` | [`DELETE /v1/devices/{device}/channels/{channel}`](https://wigwag.tesarg.com/api#channels_delete) |
| `POST /api/sessions/{sessionId}/channels/{channelId}/mute` | [`POST /v1/devices/{device}/channels/{channel}/mute`](https://wigwag.tesarg.com/api#channels_mute)<br>[`DELETE /v1/devices/{device}/channels/{channel}/mute`](https://wigwag.tesarg.com/api#channels_unmute) |
| `POST /api/sessions/{sessionId}/channels/{channelId}/owner/transfer` | [`POST /v1/devices/{device}/channels/{channel}/owner`](https://wigwag.tesarg.com/api#channels_transfer) |

## Status

| OpenWA | Wigwag |
| --- | --- |
| `DELETE /api/sessions/{sessionId}/status/{id}` | [`DELETE /v1/devices/{device}/status/{id}`](https://wigwag.tesarg.com/api#status_delete) |
| `GET /api/sessions/{sessionId}/status` | [`GET /v1/devices/{device}/status`](https://wigwag.tesarg.com/api#status_list) |
| `GET /api/sessions/{sessionId}/status/{id}` | [`GET /v1/devices/{device}/status`](https://wigwag.tesarg.com/api#status_list) |
| `POST /api/sessions/{sessionId}/status/send-image` | [`POST /v1/devices/{device}/status/image`](https://wigwag.tesarg.com/api#status_post_image) |
| `POST /api/sessions/{sessionId}/status/send-text` | [`POST /v1/devices/{device}/status/text`](https://wigwag.tesarg.com/api#status_post_text) |
| `POST /api/sessions/{sessionId}/status/send-video` | [`POST /v1/devices/{device}/status/video`](https://wigwag.tesarg.com/api#status_post_video) |
| `POST /api/sessions/{sessionId}/status/send-voice` | [`POST /v1/devices/{device}/status/voice`](https://wigwag.tesarg.com/api#status_post_voice) |

## Calls

| OpenWA | Wigwag |
| --- | --- |
| `POST /api/sessions/{sessionId}/calls/link` | [`POST /v1/devices/{device}/calls/link`](https://wigwag.tesarg.com/api#calls_link) |
| `POST /api/sessions/{sessionId}/calls/{callId}/reject` | [`POST /v1/devices/{device}/calls/{call}/reject`](https://wigwag.tesarg.com/api#calls_reject) |

## Labels

| OpenWA | Wigwag |
| --- | --- |
| `DELETE /api/sessions/{sessionId}/labels/chat/{chatId}/{labelId}` | [`DELETE /v1/devices/{device}/labels/{label}/chats/{chat}`](https://wigwag.tesarg.com/api#labels_take) |
| `DELETE /api/sessions/{sessionId}/labels/{labelId}` | [`DELETE /v1/devices/{device}/labels/{label}`](https://wigwag.tesarg.com/api#labels_delete) |
| `GET /api/sessions/{sessionId}/labels` | [`GET /v1/devices/{device}/labels`](https://wigwag.tesarg.com/api#labels_list) |
| `GET /api/sessions/{sessionId}/labels/chat/{chatId}` | [`GET /v1/devices/{device}/labels`](https://wigwag.tesarg.com/api#labels_list) |
| `GET /api/sessions/{sessionId}/labels/{labelId}` | [`GET /v1/devices/{device}/labels`](https://wigwag.tesarg.com/api#labels_list) |
| `GET /api/sessions/{sessionId}/labels/{labelId}/chats` | [`GET /v1/devices/{device}/labels`](https://wigwag.tesarg.com/api#labels_list) |
| `POST /api/sessions/{sessionId}/labels/chat/{chatId}` | [`POST /v1/devices/{device}/labels/{label}/chats/{chat}`](https://wigwag.tesarg.com/api#labels_add) |
| `PUT /api/sessions/{sessionId}/labels/{labelId}` | [`PUT /v1/devices/{device}/labels/{label}`](https://wigwag.tesarg.com/api#labels_save) |

## Profile

| OpenWA | Wigwag |
| --- | --- |
| `DELETE /api/sessions/{sessionId}/profile/picture` | [`DELETE /v1/devices/{device}/profile/picture`](https://wigwag.tesarg.com/api#profile_remove_picture) |
| `PUT /api/sessions/{sessionId}/presence` | [`PUT /v1/devices/{device}/profile/presence`](https://wigwag.tesarg.com/api#profile_presence) |
| `PUT /api/sessions/{sessionId}/profile/name` | [`PUT /v1/devices/{device}/profile/name`](https://wigwag.tesarg.com/api#profile_set_name) |
| `PUT /api/sessions/{sessionId}/profile/picture` | [`PUT /v1/devices/{device}/profile/picture`](https://wigwag.tesarg.com/api#profile_set_picture) |
| `PUT /api/sessions/{sessionId}/profile/status` | [`PUT /v1/devices/{device}/profile/about`](https://wigwag.tesarg.com/api#profile_set_about) |

## Business and catalog

| OpenWA | Wigwag |
| --- | --- |
| `GET /api/sessions/{sessionId}/catalog` | [`GET /v1/devices/{device}/business/{business}/products`](https://wigwag.tesarg.com/api#business_products) |
| `GET /api/sessions/{sessionId}/catalog/products` | [`GET /v1/devices/{device}/business/{business}/products`](https://wigwag.tesarg.com/api#business_products) |
| `GET /api/sessions/{sessionId}/catalog/products/{productId}` | [`GET /v1/devices/{device}/business/{business}/products`](https://wigwag.tesarg.com/api#business_products) |

## Webhooks

| OpenWA | Wigwag |
| --- | --- |
| `DELETE /api/sessions/{sessionId}/webhooks/{id}` | [`DELETE /v1/webhooks/{id}`](https://wigwag.tesarg.com/api#webhooks_delete) |
| `GET /api/sessions/{sessionId}/webhooks` | [`GET /v1/webhooks`](https://wigwag.tesarg.com/api#webhooks_list) |
| `GET /api/sessions/{sessionId}/webhooks/{id}` | [`GET /v1/webhooks/{id}`](https://wigwag.tesarg.com/api#webhooks_get) |
| `GET /api/webhooks` | [`GET /v1/webhooks`](https://wigwag.tesarg.com/api#webhooks_list) |
| `GET /api/webhooks/delivery-failures` | [`GET /v1/webhooks/{id}/deliveries`](https://wigwag.tesarg.com/api#webhooks_deliveries) |
| `POST /api/sessions/{sessionId}/webhooks` | [`POST /v1/webhooks`](https://wigwag.tesarg.com/api#webhooks_create) |
| `POST /api/sessions/{sessionId}/webhooks/{id}/test` | [`POST /v1/webhooks/{id}/test`](https://wigwag.tesarg.com/api#webhooks_test) |
| `POST /api/webhooks/delivery-failures/redrive` | [`POST /v1/webhooks/{id}/resend`](https://wigwag.tesarg.com/api#webhooks_resend_failed) |
| `PUT /api/sessions/{sessionId}/webhooks/{id}` | [`PATCH /v1/webhooks/{id}`](https://wigwag.tesarg.com/api#webhooks_update) |

## Blasts

| OpenWA | Wigwag |
| --- | --- |
| `GET /api/sessions/{sessionId}/messages/batch/{batchId}` | [`GET /v1/devices/{device}/blasts/{id}`](https://wigwag.tesarg.com/api#blasts_get) |
| `POST /api/sessions/{sessionId}/messages/batch/{batchId}/cancel` | [`POST /v1/devices/{device}/blasts/{id}/cancel`](https://wigwag.tesarg.com/api#blasts_cancel) |
| `POST /api/sessions/{sessionId}/messages/send-bulk` | [`POST /v1/devices/{device}/blasts`](https://wigwag.tesarg.com/api#blasts_create)<br>[`POST /v1/devices/{device}/messages`](https://wigwag.tesarg.com/api#messages_send) |

## Templates

| OpenWA | Wigwag |
| --- | --- |
| `DELETE /api/sessions/{sessionId}/templates/{id}` | [`DELETE /v1/templates/{id}`](https://wigwag.tesarg.com/api#templates_delete) |
| `GET /api/sessions/{sessionId}/templates` | [`GET /v1/templates`](https://wigwag.tesarg.com/api#templates_list) |
| `GET /api/sessions/{sessionId}/templates/{id}` | [`GET /v1/templates/{id}`](https://wigwag.tesarg.com/api#templates_get) |
| `POST /api/sessions/{sessionId}/messages/send-template` | [`POST /v1/devices/{device}/templates/{template}/send`](https://wigwag.tesarg.com/api#templates_send) |
| `POST /api/sessions/{sessionId}/templates` | [`PUT /v1/templates/{id}`](https://wigwag.tesarg.com/api#templates_save) |
| `PUT /api/sessions/{sessionId}/templates/{id}` | [`PUT /v1/templates/{id}`](https://wigwag.tesarg.com/api#templates_save) |

## Rules

| OpenWA | Wigwag |
| --- | --- |
| `DELETE /api/sessions/{sessionId}/automation-rules/{ruleId}` | [`DELETE /v1/devices/{device}/rules/{id}`](https://wigwag.tesarg.com/api#rules_delete) |
| `GET /api/sessions/{sessionId}/automation-rules` | [`GET /v1/devices/{device}/rules`](https://wigwag.tesarg.com/api#rules_list) |
| `GET /api/sessions/{sessionId}/automation-rules/{ruleId}` | [`GET /v1/devices/{device}/rules/{id}`](https://wigwag.tesarg.com/api#rules_get) |
| `POST /api/sessions/{sessionId}/automation-rules` | [`POST /v1/devices/{device}/rules`](https://wigwag.tesarg.com/api#rules_create) |
| `PUT /api/sessions/{sessionId}/automation-rules/{ruleId}` | [`PATCH /v1/devices/{device}/rules/{id}`](https://wigwag.tesarg.com/api#rules_update) |

## Files

| OpenWA | Wigwag |
| --- | --- |
| `POST /api/sessions/{sessionId}/media/convert/video` | [`POST /v1/media/convert`](https://wigwag.tesarg.com/api#media_convert) |
| `POST /api/sessions/{sessionId}/media/convert/voice` | [`POST /v1/media/convert`](https://wigwag.tesarg.com/api#media_convert) |

## Keys

| OpenWA | Wigwag |
| --- | --- |
| `DELETE /api/auth/api-keys/{id}` | [`DELETE /v1/keys/{id}`](https://wigwag.tesarg.com/api#keys_revoke) |
| `GET /api/auth/api-keys` | [`GET /v1/keys`](https://wigwag.tesarg.com/api#keys_list) |
| `GET /api/auth/api-keys/{id}` | [`GET /v1/keys`](https://wigwag.tesarg.com/api#keys_list) |
| `POST /api/auth/api-keys` | [`POST /v1/keys`](https://wigwag.tesarg.com/api#keys_create) |
| `POST /api/auth/api-keys/{id}/revoke` | [`DELETE /v1/keys/{id}`](https://wigwag.tesarg.com/api#keys_revoke) |
| `PUT /api/auth/api-keys/{id}` | [`PATCH /v1/keys/{id}`](https://wigwag.tesarg.com/api#keys_change) |

## Server

| OpenWA | Wigwag | Note |
| --- | --- | --- |
| `DELETE /api/auth/session` | `/v1/session` |  |
| `GET /api/audit` | [`GET /v1/server/audit`](https://wigwag.tesarg.com/api#server_audit) |  |
| `GET /api/auth/session` | `/v1/session` |  |
| `GET /api/health` | `/health` |  |
| `GET /api/health/live` | `/health` |  |
| `GET /api/health/ready` | [`GET /v1/server/health`](https://wigwag.tesarg.com/api#server_health) |  |
| `GET /api/infra/config` | [`GET /v1/server/settings`](https://wigwag.tesarg.com/api#server_settings) |  |
| `GET /api/infra/export-data` | `wigwag backup` |  |
| `GET /api/infra/health` | [`GET /v1/server/health`](https://wigwag.tesarg.com/api#server_health) |  |
| `GET /api/infra/status` | [`GET /v1/server/health`](https://wigwag.tesarg.com/api#server_health) |  |
| `GET /api/infra/storage/export` | `wigwag backup` |  |
| `GET /api/infra/storage/files/count` | [`GET /v1/server/metrics`](https://wigwag.tesarg.com/api#server_metrics) | The figure `system.files` |
| `GET /api/infra/update-check` | [`GET /v1/server`](https://wigwag.tesarg.com/api#server_info) |  |
| `GET /api/metrics` | `/metrics` |  |
| `GET /api/sessions/{sessionId}/media/convert` | [`GET /v1/server`](https://wigwag.tesarg.com/api#server_info) | The field `can_convert` |
| `GET /api/settings` | [`GET /v1/server/settings`](https://wigwag.tesarg.com/api#server_settings) |  |
| `GET /api/stats/messages` | [`GET /v1/server/stats`](https://wigwag.tesarg.com/api#server_stats) |  |
| `GET /api/stats/overview` | [`GET /v1/server/metrics`](https://wigwag.tesarg.com/api#server_metrics) |  |
| `POST /api/auth/session` | `/v1/session` |  |
| `POST /api/auth/validate` | `/v1/session` |  |
| `POST /api/infra/import-data` | `wigwag restore` |  |
| `POST /api/infra/restart` | [`POST /v1/server/restart`](https://wigwag.tesarg.com/api#server_restart) |  |
| `POST /api/infra/storage/import` | `wigwag restore` |  |
| `PUT /api/infra/config` | [`PATCH /v1/server/settings`](https://wigwag.tesarg.com/api#server_change_settings) |  |

## No counterpart in Wigwag

Wigwag has nothing like these routes. Do you use a plugin of OpenWA? See whether a webhook or a bot can do its work before you switch.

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
