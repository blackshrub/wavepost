<!-- Made by scripts/routes.mjs from docs/switch/routes. Change the table there and run the script. -->

# From WPPConnect server to Wigwag

[WPPConnect server](https://github.com/wppconnect-team/wppconnect-server) has 159 routes. For 149 of them Wigwag has an operation, and for 6 another way, such as an address or a command. WhatsApp itself no longer allows 1 of them. The other 3 have [no counterpart](#no-counterpart-in-wigwag).

Counted: every route in its route file, in version 2.10.117, commit 00a0e57 of 2026-12-25. The Wigwag side follows the main branch, so an operation can be newer than the last release.

Names of fields and the shape of an answer differ. Follow a link to see the fields. Where we know that a part is missing in Wigwag, the note says so.
Found a mistake? [Open an issue](https://github.com/blackshrub/wigwag/issues/new) with the route, or correct [the table](routes/wppconnect.tsv).

## Numbers

| WPPConnect server | Wigwag |
| --- | --- |
| `GET /api/{secretkey}/show-all-sessions` | [`GET /v1/devices`](https://wigwag.tesarg.com/api#devices_list) |
| `GET /api/{session}/check-connection-session` | [`GET /v1/devices/{device}`](https://wigwag.tesarg.com/api#devices_get) |
| `GET /api/{session}/get-phone-number` | [`GET /v1/devices/{device}`](https://wigwag.tesarg.com/api#devices_get) |
| `GET /api/{session}/host-device` | [`GET /v1/devices/{device}`](https://wigwag.tesarg.com/api#devices_get) |
| `GET /api/{session}/qrcode-session` | [`GET /v1/devices/{device}/qr`](https://wigwag.tesarg.com/api#devices_qr) |
| `GET /api/{session}/status-session` | [`GET /v1/devices/{device}`](https://wigwag.tesarg.com/api#devices_get) |
| `POST /api/show-all-sessions` | [`GET /v1/devices`](https://wigwag.tesarg.com/api#devices_list) |
| `POST /api/{secretkey}/start-all` | [`POST /v1/devices/start`](https://wigwag.tesarg.com/api#devices_start_many) |
| `POST /api/{session}/close-session` | [`POST /v1/devices/{device}/stop`](https://wigwag.tesarg.com/api#devices_stop) |
| `POST /api/{session}/logout-session` | [`POST /v1/devices/{device}/logout`](https://wigwag.tesarg.com/api#devices_logout) |
| `POST /api/{session}/start-session` | [`POST /v1/devices`](https://wigwag.tesarg.com/api#devices_create)<br>[`POST /v1/devices/{device}/start`](https://wigwag.tesarg.com/api#devices_start) |
| `POST /api/{session}/{secretkey}/clear-session-data` | [`DELETE /v1/devices/{device}`](https://wigwag.tesarg.com/api#devices_delete) |

## Messages

| WPPConnect server | Wigwag | Note |
| --- | --- | --- |
| `GET /api/{session}/all-messages-in-chat/{phone}` | [`GET /v1/devices/{device}/messages`](https://wigwag.tesarg.com/api#messages_list) |  |
| `GET /api/{session}/get-media-by-message/{messageId}` | [`GET /v1/devices/{device}/messages/{id}/file`](https://wigwag.tesarg.com/api#messages_file) |  |
| `GET /api/{session}/get-messages/{phone}` | [`GET /v1/devices/{device}/messages`](https://wigwag.tesarg.com/api#messages_list) |  |
| `GET /api/{session}/get-order-by-messageId/{messageId}` | [`GET /v1/devices/{device}/messages/{id}/order`](https://wigwag.tesarg.com/api#messages_order) |  |
| `GET /api/{session}/get-platform-from-message/{messageId}` | [`GET /v1/devices/{device}/messages/{id}`](https://wigwag.tesarg.com/api#messages_get) | The field `written_on` |
| `GET /api/{session}/message-by-id/{messageId}` | [`GET /v1/devices/{device}/messages/{id}`](https://wigwag.tesarg.com/api#messages_get) |  |
| `GET /api/{session}/reactions/{id}` | [`GET /v1/devices/{device}/messages/{id}/reactions`](https://wigwag.tesarg.com/api#messages_reactions) |  |
| `GET /api/{session}/votes/{id}` | [`GET /v1/devices/{device}/messages/{id}/votes`](https://wigwag.tesarg.com/api#messages_votes) |  |
| `POST /api/{session}/contact-vcard` | [`POST /v1/devices/{device}/messages/contacts`](https://wigwag.tesarg.com/api#messages_send_contacts) |  |
| `POST /api/{session}/delete-message` | [`DELETE /v1/devices/{device}/messages/{id}`](https://wigwag.tesarg.com/api#messages_revoke)<br>[`POST /v1/devices/{device}/messages/{id}/delete-for-me`](https://wigwag.tesarg.com/api#messages_delete_for_me) |  |
| `POST /api/{session}/download-media` | [`GET /v1/devices/{device}/messages/{id}/file`](https://wigwag.tesarg.com/api#messages_file) |  |
| `POST /api/{session}/edit-message` | [`PUT /v1/devices/{device}/messages/{id}`](https://wigwag.tesarg.com/api#messages_edit) |  |
| `POST /api/{session}/forward-messages` | [`POST /v1/devices/{device}/messages/{id}/forward`](https://wigwag.tesarg.com/api#messages_forward) |  |
| `POST /api/{session}/react-message` | [`PUT /v1/devices/{device}/messages/{id}/reaction`](https://wigwag.tesarg.com/api#messages_react)<br>[`DELETE /v1/devices/{device}/messages/{id}/reaction`](https://wigwag.tesarg.com/api#messages_unreact) |  |
| `POST /api/{session}/send-buttons` | [`POST /v1/devices/{device}/messages/buttons`](https://wigwag.tesarg.com/api#messages_send_buttons) |  |
| `POST /api/{session}/send-carousel` | [`POST /v1/devices/{device}/messages/carousel`](https://wigwag.tesarg.com/api#messages_send_carousel) |  |
| `POST /api/{session}/send-file` | [`POST /v1/devices/{device}/messages/document`](https://wigwag.tesarg.com/api#messages_send_document) |  |
| `POST /api/{session}/send-file-base64` | [`POST /v1/devices/{device}/messages/document`](https://wigwag.tesarg.com/api#messages_send_document) |  |
| `POST /api/{session}/send-image` | [`POST /v1/devices/{device}/messages/image`](https://wigwag.tesarg.com/api#messages_send_image) |  |
| `POST /api/{session}/send-link-catalog` | [`POST /v1/devices/{device}/messages/catalog`](https://wigwag.tesarg.com/api#messages_send_catalog) |  |
| `POST /api/{session}/send-link-preview` | [`POST /v1/devices/{device}/messages/link`](https://wigwag.tesarg.com/api#messages_send_link) |  |
| `POST /api/{session}/send-list-message` | [`POST /v1/devices/{device}/messages/list`](https://wigwag.tesarg.com/api#messages_send_list) |  |
| `POST /api/{session}/send-location` | [`POST /v1/devices/{device}/messages/location`](https://wigwag.tesarg.com/api#messages_send_location) |  |
| `POST /api/{session}/send-mentioned` | [`POST /v1/devices/{device}/messages/text`](https://wigwag.tesarg.com/api#messages_send_text) |  |
| `POST /api/{session}/send-message` | [`POST /v1/devices/{device}/messages/text`](https://wigwag.tesarg.com/api#messages_send_text) |  |
| `POST /api/{session}/send-order-message` | [`POST /v1/devices/{device}/messages/order`](https://wigwag.tesarg.com/api#messages_send_order) |  |
| `POST /api/{session}/send-pix-key` | [`POST /v1/devices/{device}/messages/buttons`](https://wigwag.tesarg.com/api#messages_send_buttons) | A button of the kind `pix` |
| `POST /api/{session}/send-poll-message` | [`POST /v1/devices/{device}/messages/poll`](https://wigwag.tesarg.com/api#messages_send_poll) |  |
| `POST /api/{session}/send-reply` | [`POST /v1/devices/{device}/messages/text`](https://wigwag.tesarg.com/api#messages_send_text) |  |
| `POST /api/{session}/send-sticker` | [`POST /v1/devices/{device}/messages/sticker`](https://wigwag.tesarg.com/api#messages_send_sticker) |  |
| `POST /api/{session}/send-sticker-gif` | [`POST /v1/devices/{device}/messages/sticker`](https://wigwag.tesarg.com/api#messages_send_sticker) |  |
| `POST /api/{session}/send-voice` | [`POST /v1/devices/{device}/messages/voice`](https://wigwag.tesarg.com/api#messages_send_voice) |  |
| `POST /api/{session}/send-voice-base64` | [`POST /v1/devices/{device}/messages/voice`](https://wigwag.tesarg.com/api#messages_send_voice) |  |
| `POST /api/{session}/star-message` | [`POST /v1/devices/{device}/messages/{id}/star`](https://wigwag.tesarg.com/api#messages_star)<br>[`DELETE /v1/devices/{device}/messages/{id}/star`](https://wigwag.tesarg.com/api#messages_unstar) |  |

## Chats

| WPPConnect server | Wigwag | Note |
| --- | --- | --- |
| `GET /api/{session}/all-broadcast-list` | [`GET /v1/devices/{device}/chats`](https://wigwag.tesarg.com/api#chats_list) | With `kind=list` |
| `GET /api/{session}/all-chats` | [`GET /v1/devices/{device}/chats`](https://wigwag.tesarg.com/api#chats_list) |  |
| `GET /api/{session}/all-chats-archived` | [`GET /v1/devices/{device}/chats`](https://wigwag.tesarg.com/api#chats_list) |  |
| `GET /api/{session}/all-chats-with-messages` | [`GET /v1/devices/{device}/chats`](https://wigwag.tesarg.com/api#chats_list) |  |
| `GET /api/{session}/all-new-messages` | [`GET /v1/devices/{device}/chats`](https://wigwag.tesarg.com/api#chats_list)<br>[`GET /v1/devices/{device}/messages`](https://wigwag.tesarg.com/api#messages_list) |  |
| `GET /api/{session}/all-unread-messages` | [`GET /v1/devices/{device}/chats`](https://wigwag.tesarg.com/api#chats_list)<br>[`GET /v1/devices/{device}/messages`](https://wigwag.tesarg.com/api#messages_list) |  |
| `GET /api/{session}/chat-by-id/{phone}` | [`GET /v1/devices/{device}/chats/{chat}`](https://wigwag.tesarg.com/api#chats_get) |  |
| `GET /api/{session}/list-mutes/{type}` | [`GET /v1/devices/{device}/chats`](https://wigwag.tesarg.com/api#chats_list) |  |
| `GET /api/{session}/load-messages-in-chat/{phone}` | [`POST /v1/devices/{device}/chats/{chat}/history`](https://wigwag.tesarg.com/api#chats_load_history)<br>[`GET /v1/devices/{device}/messages`](https://wigwag.tesarg.com/api#messages_list) |  |
| `GET /api/{session}/unread-messages` | [`GET /v1/devices/{device}/chats`](https://wigwag.tesarg.com/api#chats_list)<br>[`GET /v1/devices/{device}/messages`](https://wigwag.tesarg.com/api#messages_list) |  |
| `POST /api/{session}/archive-all-chats` | [`GET /v1/devices/{device}/chats`](https://wigwag.tesarg.com/api#chats_list)<br>[`POST /v1/devices/{device}/chats/{chat}/archive`](https://wigwag.tesarg.com/api#chats_archive) | One chat at a time |
| `POST /api/{session}/archive-chat` | [`POST /v1/devices/{device}/chats/{chat}/archive`](https://wigwag.tesarg.com/api#chats_archive)<br>[`DELETE /v1/devices/{device}/chats/{chat}/archive`](https://wigwag.tesarg.com/api#chats_unarchive) |  |
| `POST /api/{session}/chat-state` | [`POST /v1/devices/{device}/chats/{chat}/typing`](https://wigwag.tesarg.com/api#chats_typing) |  |
| `POST /api/{session}/clear-all-chats` | [`GET /v1/devices/{device}/chats`](https://wigwag.tesarg.com/api#chats_list)<br>[`POST /v1/devices/{device}/chats/{chat}/clear`](https://wigwag.tesarg.com/api#chats_clear) | One chat at a time |
| `POST /api/{session}/clear-chat` | [`POST /v1/devices/{device}/chats/{chat}/clear`](https://wigwag.tesarg.com/api#chats_clear) |  |
| `POST /api/{session}/delete-all-chats` | [`GET /v1/devices/{device}/chats`](https://wigwag.tesarg.com/api#chats_list)<br>[`DELETE /v1/devices/{device}/chats/{chat}`](https://wigwag.tesarg.com/api#chats_delete) | One chat at a time |
| `POST /api/{session}/delete-chat` | [`DELETE /v1/devices/{device}/chats/{chat}`](https://wigwag.tesarg.com/api#chats_delete) |  |
| `POST /api/{session}/list-chats` | [`GET /v1/devices/{device}/chats`](https://wigwag.tesarg.com/api#chats_list) |  |
| `POST /api/{session}/mark-unseen` | [`POST /v1/devices/{device}/chats/{chat}/unread`](https://wigwag.tesarg.com/api#chats_unread) |  |
| `POST /api/{session}/pin-chat` | [`POST /v1/devices/{device}/chats/{chat}/pin`](https://wigwag.tesarg.com/api#chats_pin)<br>[`DELETE /v1/devices/{device}/chats/{chat}/pin`](https://wigwag.tesarg.com/api#chats_unpin) |  |
| `POST /api/{session}/recording` | [`POST /v1/devices/{device}/chats/{chat}/typing`](https://wigwag.tesarg.com/api#chats_typing) |  |
| `POST /api/{session}/send-mute` | [`POST /v1/devices/{device}/chats/{chat}/mute`](https://wigwag.tesarg.com/api#chats_mute)<br>[`DELETE /v1/devices/{device}/chats/{chat}/mute`](https://wigwag.tesarg.com/api#chats_unmute) |  |
| `POST /api/{session}/send-seen` | [`DELETE /v1/devices/{device}/chats/{chat}/unread`](https://wigwag.tesarg.com/api#chats_read)<br>[`POST /v1/devices/{device}/messages/{id}/read`](https://wigwag.tesarg.com/api#messages_read) |  |
| `POST /api/{session}/temporary-messages` | [`PUT /v1/devices/{device}/chats/{chat}/disappearing`](https://wigwag.tesarg.com/api#chats_disappearing) |  |
| `POST /api/{session}/typing` | [`POST /v1/devices/{device}/chats/{chat}/typing`](https://wigwag.tesarg.com/api#chats_typing) |  |

## Contacts

| WPPConnect server | Wigwag |
| --- | --- |
| `GET /api/{session}/all-contacts` | [`GET /v1/devices/{device}/contacts`](https://wigwag.tesarg.com/api#contacts_list) |
| `GET /api/{session}/blocklist` | [`GET /v1/devices/{device}/blocks`](https://wigwag.tesarg.com/api#contacts_blocked) |
| `GET /api/{session}/chat-is-online/{phone}` | [`GET /v1/devices/{device}/contacts/{contact}/presence`](https://wigwag.tesarg.com/api#contacts_presence) |
| `GET /api/{session}/check-number-status/{phone}` | [`POST /v1/devices/{device}/contacts/check`](https://wigwag.tesarg.com/api#contacts_check) |
| `GET /api/{session}/contact/pn-lid/{pnLid}` | [`POST /v1/devices/{device}/contacts/check`](https://wigwag.tesarg.com/api#contacts_check)<br>[`GET /v1/devices/{device}/contacts/{contact}/info`](https://wigwag.tesarg.com/api#contacts_info) |
| `GET /api/{session}/contact/{phone}` | [`GET /v1/devices/{device}/contacts/{contact}`](https://wigwag.tesarg.com/api#contacts_get) |
| `GET /api/{session}/last-seen/{phone}` | [`GET /v1/devices/{device}/contacts/{contact}/presence`](https://wigwag.tesarg.com/api#contacts_presence) |
| `GET /api/{session}/profile-pic/{phone}` | [`GET /v1/devices/{device}/contacts/{contact}/picture`](https://wigwag.tesarg.com/api#contacts_picture) |
| `GET /api/{session}/profile-status/{phone}` | [`GET /v1/devices/{device}/contacts/{contact}/info`](https://wigwag.tesarg.com/api#contacts_info) |
| `GET /api/{session}/profile/{phone}` | [`GET /v1/devices/{device}/contacts/{contact}/info`](https://wigwag.tesarg.com/api#contacts_info) |
| `POST /api/{session}/block-contact` | [`POST /v1/devices/{device}/contacts/{contact}/block`](https://wigwag.tesarg.com/api#contacts_block) |
| `POST /api/{session}/subscribe-presence` | [`POST /v1/devices/{device}/contacts/{contact}/watch`](https://wigwag.tesarg.com/api#contacts_watch) |
| `POST /api/{session}/unblock-contact` | [`DELETE /v1/devices/{device}/contacts/{contact}/block`](https://wigwag.tesarg.com/api#contacts_unblock) |

## Groups

| WPPConnect server | Wigwag | Note |
| --- | --- | --- |
| `GET /api/{session}/all-groups` | [`GET /v1/devices/{device}/groups`](https://wigwag.tesarg.com/api#groups_list) |  |
| `GET /api/{session}/common-groups/{wid}` | [`GET /v1/devices/{device}/groups`](https://wigwag.tesarg.com/api#groups_list) | The field `member` |
| `GET /api/{session}/group-admins/{groupId}` | [`GET /v1/devices/{device}/groups/{group}`](https://wigwag.tesarg.com/api#groups_get) |  |
| `GET /api/{session}/group-info/{groupId}` | [`GET /v1/devices/{device}/groups/{group}`](https://wigwag.tesarg.com/api#groups_get) |  |
| `GET /api/{session}/group-invite-link/{groupId}` | [`GET /v1/devices/{device}/groups/{group}/invite`](https://wigwag.tesarg.com/api#groups_invite) |  |
| `GET /api/{session}/group-members-ids/{groupId}` | [`GET /v1/devices/{device}/groups/{group}`](https://wigwag.tesarg.com/api#groups_get) |  |
| `GET /api/{session}/group-members/{groupId}` | [`GET /v1/devices/{device}/groups/{group}`](https://wigwag.tesarg.com/api#groups_get) |  |
| `GET /api/{session}/group-revoke-link/{groupId}` | [`POST /v1/devices/{device}/groups/{group}/invite/reset`](https://wigwag.tesarg.com/api#groups_reset_invite) |  |
| `POST /api/{session}/add-participant-group` | [`POST /v1/devices/{device}/groups/{group}/participants`](https://wigwag.tesarg.com/api#groups_add) |  |
| `POST /api/{session}/change-privacy-group` | [`PATCH /v1/devices/{device}/groups/{group}/settings`](https://wigwag.tesarg.com/api#groups_settings) |  |
| `POST /api/{session}/create-group` | [`POST /v1/devices/{device}/groups`](https://wigwag.tesarg.com/api#groups_create) |  |
| `POST /api/{session}/demote-participant-group` | [`POST /v1/devices/{device}/groups/{group}/participants/demote`](https://wigwag.tesarg.com/api#groups_demote) |  |
| `POST /api/{session}/group-description` | [`PUT /v1/devices/{device}/groups/{group}/description`](https://wigwag.tesarg.com/api#groups_describe) |  |
| `POST /api/{session}/group-info-from-invite-link` | [`GET /v1/devices/{device}/groups/preview`](https://wigwag.tesarg.com/api#groups_preview) |  |
| `POST /api/{session}/group-pic` | [`PUT /v1/devices/{device}/groups/{group}/picture`](https://wigwag.tesarg.com/api#groups_set_picture) |  |
| `POST /api/{session}/group-property` | [`PATCH /v1/devices/{device}/groups/{group}/settings`](https://wigwag.tesarg.com/api#groups_settings) |  |
| `POST /api/{session}/group-subject` | [`PUT /v1/devices/{device}/groups/{group}/name`](https://wigwag.tesarg.com/api#groups_rename) |  |
| `POST /api/{session}/join-code` | [`POST /v1/devices/{device}/groups/join`](https://wigwag.tesarg.com/api#groups_join) |  |
| `POST /api/{session}/leave-group` | [`POST /v1/devices/{device}/groups/{group}/leave`](https://wigwag.tesarg.com/api#groups_leave) |  |
| `POST /api/{session}/messages-admins-only` | [`PATCH /v1/devices/{device}/groups/{group}/settings`](https://wigwag.tesarg.com/api#groups_settings) |  |
| `POST /api/{session}/promote-participant-group` | [`POST /v1/devices/{device}/groups/{group}/participants/promote`](https://wigwag.tesarg.com/api#groups_promote) |  |
| `POST /api/{session}/remove-participant-group` | [`POST /v1/devices/{device}/groups/{group}/participants/remove`](https://wigwag.tesarg.com/api#groups_remove) |  |

## Communities

| WPPConnect server | Wigwag |
| --- | --- |
| `GET /api/{session}/community-participants/{id}` | [`GET /v1/devices/{device}/communities/{community}/participants`](https://wigwag.tesarg.com/api#communities_participants) |
| `POST /api/{session}/add-community-subgroup` | [`POST /v1/devices/{device}/communities/{community}/groups`](https://wigwag.tesarg.com/api#communities_link) |
| `POST /api/{session}/create-community` | [`POST /v1/devices/{device}/communities`](https://wigwag.tesarg.com/api#communities_create) |
| `POST /api/{session}/deactivate-community` | [`DELETE /v1/devices/{device}/communities/{community}`](https://wigwag.tesarg.com/api#communities_close) |
| `POST /api/{session}/demote-community-participant` | [`POST /v1/devices/{device}/communities/{community}/admins/demote`](https://wigwag.tesarg.com/api#communities_demote) |
| `POST /api/{session}/promote-community-participant` | [`POST /v1/devices/{device}/communities/{community}/admins`](https://wigwag.tesarg.com/api#communities_promote) |
| `POST /api/{session}/remove-community-subgroup` | [`POST /v1/devices/{device}/communities/{community}/groups/unlink`](https://wigwag.tesarg.com/api#communities_unlink) |

## Channels

| WPPConnect server | Wigwag |
| --- | --- |
| `DELETE /api/{session}/newsletter/{id}` | [`DELETE /v1/devices/{device}/channels/{channel}`](https://wigwag.tesarg.com/api#channels_delete) |
| `POST /api/{session}/mute-newsletter/{id}` | [`POST /v1/devices/{device}/channels/{channel}/mute`](https://wigwag.tesarg.com/api#channels_mute)<br>[`DELETE /v1/devices/{device}/channels/{channel}/mute`](https://wigwag.tesarg.com/api#channels_unmute) |
| `POST /api/{session}/newsletter` | [`POST /v1/devices/{device}/channels`](https://wigwag.tesarg.com/api#channels_create) |
| `PUT /api/{session}/newsletter/{id}` | [`PATCH /v1/devices/{device}/channels/{channel}`](https://wigwag.tesarg.com/api#channels_update) |

## Status

| WPPConnect server | Wigwag |
| --- | --- |
| `POST /api/{session}/send-image-storie` | [`POST /v1/devices/{device}/status/image`](https://wigwag.tesarg.com/api#status_post_image) |
| `POST /api/{session}/send-status` | [`POST /v1/devices/{device}/status/text`](https://wigwag.tesarg.com/api#status_post_text) |
| `POST /api/{session}/send-text-storie` | [`POST /v1/devices/{device}/status/text`](https://wigwag.tesarg.com/api#status_post_text) |
| `POST /api/{session}/send-video-storie` | [`POST /v1/devices/{device}/status/video`](https://wigwag.tesarg.com/api#status_post_video) |

## Calls

| WPPConnect server | Wigwag |
| --- | --- |
| `POST /api/{session}/reject-call` | [`POST /v1/devices/{device}/calls/{call}/reject`](https://wigwag.tesarg.com/api#calls_reject) |

## Labels

| WPPConnect server | Wigwag | Note |
| --- | --- | --- |
| `GET /api/{session}/get-all-labels` | [`GET /v1/devices/{device}/labels`](https://wigwag.tesarg.com/api#labels_list) |  |
| `POST /api/{session}/add-new-label` | [`PUT /v1/devices/{device}/labels/{label}`](https://wigwag.tesarg.com/api#labels_save) |  |
| `POST /api/{session}/add-or-remove-label` | [`POST /v1/devices/{device}/labels/{label}/chats/{chat}`](https://wigwag.tesarg.com/api#labels_add)<br>[`DELETE /v1/devices/{device}/labels/{label}/chats/{chat}`](https://wigwag.tesarg.com/api#labels_take) |  |
| `PUT /api/{session}/delete-all-labels` | [`GET /v1/devices/{device}/labels`](https://wigwag.tesarg.com/api#labels_list)<br>[`DELETE /v1/devices/{device}/labels/{label}`](https://wigwag.tesarg.com/api#labels_delete) | One label at a time |
| `PUT /api/{session}/delete-label/{id}` | [`DELETE /v1/devices/{device}/labels/{label}`](https://wigwag.tesarg.com/api#labels_delete) |  |

## Profile

| WPPConnect server | Wigwag |
| --- | --- |
| `POST /api/{session}/change-username` | [`PUT /v1/devices/{device}/profile/name`](https://wigwag.tesarg.com/api#profile_set_name) |
| `POST /api/{session}/profile-status` | [`PUT /v1/devices/{device}/profile/about`](https://wigwag.tesarg.com/api#profile_set_about) |
| `POST /api/{session}/set-online-presence` | [`PUT /v1/devices/{device}/profile/presence`](https://wigwag.tesarg.com/api#profile_presence) |
| `POST /api/{session}/set-profile-pic` | [`PUT /v1/devices/{device}/profile/picture`](https://wigwag.tesarg.com/api#profile_set_picture) |

## Business and catalog

| WPPConnect server | Wigwag |
| --- | --- |
| `GET /api/{session}/get-business-profiles-products` | [`GET /v1/devices/{device}/business/{business}/products`](https://wigwag.tesarg.com/api#business_products) |
| `GET /api/{session}/get-collections` | [`GET /v1/devices/{device}/business/{business}/collections`](https://wigwag.tesarg.com/api#business_collections) |
| `GET /api/{session}/get-product-by-id` | [`GET /v1/devices/{device}/business/{business}/products`](https://wigwag.tesarg.com/api#business_products) |
| `GET /api/{session}/get-products` | [`GET /v1/devices/{device}/business/{business}/products`](https://wigwag.tesarg.com/api#business_products) |
| `POST /api/{session}/add-product` | [`POST /v1/devices/{device}/business/products`](https://wigwag.tesarg.com/api#business_add_product) |
| `POST /api/{session}/add-product-image` | [`PATCH /v1/devices/{device}/business/products/{product}`](https://wigwag.tesarg.com/api#business_change_product) |
| `POST /api/{session}/change-product-image` | [`PATCH /v1/devices/{device}/business/products/{product}`](https://wigwag.tesarg.com/api#business_change_product) |
| `POST /api/{session}/create-collection` | [`POST /v1/devices/{device}/business/collections`](https://wigwag.tesarg.com/api#business_add_collection) |
| `POST /api/{session}/del-collection` | [`DELETE /v1/devices/{device}/business/collections/{collection}`](https://wigwag.tesarg.com/api#business_delete_collection) |
| `POST /api/{session}/del-products` | [`DELETE /v1/devices/{device}/business/products/{product}`](https://wigwag.tesarg.com/api#business_delete_product) |
| `POST /api/{session}/edit-business-profile` | [`PATCH /v1/devices/{device}/business`](https://wigwag.tesarg.com/api#business_change) |
| `POST /api/{session}/edit-collection` | [`PATCH /v1/devices/{device}/business/collections/{collection}`](https://wigwag.tesarg.com/api#business_change_collection) |
| `POST /api/{session}/edit-product` | [`PATCH /v1/devices/{device}/business/products/{product}`](https://wigwag.tesarg.com/api#business_change_product) |
| `POST /api/{session}/remove-product-image` | [`PATCH /v1/devices/{device}/business/products/{product}`](https://wigwag.tesarg.com/api#business_change_product) |
| `POST /api/{session}/set-cart-enabled` | [`PATCH /v1/devices/{device}/business`](https://wigwag.tesarg.com/api#business_change) |
| `POST /api/{session}/set-product-visibility` | [`PATCH /v1/devices/{device}/business/products/{product}`](https://wigwag.tesarg.com/api#business_change_product) |

## Keys

| WPPConnect server | Wigwag |
| --- | --- |
| `POST /api/{session}/{secretkey}/generate-token` | [`POST /v1/keys`](https://wigwag.tesarg.com/api#keys_create) |

## Server

| WPPConnect server | Wigwag | Note |
| --- | --- | --- |
| `GET /api-docs` | `/v1/openapi.json` |  |
| `GET /api/{secretkey}/backup-sessions` | `wigwag backup` |  |
| `GET /api/{session}/get-battery-level` | Not possible | WhatsApp does not tell a linked device the battery level any more |
| `GET /healthz` | `/health` |  |
| `GET /metrics` | `/metrics` |  |
| `GET /unhealthy` | [`GET /v1/server/health`](https://wigwag.tesarg.com/api#server_health) |  |
| `POST /api/backup-sessions` | `wigwag backup` |  |
| `POST /api/{secretkey}/restore-sessions` | `wigwag restore` |  |

## No counterpart in Wigwag

Wigwag has nothing like these routes. They belong to the way WPPConnect server is built.

| WPPConnect server | What it is |
| --- | --- |
| `GET /api/{session}/take-screenshot` | Picture of the browser it runs WhatsApp in |
| `POST /api/{session}/chatwoot` | Address that Chatwoot itself calls |
| `POST /api/{session}/set-limit` | It changes limits inside WhatsApp Web in a browser, which Wigwag does not run |
