<!-- Made by scripts/routes.mjs from docs/switch/routes. Change the table there and run the script. -->

# From WPPConnect server to WavePost

[WPPConnect server](https://github.com/wppconnect-team/wppconnect-server) has 159 routes. For 149 of them WavePost has an operation, and for 6 another way, such as an address or a command. WhatsApp itself no longer allows 1 of them. The other 3 have [no counterpart](#no-counterpart-in-wavepost).

## At a glance

| | WPPConnect server | WavePost |
| --- | --- | --- |
| Version | 2.10 | 1.3 |
| Runs beside it | a browser | nothing |
| Works without registering online | yes | yes |
| A plain send after a crash | lost | goes out |
| Failed webhook | 3 tries, in memory | tries for hours, on disk |
| Signed webhooks | no | yes |
| Limit on new chats | no | on by default, waits |
| Send with an idempotency key | no | yes |
| Memory at rest | 115 MB | 30 MB |
| First answer after a start | 0.85 s | 0.14 s |

How each line was read or measured stands in [the comparison](../comparison.md), with everything else the two can do.

**One QR code for each number.** A browser keeps its keys to itself. `wavepost move` brings the names, webhooks and proxies from the folder of WPPConnect server. [How it goes](../move.md).

## Route by route

Counted: every route in its route file, in version 2.10.117, commit 00a0e57 of 2026-12-25. The WavePost side follows the main branch, so an operation can be newer than the last release.

Names of fields and the shape of an answer differ. Follow a link to see the fields. Where we know that a part is missing in WavePost, the note says so.
Found a mistake? [Open an issue](https://github.com/blackshrub/wavepost/issues/new) with the route, or correct [the table](routes/wppconnect.tsv).

## Numbers

| WPPConnect server | WavePost |
| --- | --- |
| `GET /api/{secretkey}/show-all-sessions` | [`GET /v1/devices`](https://wavepost.dev/api#devices_list) |
| `GET /api/{session}/check-connection-session` | [`GET /v1/devices/{device}`](https://wavepost.dev/api#devices_get) |
| `GET /api/{session}/get-phone-number` | [`GET /v1/devices/{device}`](https://wavepost.dev/api#devices_get) |
| `GET /api/{session}/host-device` | [`GET /v1/devices/{device}`](https://wavepost.dev/api#devices_get) |
| `GET /api/{session}/qrcode-session` | [`GET /v1/devices/{device}/qr`](https://wavepost.dev/api#devices_qr) |
| `GET /api/{session}/status-session` | [`GET /v1/devices/{device}`](https://wavepost.dev/api#devices_get) |
| `POST /api/show-all-sessions` | [`GET /v1/devices`](https://wavepost.dev/api#devices_list) |
| `POST /api/{secretkey}/start-all` | [`POST /v1/devices/start`](https://wavepost.dev/api#devices_start_many) |
| `POST /api/{session}/close-session` | [`POST /v1/devices/{device}/stop`](https://wavepost.dev/api#devices_stop) |
| `POST /api/{session}/logout-session` | [`POST /v1/devices/{device}/logout`](https://wavepost.dev/api#devices_logout) |
| `POST /api/{session}/start-session` | [`POST /v1/devices`](https://wavepost.dev/api#devices_create)<br>[`POST /v1/devices/{device}/start`](https://wavepost.dev/api#devices_start) |
| `POST /api/{session}/{secretkey}/clear-session-data` | [`DELETE /v1/devices/{device}`](https://wavepost.dev/api#devices_delete) |

## Messages

| WPPConnect server | WavePost | Note |
| --- | --- | --- |
| `GET /api/{session}/all-messages-in-chat/{phone}` | [`GET /v1/devices/{device}/messages`](https://wavepost.dev/api#messages_list) |  |
| `GET /api/{session}/get-media-by-message/{messageId}` | [`GET /v1/devices/{device}/messages/{id}/file`](https://wavepost.dev/api#messages_file) |  |
| `GET /api/{session}/get-messages/{phone}` | [`GET /v1/devices/{device}/messages`](https://wavepost.dev/api#messages_list) |  |
| `GET /api/{session}/get-order-by-messageId/{messageId}` | [`GET /v1/devices/{device}/messages/{id}/order`](https://wavepost.dev/api#messages_order) |  |
| `GET /api/{session}/get-platform-from-message/{messageId}` | [`GET /v1/devices/{device}/messages/{id}`](https://wavepost.dev/api#messages_get) | The field `written_on` |
| `GET /api/{session}/message-by-id/{messageId}` | [`GET /v1/devices/{device}/messages/{id}`](https://wavepost.dev/api#messages_get) |  |
| `GET /api/{session}/reactions/{id}` | [`GET /v1/devices/{device}/messages/{id}/reactions`](https://wavepost.dev/api#messages_reactions) |  |
| `GET /api/{session}/votes/{id}` | [`GET /v1/devices/{device}/messages/{id}/votes`](https://wavepost.dev/api#messages_votes) |  |
| `POST /api/{session}/contact-vcard` | [`POST /v1/devices/{device}/messages/contacts`](https://wavepost.dev/api#messages_send_contacts) |  |
| `POST /api/{session}/delete-message` | [`DELETE /v1/devices/{device}/messages/{id}`](https://wavepost.dev/api#messages_revoke)<br>[`POST /v1/devices/{device}/messages/{id}/delete-for-me`](https://wavepost.dev/api#messages_delete_for_me) |  |
| `POST /api/{session}/download-media` | [`GET /v1/devices/{device}/messages/{id}/file`](https://wavepost.dev/api#messages_file) |  |
| `POST /api/{session}/edit-message` | [`PUT /v1/devices/{device}/messages/{id}`](https://wavepost.dev/api#messages_edit) |  |
| `POST /api/{session}/forward-messages` | [`POST /v1/devices/{device}/messages/{id}/forward`](https://wavepost.dev/api#messages_forward) |  |
| `POST /api/{session}/react-message` | [`PUT /v1/devices/{device}/messages/{id}/reaction`](https://wavepost.dev/api#messages_react)<br>[`DELETE /v1/devices/{device}/messages/{id}/reaction`](https://wavepost.dev/api#messages_unreact) |  |
| `POST /api/{session}/send-buttons` | [`POST /v1/devices/{device}/messages/buttons`](https://wavepost.dev/api#messages_send_buttons) |  |
| `POST /api/{session}/send-carousel` | [`POST /v1/devices/{device}/messages/carousel`](https://wavepost.dev/api#messages_send_carousel) |  |
| `POST /api/{session}/send-file` | [`POST /v1/devices/{device}/messages/document`](https://wavepost.dev/api#messages_send_document) |  |
| `POST /api/{session}/send-file-base64` | [`POST /v1/devices/{device}/messages/document`](https://wavepost.dev/api#messages_send_document) |  |
| `POST /api/{session}/send-image` | [`POST /v1/devices/{device}/messages/image`](https://wavepost.dev/api#messages_send_image) |  |
| `POST /api/{session}/send-link-catalog` | [`POST /v1/devices/{device}/messages/catalog`](https://wavepost.dev/api#messages_send_catalog) |  |
| `POST /api/{session}/send-link-preview` | [`POST /v1/devices/{device}/messages/link`](https://wavepost.dev/api#messages_send_link) |  |
| `POST /api/{session}/send-list-message` | [`POST /v1/devices/{device}/messages/list`](https://wavepost.dev/api#messages_send_list) |  |
| `POST /api/{session}/send-location` | [`POST /v1/devices/{device}/messages/location`](https://wavepost.dev/api#messages_send_location) |  |
| `POST /api/{session}/send-mentioned` | [`POST /v1/devices/{device}/messages/text`](https://wavepost.dev/api#messages_send_text) |  |
| `POST /api/{session}/send-message` | [`POST /v1/devices/{device}/messages/text`](https://wavepost.dev/api#messages_send_text) |  |
| `POST /api/{session}/send-order-message` | [`POST /v1/devices/{device}/messages/order`](https://wavepost.dev/api#messages_send_order) |  |
| `POST /api/{session}/send-pix-key` | [`POST /v1/devices/{device}/messages/buttons`](https://wavepost.dev/api#messages_send_buttons) | A button of the kind `pix` |
| `POST /api/{session}/send-poll-message` | [`POST /v1/devices/{device}/messages/poll`](https://wavepost.dev/api#messages_send_poll) |  |
| `POST /api/{session}/send-reply` | [`POST /v1/devices/{device}/messages/text`](https://wavepost.dev/api#messages_send_text) |  |
| `POST /api/{session}/send-sticker` | [`POST /v1/devices/{device}/messages/sticker`](https://wavepost.dev/api#messages_send_sticker) |  |
| `POST /api/{session}/send-sticker-gif` | [`POST /v1/devices/{device}/messages/sticker`](https://wavepost.dev/api#messages_send_sticker) |  |
| `POST /api/{session}/send-voice` | [`POST /v1/devices/{device}/messages/voice`](https://wavepost.dev/api#messages_send_voice) |  |
| `POST /api/{session}/send-voice-base64` | [`POST /v1/devices/{device}/messages/voice`](https://wavepost.dev/api#messages_send_voice) |  |
| `POST /api/{session}/star-message` | [`POST /v1/devices/{device}/messages/{id}/star`](https://wavepost.dev/api#messages_star)<br>[`DELETE /v1/devices/{device}/messages/{id}/star`](https://wavepost.dev/api#messages_unstar) |  |

## Chats

| WPPConnect server | WavePost | Note |
| --- | --- | --- |
| `GET /api/{session}/all-broadcast-list` | [`GET /v1/devices/{device}/chats`](https://wavepost.dev/api#chats_list) | With `kind=list` |
| `GET /api/{session}/all-chats` | [`GET /v1/devices/{device}/chats`](https://wavepost.dev/api#chats_list) |  |
| `GET /api/{session}/all-chats-archived` | [`GET /v1/devices/{device}/chats`](https://wavepost.dev/api#chats_list) |  |
| `GET /api/{session}/all-chats-with-messages` | [`GET /v1/devices/{device}/chats`](https://wavepost.dev/api#chats_list) |  |
| `GET /api/{session}/all-new-messages` | [`GET /v1/devices/{device}/chats`](https://wavepost.dev/api#chats_list)<br>[`GET /v1/devices/{device}/messages`](https://wavepost.dev/api#messages_list) |  |
| `GET /api/{session}/all-unread-messages` | [`GET /v1/devices/{device}/chats`](https://wavepost.dev/api#chats_list)<br>[`GET /v1/devices/{device}/messages`](https://wavepost.dev/api#messages_list) |  |
| `GET /api/{session}/chat-by-id/{phone}` | [`GET /v1/devices/{device}/chats/{chat}`](https://wavepost.dev/api#chats_get) |  |
| `GET /api/{session}/list-mutes/{type}` | [`GET /v1/devices/{device}/chats`](https://wavepost.dev/api#chats_list) |  |
| `GET /api/{session}/load-messages-in-chat/{phone}` | [`POST /v1/devices/{device}/chats/{chat}/history`](https://wavepost.dev/api#chats_load_history)<br>[`GET /v1/devices/{device}/messages`](https://wavepost.dev/api#messages_list) |  |
| `GET /api/{session}/unread-messages` | [`GET /v1/devices/{device}/chats`](https://wavepost.dev/api#chats_list)<br>[`GET /v1/devices/{device}/messages`](https://wavepost.dev/api#messages_list) |  |
| `POST /api/{session}/archive-all-chats` | [`GET /v1/devices/{device}/chats`](https://wavepost.dev/api#chats_list)<br>[`POST /v1/devices/{device}/chats/{chat}/archive`](https://wavepost.dev/api#chats_archive) | One chat at a time |
| `POST /api/{session}/archive-chat` | [`POST /v1/devices/{device}/chats/{chat}/archive`](https://wavepost.dev/api#chats_archive)<br>[`DELETE /v1/devices/{device}/chats/{chat}/archive`](https://wavepost.dev/api#chats_unarchive) |  |
| `POST /api/{session}/chat-state` | [`POST /v1/devices/{device}/chats/{chat}/typing`](https://wavepost.dev/api#chats_typing) |  |
| `POST /api/{session}/clear-all-chats` | [`GET /v1/devices/{device}/chats`](https://wavepost.dev/api#chats_list)<br>[`POST /v1/devices/{device}/chats/{chat}/clear`](https://wavepost.dev/api#chats_clear) | One chat at a time |
| `POST /api/{session}/clear-chat` | [`POST /v1/devices/{device}/chats/{chat}/clear`](https://wavepost.dev/api#chats_clear) |  |
| `POST /api/{session}/delete-all-chats` | [`GET /v1/devices/{device}/chats`](https://wavepost.dev/api#chats_list)<br>[`DELETE /v1/devices/{device}/chats/{chat}`](https://wavepost.dev/api#chats_delete) | One chat at a time |
| `POST /api/{session}/delete-chat` | [`DELETE /v1/devices/{device}/chats/{chat}`](https://wavepost.dev/api#chats_delete) |  |
| `POST /api/{session}/list-chats` | [`GET /v1/devices/{device}/chats`](https://wavepost.dev/api#chats_list) |  |
| `POST /api/{session}/mark-unseen` | [`POST /v1/devices/{device}/chats/{chat}/unread`](https://wavepost.dev/api#chats_unread) |  |
| `POST /api/{session}/pin-chat` | [`POST /v1/devices/{device}/chats/{chat}/pin`](https://wavepost.dev/api#chats_pin)<br>[`DELETE /v1/devices/{device}/chats/{chat}/pin`](https://wavepost.dev/api#chats_unpin) |  |
| `POST /api/{session}/recording` | [`POST /v1/devices/{device}/chats/{chat}/typing`](https://wavepost.dev/api#chats_typing) |  |
| `POST /api/{session}/send-mute` | [`POST /v1/devices/{device}/chats/{chat}/mute`](https://wavepost.dev/api#chats_mute)<br>[`DELETE /v1/devices/{device}/chats/{chat}/mute`](https://wavepost.dev/api#chats_unmute) |  |
| `POST /api/{session}/send-seen` | [`DELETE /v1/devices/{device}/chats/{chat}/unread`](https://wavepost.dev/api#chats_read)<br>[`POST /v1/devices/{device}/messages/{id}/read`](https://wavepost.dev/api#messages_read) |  |
| `POST /api/{session}/temporary-messages` | [`PUT /v1/devices/{device}/chats/{chat}/disappearing`](https://wavepost.dev/api#chats_disappearing) |  |
| `POST /api/{session}/typing` | [`POST /v1/devices/{device}/chats/{chat}/typing`](https://wavepost.dev/api#chats_typing) |  |

## Contacts

| WPPConnect server | WavePost |
| --- | --- |
| `GET /api/{session}/all-contacts` | [`GET /v1/devices/{device}/contacts`](https://wavepost.dev/api#contacts_list) |
| `GET /api/{session}/blocklist` | [`GET /v1/devices/{device}/blocks`](https://wavepost.dev/api#contacts_blocked) |
| `GET /api/{session}/chat-is-online/{phone}` | [`GET /v1/devices/{device}/contacts/{contact}/presence`](https://wavepost.dev/api#contacts_presence) |
| `GET /api/{session}/check-number-status/{phone}` | [`POST /v1/devices/{device}/contacts/check`](https://wavepost.dev/api#contacts_check) |
| `GET /api/{session}/contact/pn-lid/{pnLid}` | [`POST /v1/devices/{device}/contacts/check`](https://wavepost.dev/api#contacts_check)<br>[`GET /v1/devices/{device}/contacts/{contact}/info`](https://wavepost.dev/api#contacts_info) |
| `GET /api/{session}/contact/{phone}` | [`GET /v1/devices/{device}/contacts/{contact}`](https://wavepost.dev/api#contacts_get) |
| `GET /api/{session}/last-seen/{phone}` | [`GET /v1/devices/{device}/contacts/{contact}/presence`](https://wavepost.dev/api#contacts_presence) |
| `GET /api/{session}/profile-pic/{phone}` | [`GET /v1/devices/{device}/contacts/{contact}/picture`](https://wavepost.dev/api#contacts_picture) |
| `GET /api/{session}/profile-status/{phone}` | [`GET /v1/devices/{device}/contacts/{contact}/info`](https://wavepost.dev/api#contacts_info) |
| `GET /api/{session}/profile/{phone}` | [`GET /v1/devices/{device}/contacts/{contact}/info`](https://wavepost.dev/api#contacts_info) |
| `POST /api/{session}/block-contact` | [`POST /v1/devices/{device}/contacts/{contact}/block`](https://wavepost.dev/api#contacts_block) |
| `POST /api/{session}/subscribe-presence` | [`POST /v1/devices/{device}/contacts/{contact}/watch`](https://wavepost.dev/api#contacts_watch) |
| `POST /api/{session}/unblock-contact` | [`DELETE /v1/devices/{device}/contacts/{contact}/block`](https://wavepost.dev/api#contacts_unblock) |

## Groups

| WPPConnect server | WavePost | Note |
| --- | --- | --- |
| `GET /api/{session}/all-groups` | [`GET /v1/devices/{device}/groups`](https://wavepost.dev/api#groups_list) |  |
| `GET /api/{session}/common-groups/{wid}` | [`GET /v1/devices/{device}/groups`](https://wavepost.dev/api#groups_list) | The field `member` |
| `GET /api/{session}/group-admins/{groupId}` | [`GET /v1/devices/{device}/groups/{group}`](https://wavepost.dev/api#groups_get) |  |
| `GET /api/{session}/group-info/{groupId}` | [`GET /v1/devices/{device}/groups/{group}`](https://wavepost.dev/api#groups_get) |  |
| `GET /api/{session}/group-invite-link/{groupId}` | [`GET /v1/devices/{device}/groups/{group}/invite`](https://wavepost.dev/api#groups_invite) |  |
| `GET /api/{session}/group-members-ids/{groupId}` | [`GET /v1/devices/{device}/groups/{group}`](https://wavepost.dev/api#groups_get) |  |
| `GET /api/{session}/group-members/{groupId}` | [`GET /v1/devices/{device}/groups/{group}`](https://wavepost.dev/api#groups_get) |  |
| `GET /api/{session}/group-revoke-link/{groupId}` | [`POST /v1/devices/{device}/groups/{group}/invite/reset`](https://wavepost.dev/api#groups_reset_invite) |  |
| `POST /api/{session}/add-participant-group` | [`POST /v1/devices/{device}/groups/{group}/participants`](https://wavepost.dev/api#groups_add) |  |
| `POST /api/{session}/change-privacy-group` | [`PATCH /v1/devices/{device}/groups/{group}/settings`](https://wavepost.dev/api#groups_settings) |  |
| `POST /api/{session}/create-group` | [`POST /v1/devices/{device}/groups`](https://wavepost.dev/api#groups_create) |  |
| `POST /api/{session}/demote-participant-group` | [`POST /v1/devices/{device}/groups/{group}/participants/demote`](https://wavepost.dev/api#groups_demote) |  |
| `POST /api/{session}/group-description` | [`PUT /v1/devices/{device}/groups/{group}/description`](https://wavepost.dev/api#groups_describe) |  |
| `POST /api/{session}/group-info-from-invite-link` | [`GET /v1/devices/{device}/groups/preview`](https://wavepost.dev/api#groups_preview) |  |
| `POST /api/{session}/group-pic` | [`PUT /v1/devices/{device}/groups/{group}/picture`](https://wavepost.dev/api#groups_set_picture) |  |
| `POST /api/{session}/group-property` | [`PATCH /v1/devices/{device}/groups/{group}/settings`](https://wavepost.dev/api#groups_settings) |  |
| `POST /api/{session}/group-subject` | [`PUT /v1/devices/{device}/groups/{group}/name`](https://wavepost.dev/api#groups_rename) |  |
| `POST /api/{session}/join-code` | [`POST /v1/devices/{device}/groups/join`](https://wavepost.dev/api#groups_join) |  |
| `POST /api/{session}/leave-group` | [`POST /v1/devices/{device}/groups/{group}/leave`](https://wavepost.dev/api#groups_leave) |  |
| `POST /api/{session}/messages-admins-only` | [`PATCH /v1/devices/{device}/groups/{group}/settings`](https://wavepost.dev/api#groups_settings) |  |
| `POST /api/{session}/promote-participant-group` | [`POST /v1/devices/{device}/groups/{group}/participants/promote`](https://wavepost.dev/api#groups_promote) |  |
| `POST /api/{session}/remove-participant-group` | [`POST /v1/devices/{device}/groups/{group}/participants/remove`](https://wavepost.dev/api#groups_remove) |  |

## Communities

| WPPConnect server | WavePost |
| --- | --- |
| `GET /api/{session}/community-participants/{id}` | [`GET /v1/devices/{device}/communities/{community}/participants`](https://wavepost.dev/api#communities_participants) |
| `POST /api/{session}/add-community-subgroup` | [`POST /v1/devices/{device}/communities/{community}/groups`](https://wavepost.dev/api#communities_link) |
| `POST /api/{session}/create-community` | [`POST /v1/devices/{device}/communities`](https://wavepost.dev/api#communities_create) |
| `POST /api/{session}/deactivate-community` | [`DELETE /v1/devices/{device}/communities/{community}`](https://wavepost.dev/api#communities_close) |
| `POST /api/{session}/demote-community-participant` | [`POST /v1/devices/{device}/communities/{community}/admins/demote`](https://wavepost.dev/api#communities_demote) |
| `POST /api/{session}/promote-community-participant` | [`POST /v1/devices/{device}/communities/{community}/admins`](https://wavepost.dev/api#communities_promote) |
| `POST /api/{session}/remove-community-subgroup` | [`POST /v1/devices/{device}/communities/{community}/groups/unlink`](https://wavepost.dev/api#communities_unlink) |

## Channels

| WPPConnect server | WavePost |
| --- | --- |
| `DELETE /api/{session}/newsletter/{id}` | [`DELETE /v1/devices/{device}/channels/{channel}`](https://wavepost.dev/api#channels_delete) |
| `POST /api/{session}/mute-newsletter/{id}` | [`POST /v1/devices/{device}/channels/{channel}/mute`](https://wavepost.dev/api#channels_mute)<br>[`DELETE /v1/devices/{device}/channels/{channel}/mute`](https://wavepost.dev/api#channels_unmute) |
| `POST /api/{session}/newsletter` | [`POST /v1/devices/{device}/channels`](https://wavepost.dev/api#channels_create) |
| `PUT /api/{session}/newsletter/{id}` | [`PATCH /v1/devices/{device}/channels/{channel}`](https://wavepost.dev/api#channels_update) |

## Status

| WPPConnect server | WavePost |
| --- | --- |
| `POST /api/{session}/send-image-storie` | [`POST /v1/devices/{device}/status/image`](https://wavepost.dev/api#status_post_image) |
| `POST /api/{session}/send-status` | [`POST /v1/devices/{device}/status/text`](https://wavepost.dev/api#status_post_text) |
| `POST /api/{session}/send-text-storie` | [`POST /v1/devices/{device}/status/text`](https://wavepost.dev/api#status_post_text) |
| `POST /api/{session}/send-video-storie` | [`POST /v1/devices/{device}/status/video`](https://wavepost.dev/api#status_post_video) |

## Calls

| WPPConnect server | WavePost |
| --- | --- |
| `POST /api/{session}/reject-call` | [`POST /v1/devices/{device}/calls/{call}/reject`](https://wavepost.dev/api#calls_reject) |

## Labels

| WPPConnect server | WavePost | Note |
| --- | --- | --- |
| `GET /api/{session}/get-all-labels` | [`GET /v1/devices/{device}/labels`](https://wavepost.dev/api#labels_list) |  |
| `POST /api/{session}/add-new-label` | [`PUT /v1/devices/{device}/labels/{label}`](https://wavepost.dev/api#labels_save) |  |
| `POST /api/{session}/add-or-remove-label` | [`POST /v1/devices/{device}/labels/{label}/chats/{chat}`](https://wavepost.dev/api#labels_add)<br>[`DELETE /v1/devices/{device}/labels/{label}/chats/{chat}`](https://wavepost.dev/api#labels_take) |  |
| `PUT /api/{session}/delete-all-labels` | [`GET /v1/devices/{device}/labels`](https://wavepost.dev/api#labels_list)<br>[`DELETE /v1/devices/{device}/labels/{label}`](https://wavepost.dev/api#labels_delete) | One label at a time |
| `PUT /api/{session}/delete-label/{id}` | [`DELETE /v1/devices/{device}/labels/{label}`](https://wavepost.dev/api#labels_delete) |  |

## Profile

| WPPConnect server | WavePost |
| --- | --- |
| `POST /api/{session}/change-username` | [`PUT /v1/devices/{device}/profile/name`](https://wavepost.dev/api#profile_set_name) |
| `POST /api/{session}/profile-status` | [`PUT /v1/devices/{device}/profile/about`](https://wavepost.dev/api#profile_set_about) |
| `POST /api/{session}/set-online-presence` | [`PUT /v1/devices/{device}/profile/presence`](https://wavepost.dev/api#profile_presence) |
| `POST /api/{session}/set-profile-pic` | [`PUT /v1/devices/{device}/profile/picture`](https://wavepost.dev/api#profile_set_picture) |

## Business and catalog

| WPPConnect server | WavePost |
| --- | --- |
| `GET /api/{session}/get-business-profiles-products` | [`GET /v1/devices/{device}/business/{business}/products`](https://wavepost.dev/api#business_products) |
| `GET /api/{session}/get-collections` | [`GET /v1/devices/{device}/business/{business}/collections`](https://wavepost.dev/api#business_collections) |
| `GET /api/{session}/get-product-by-id` | [`GET /v1/devices/{device}/business/{business}/products`](https://wavepost.dev/api#business_products) |
| `GET /api/{session}/get-products` | [`GET /v1/devices/{device}/business/{business}/products`](https://wavepost.dev/api#business_products) |
| `POST /api/{session}/add-product` | [`POST /v1/devices/{device}/business/products`](https://wavepost.dev/api#business_add_product) |
| `POST /api/{session}/add-product-image` | [`PATCH /v1/devices/{device}/business/products/{product}`](https://wavepost.dev/api#business_change_product) |
| `POST /api/{session}/change-product-image` | [`PATCH /v1/devices/{device}/business/products/{product}`](https://wavepost.dev/api#business_change_product) |
| `POST /api/{session}/create-collection` | [`POST /v1/devices/{device}/business/collections`](https://wavepost.dev/api#business_add_collection) |
| `POST /api/{session}/del-collection` | [`DELETE /v1/devices/{device}/business/collections/{collection}`](https://wavepost.dev/api#business_delete_collection) |
| `POST /api/{session}/del-products` | [`DELETE /v1/devices/{device}/business/products/{product}`](https://wavepost.dev/api#business_delete_product) |
| `POST /api/{session}/edit-business-profile` | [`PATCH /v1/devices/{device}/business`](https://wavepost.dev/api#business_change) |
| `POST /api/{session}/edit-collection` | [`PATCH /v1/devices/{device}/business/collections/{collection}`](https://wavepost.dev/api#business_change_collection) |
| `POST /api/{session}/edit-product` | [`PATCH /v1/devices/{device}/business/products/{product}`](https://wavepost.dev/api#business_change_product) |
| `POST /api/{session}/remove-product-image` | [`PATCH /v1/devices/{device}/business/products/{product}`](https://wavepost.dev/api#business_change_product) |
| `POST /api/{session}/set-cart-enabled` | [`PATCH /v1/devices/{device}/business`](https://wavepost.dev/api#business_change) |
| `POST /api/{session}/set-product-visibility` | [`PATCH /v1/devices/{device}/business/products/{product}`](https://wavepost.dev/api#business_change_product) |

## Keys

| WPPConnect server | WavePost |
| --- | --- |
| `POST /api/{session}/{secretkey}/generate-token` | [`POST /v1/keys`](https://wavepost.dev/api#keys_create) |

## Server

| WPPConnect server | WavePost | Note |
| --- | --- | --- |
| `GET /api-docs` | `/v1/openapi.json` |  |
| `GET /api/{secretkey}/backup-sessions` | `wavepost backup` |  |
| `GET /api/{session}/get-battery-level` | Not possible | WhatsApp does not tell a linked device the battery level any more |
| `GET /healthz` | `/health` |  |
| `GET /metrics` | `/metrics` |  |
| `GET /unhealthy` | [`GET /v1/server/health`](https://wavepost.dev/api#server_health) |  |
| `POST /api/backup-sessions` | `wavepost backup` |  |
| `POST /api/{secretkey}/restore-sessions` | `wavepost restore` |  |

## No counterpart in WavePost

WavePost has nothing like these routes. They belong to the way WPPConnect server is built.

| WPPConnect server | What it is |
| --- | --- |
| `GET /api/{session}/take-screenshot` | Picture of the browser it runs WhatsApp in |
| `POST /api/{session}/chatwoot` | Address that Chatwoot itself calls |
| `POST /api/{session}/set-limit` | It changes limits inside WhatsApp Web in a browser, which WavePost does not run |
