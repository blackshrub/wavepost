<!-- Made by scripts/routes.mjs from docs/switch/routes. Change the table there and run the script. -->

# From WAHA to WavePost

[WAHA](https://github.com/devlikeapro/waha) has 197 routes. For 186 of them WavePost has an operation, and for 4 another way, such as an address or a command. The other 7 have [no counterpart](#no-counterpart-in-wavepost).

## At a glance

| | WAHA | WavePost |
| --- | --- | --- |
| Version | 2026.11 | 1.3 |
| Runs beside it | a browser, or none with other engines | nothing |
| Works without registering online | yes | yes |
| A plain send after a crash | lost | goes out |
| Failed webhook | 15 tries, in memory | tries for hours, on disk |
| Signed webhooks | yes | yes |
| Limit on new chats | no | on by default, waits |
| Send with an idempotency key | no | yes |
| Memory at rest | 537 MB | 30 MB |
| First answer after a start | 3.7 s | 0.14 s |

How each line was read or measured stands in [the comparison](../comparison.md), with everything else the two can do.

**Your numbers move without a new QR code when they run on NOWEB or GOWS.** `wavepost move` reads them from WAHA, with their chats, contacts and webhooks. With an engine that runs a browser each number needs one QR code, and the rest comes along. [How it goes](../move.md).

## Route by route

Counted: every route in its controllers, in version 2026.11.1, commit 985aa2d of 2026-12-02. The WavePost side follows the main branch, so an operation can be newer than the last release.

**The 79 routes most apps use answer here under the address they have in WAHA** and are marked "same address" below. [What stays the same](../waha.md). For the others:

Names of fields and the shape of an answer differ. Follow a link to see the fields. Where we know that a part is missing in WavePost, the note says so.
Found a mistake? [Open an issue](https://github.com/blackshrub/wavepost/issues/new) with the route, or correct [the table](routes/waha.tsv).

## Numbers

| WAHA | WavePost |
| --- | --- |
| `DELETE /api/sessions/{session}` | Same address, or [`DELETE /v1/devices/{device}`](https://wavepost.dev/api#devices_delete) |
| `GET /api/{session}/auth/passkey/challenge` | [`GET /v1/devices/{device}/passkey`](https://wavepost.dev/api#devices_passkey) |
| `GET /api/{session}/auth/passkey/confirmation` | [`GET /v1/devices/{device}/passkey`](https://wavepost.dev/api#devices_passkey) |
| `GET /api/{session}/auth/qr` | Same address, or [`GET /v1/devices/{device}/qr`](https://wavepost.dev/api#devices_qr) |
| `GET /api/{session}/profile` | Same address, or [`GET /v1/devices/{device}`](https://wavepost.dev/api#devices_get) |
| `GET /api/sessions/` | Same address, or [`GET /v1/devices`](https://wavepost.dev/api#devices_list) |
| `GET /api/sessions/{session}` | Same address, or [`GET /v1/devices/{device}`](https://wavepost.dev/api#devices_get) |
| `GET /api/sessions/{session}/capping` | [`GET /v1/devices/{device}/new-chat-limit`](https://wavepost.dev/api#devices_new_chat_limit) |
| `GET /api/sessions/{session}/me` | Same address, or [`GET /v1/devices/{device}`](https://wavepost.dev/api#devices_get) |
| `GET /api/sessions/{session}/timelock` | [`GET /v1/devices/{device}/new-chat-limit`](https://wavepost.dev/api#devices_new_chat_limit) |
| `POST /api/{session}/auth/passkey` | [`POST /v1/devices/{device}/passkey`](https://wavepost.dev/api#devices_answer_passkey) |
| `POST /api/{session}/auth/passkey/confirm` | [`POST /v1/devices/{device}/passkey/confirm`](https://wavepost.dev/api#devices_confirm_passkey) |
| `POST /api/{session}/auth/request-code` | Same address, or [`POST /v1/devices/{device}/pair-code`](https://wavepost.dev/api#devices_pair_code) |
| `POST /api/proxy/info` | [`GET /v1/devices/{device}/proxy`](https://wavepost.dev/api#devices_proxy) |
| `POST /api/proxy/probe/connect` | [`POST /v1/devices/{device}/proxy/check`](https://wavepost.dev/api#devices_check_proxy) |
| `POST /api/proxy/probe/http` | [`POST /v1/devices/{device}/proxy/check`](https://wavepost.dev/api#devices_check_proxy) |
| `POST /api/proxy/probe/websocket` | [`POST /v1/devices/{device}/proxy/check`](https://wavepost.dev/api#devices_check_proxy) |
| `POST /api/sessions` | Same address, or [`POST /v1/devices`](https://wavepost.dev/api#devices_create) |
| `POST /api/sessions/{session}/logout` | Same address, or [`POST /v1/devices/{device}/logout`](https://wavepost.dev/api#devices_logout) |
| `POST /api/sessions/{session}/proxy/info` | [`GET /v1/devices/{device}/proxy`](https://wavepost.dev/api#devices_proxy) |
| `POST /api/sessions/{session}/proxy/probe/connect` | [`POST /v1/devices/{device}/proxy/check`](https://wavepost.dev/api#devices_check_proxy) |
| `POST /api/sessions/{session}/proxy/probe/exit-ip` | [`POST /v1/devices/{device}/proxy/check`](https://wavepost.dev/api#devices_check_proxy) |
| `POST /api/sessions/{session}/proxy/probe/http` | [`POST /v1/devices/{device}/proxy/check`](https://wavepost.dev/api#devices_check_proxy) |
| `POST /api/sessions/{session}/proxy/probe/websocket` | [`POST /v1/devices/{device}/proxy/check`](https://wavepost.dev/api#devices_check_proxy) |
| `POST /api/sessions/{session}/restart` | Same address, or [`POST /v1/devices/{device}/reconnect`](https://wavepost.dev/api#devices_reconnect) |
| `POST /api/sessions/{session}/start` | Same address, or [`POST /v1/devices/{device}/start`](https://wavepost.dev/api#devices_start) |
| `POST /api/sessions/{session}/stop` | Same address, or [`POST /v1/devices/{device}/stop`](https://wavepost.dev/api#devices_stop) |
| `POST /api/sessions/logout/` | Same address, or [`POST /v1/devices/{device}/logout`](https://wavepost.dev/api#devices_logout) |
| `POST /api/sessions/start/` | Same address, or [`POST /v1/devices/{device}/start`](https://wavepost.dev/api#devices_start) |
| `POST /api/sessions/stop/` | Same address, or [`POST /v1/devices/{device}/stop`](https://wavepost.dev/api#devices_stop) |
| `PUT /api/sessions/{session}` | Same address, or [`PATCH /v1/devices/{device}/settings`](https://wavepost.dev/api#devices_change_settings)<br>[`PATCH /v1/devices/{device}/webhook`](https://wavepost.dev/api#devices_set_webhook)<br>[`PUT /v1/devices/{device}/proxy`](https://wavepost.dev/api#devices_set_proxy) |

## Messages

| WAHA | WavePost |
| --- | --- |
| `DELETE /api/{session}/chats/{chatId}/messages/{messageId}` | Same address, or [`DELETE /v1/devices/{device}/messages/{id}`](https://wavepost.dev/api#messages_revoke)<br>[`POST /v1/devices/{device}/messages/{id}/delete-for-me`](https://wavepost.dev/api#messages_delete_for_me) |
| `GET /api/{session}/chats/{chatId}/messages` | Same address, or [`GET /v1/devices/{device}/messages`](https://wavepost.dev/api#messages_list) |
| `GET /api/{session}/chats/{chatId}/messages/{messageId}` | Same address, or [`GET /v1/devices/{device}/messages/{id}`](https://wavepost.dev/api#messages_get) |
| `GET /api/{session}/new-message-id` | [`GET /v1/devices/{device}/new-message-id`](https://wavepost.dev/api#messages_new_id) |
| `GET /api/files/{session}/*parts` | [`GET /v1/devices/{device}/messages/{id}/file`](https://wavepost.dev/api#messages_file) |
| `GET /api/messages` | Same address, or [`GET /v1/devices/{device}/messages`](https://wavepost.dev/api#messages_list) |
| `GET /api/s3/{bucket}/*parts` | [`GET /v1/devices/{device}/messages/{id}/file`](https://wavepost.dev/api#messages_file) |
| `GET /api/sendText` | Same address, or [`POST /v1/devices/{device}/messages/text`](https://wavepost.dev/api#messages_send_text) |
| `POST /api/{session}/chats/{chatId}/messages/{messageId}/pin` | [`POST /v1/devices/{device}/messages/{id}/pin`](https://wavepost.dev/api#messages_pin) |
| `POST /api/{session}/chats/{chatId}/messages/{messageId}/unpin` | [`DELETE /v1/devices/{device}/messages/{id}/pin`](https://wavepost.dev/api#messages_unpin) |
| `POST /api/{session}/events` | [`POST /v1/devices/{device}/messages/event`](https://wavepost.dev/api#messages_send_event) |
| `POST /api/{session}/events/{id}/cancel` | [`POST /v1/devices/{device}/messages/{id}/call-off`](https://wavepost.dev/api#messages_call_off) |
| `POST /api/forwardMessage` | Same address, or [`POST /v1/devices/{device}/messages/{id}/forward`](https://wavepost.dev/api#messages_forward) |
| `POST /api/reply` | Same address, or [`POST /v1/devices/{device}/messages/text`](https://wavepost.dev/api#messages_send_text) |
| `POST /api/send/buttons/reply` | [`POST /v1/devices/{device}/messages/{id}/press`](https://wavepost.dev/api#messages_press) |
| `POST /api/send/link-custom-preview` | [`POST /v1/devices/{device}/messages/link`](https://wavepost.dev/api#messages_send_link) |
| `POST /api/sendButtons` | Same address, or [`POST /v1/devices/{device}/messages/buttons`](https://wavepost.dev/api#messages_send_buttons) |
| `POST /api/sendContactVcard` | Same address, or [`POST /v1/devices/{device}/messages/contacts`](https://wavepost.dev/api#messages_send_contacts) |
| `POST /api/sendFile` | Same address, or [`POST /v1/devices/{device}/messages/document`](https://wavepost.dev/api#messages_send_document) |
| `POST /api/sendImage` | Same address, or [`POST /v1/devices/{device}/messages/image`](https://wavepost.dev/api#messages_send_image) |
| `POST /api/sendLinkPreview` | Same address, or [`POST /v1/devices/{device}/messages/link`](https://wavepost.dev/api#messages_send_link) |
| `POST /api/sendList` | Same address, or [`POST /v1/devices/{device}/messages/list`](https://wavepost.dev/api#messages_send_list) |
| `POST /api/sendLocation` | Same address, or [`POST /v1/devices/{device}/messages/location`](https://wavepost.dev/api#messages_send_location) |
| `POST /api/sendPoll` | Same address, or [`POST /v1/devices/{device}/messages/poll`](https://wavepost.dev/api#messages_send_poll) |
| `POST /api/sendPollVote` | [`PUT /v1/devices/{device}/messages/{id}/vote`](https://wavepost.dev/api#messages_vote) |
| `POST /api/sendSeen` | Same address, or [`POST /v1/devices/{device}/messages/{id}/read`](https://wavepost.dev/api#messages_read)<br>[`DELETE /v1/devices/{device}/chats/{chat}/unread`](https://wavepost.dev/api#chats_read) |
| `POST /api/sendSticker` | Same address, or [`POST /v1/devices/{device}/messages/sticker`](https://wavepost.dev/api#messages_send_sticker) |
| `POST /api/sendText` | Same address, or [`POST /v1/devices/{device}/messages/text`](https://wavepost.dev/api#messages_send_text) |
| `POST /api/sendVideo` | Same address, or [`POST /v1/devices/{device}/messages/video`](https://wavepost.dev/api#messages_send_video)<br>[`POST /v1/devices/{device}/messages/video-note`](https://wavepost.dev/api#messages_send_video_note) |
| `POST /api/sendVoice` | Same address, or [`POST /v1/devices/{device}/messages/voice`](https://wavepost.dev/api#messages_send_voice) |
| `PUT /api/{session}/chats/{chatId}/messages/{messageId}` | Same address, or [`PUT /v1/devices/{device}/messages/{id}`](https://wavepost.dev/api#messages_edit) |
| `PUT /api/reaction` | Same address, or [`PUT /v1/devices/{device}/messages/{id}/reaction`](https://wavepost.dev/api#messages_react)<br>[`DELETE /v1/devices/{device}/messages/{id}/reaction`](https://wavepost.dev/api#messages_unreact) |
| `PUT /api/star` | Same address, or [`POST /v1/devices/{device}/messages/{id}/star`](https://wavepost.dev/api#messages_star)<br>[`DELETE /v1/devices/{device}/messages/{id}/star`](https://wavepost.dev/api#messages_unstar) |

## Chats

| WAHA | WavePost |
| --- | --- |
| `DELETE /api/{session}/chats/{chatId}` | Same address, or [`DELETE /v1/devices/{device}/chats/{chat}`](https://wavepost.dev/api#chats_delete) |
| `DELETE /api/{session}/chats/{chatId}/messages` | [`POST /v1/devices/{device}/chats/{chat}/clear`](https://wavepost.dev/api#chats_clear) |
| `GET /api/{session}/chats` | Same address, or [`GET /v1/devices/{device}/chats`](https://wavepost.dev/api#chats_list) |
| `GET /api/{session}/chats/overview` | Same address, or [`GET /v1/devices/{device}/chats`](https://wavepost.dev/api#chats_list) |
| `POST /api/{session}/chats/{chatId}/archive` | Same address, or [`POST /v1/devices/{device}/chats/{chat}/archive`](https://wavepost.dev/api#chats_archive) |
| `POST /api/{session}/chats/{chatId}/messages/read` | Same address, or [`DELETE /v1/devices/{device}/chats/{chat}/unread`](https://wavepost.dev/api#chats_read)<br>[`POST /v1/devices/{device}/messages/{id}/read`](https://wavepost.dev/api#messages_read) |
| `POST /api/{session}/chats/{chatId}/unarchive` | Same address, or [`DELETE /v1/devices/{device}/chats/{chat}/archive`](https://wavepost.dev/api#chats_unarchive) |
| `POST /api/{session}/chats/{chatId}/unread` | Same address, or [`POST /v1/devices/{device}/chats/{chat}/unread`](https://wavepost.dev/api#chats_unread) |
| `POST /api/{session}/chats/overview` | Same address, or [`GET /v1/devices/{device}/chats`](https://wavepost.dev/api#chats_list) |
| `POST /api/startTyping` | Same address, or [`POST /v1/devices/{device}/chats/{chat}/typing`](https://wavepost.dev/api#chats_typing) |
| `POST /api/stopTyping` | Same address, or [`POST /v1/devices/{device}/chats/{chat}/typing`](https://wavepost.dev/api#chats_typing) |

## Contacts

| WAHA | WavePost |
| --- | --- |
| `GET /api/{session}/chats/{chatId}/picture` | Same address, or [`GET /v1/devices/{device}/contacts/{contact}/picture`](https://wavepost.dev/api#contacts_picture)<br>[`GET /v1/devices/{device}/groups/{group}/picture`](https://wavepost.dev/api#groups_picture) |
| `GET /api/{session}/contacts/{id}` | [`GET /v1/devices/{device}/contacts/{contact}`](https://wavepost.dev/api#contacts_get) |
| `GET /api/{session}/lids/` | [`GET /v1/devices/{device}/contacts`](https://wavepost.dev/api#contacts_list) |
| `GET /api/{session}/lids/{lid}` | Same address, or [`GET /v1/devices/{device}/contacts/{contact}/info`](https://wavepost.dev/api#contacts_info) |
| `GET /api/{session}/lids/count` | [`GET /v1/devices/{device}/contacts`](https://wavepost.dev/api#contacts_list) |
| `GET /api/{session}/lids/pn/{phoneNumber}` | Same address, or [`POST /v1/devices/{device}/contacts/check`](https://wavepost.dev/api#contacts_check) |
| `GET /api/{session}/presence` | [`GET /v1/devices/{device}/contacts/{contact}/presence`](https://wavepost.dev/api#contacts_presence) |
| `GET /api/{session}/presence/{chatId}` | [`GET /v1/devices/{device}/contacts/{contact}/presence`](https://wavepost.dev/api#contacts_presence) |
| `GET /api/checkNumberStatus` | Same address, or [`POST /v1/devices/{device}/contacts/check`](https://wavepost.dev/api#contacts_check) |
| `GET /api/contacts/` | Same address, or [`GET /v1/devices/{device}/contacts/{contact}`](https://wavepost.dev/api#contacts_get) |
| `GET /api/contacts/about` | Same address, or [`GET /v1/devices/{device}/contacts/{contact}/info`](https://wavepost.dev/api#contacts_info) |
| `GET /api/contacts/all` | Same address, or [`GET /v1/devices/{device}/contacts`](https://wavepost.dev/api#contacts_list) |
| `GET /api/contacts/check-exists` | Same address, or [`POST /v1/devices/{device}/contacts/check`](https://wavepost.dev/api#contacts_check) |
| `GET /api/contacts/profile-picture` | Same address, or [`GET /v1/devices/{device}/contacts/{contact}/picture`](https://wavepost.dev/api#contacts_picture) |
| `POST /api/{session}/presence/{chatId}/subscribe` | Same address, or [`POST /v1/devices/{device}/contacts/{contact}/watch`](https://wavepost.dev/api#contacts_watch) |
| `POST /api/contacts/block` | Same address, or [`POST /v1/devices/{device}/contacts/{contact}/block`](https://wavepost.dev/api#contacts_block) |
| `POST /api/contacts/unblock` | Same address, or [`DELETE /v1/devices/{device}/contacts/{contact}/block`](https://wavepost.dev/api#contacts_unblock) |
| `PUT /api/{session}/contacts/{chatId}` | [`PUT /v1/devices/{device}/contacts/{contact}`](https://wavepost.dev/api#contacts_save) |

## Groups

| WAHA | WavePost | Note |
| --- | --- | --- |
| `DELETE /api/{session}/groups/{id}` | [`POST /v1/devices/{device}/groups/{group}/leave`](https://wavepost.dev/api#groups_leave) |  |
| `DELETE /api/{session}/groups/{id}/picture` | [`DELETE /v1/devices/{device}/groups/{group}/picture`](https://wavepost.dev/api#groups_remove_picture) |  |
| `GET /api/{session}/groups` | Same address, or [`GET /v1/devices/{device}/groups`](https://wavepost.dev/api#groups_list) |  |
| `GET /api/{session}/groups/{id}` | Same address, or [`GET /v1/devices/{device}/groups/{group}`](https://wavepost.dev/api#groups_get) |  |
| `GET /api/{session}/groups/{id}/invite-code` | Same address, or [`GET /v1/devices/{device}/groups/{group}/invite`](https://wavepost.dev/api#groups_invite) |  |
| `GET /api/{session}/groups/{id}/participants/` | Same address, or [`GET /v1/devices/{device}/groups/{group}`](https://wavepost.dev/api#groups_get) |  |
| `GET /api/{session}/groups/{id}/participants/join-requests` | [`GET /v1/devices/{device}/groups/{group}/requests`](https://wavepost.dev/api#groups_requests) |  |
| `GET /api/{session}/groups/{id}/participants/v2` | Same address, or [`GET /v1/devices/{device}/groups/{group}`](https://wavepost.dev/api#groups_get) |  |
| `GET /api/{session}/groups/{id}/participants/v2/tags` | [`GET /v1/devices/{device}/groups/{group}`](https://wavepost.dev/api#groups_get) | The field `label` of each participant |
| `GET /api/{session}/groups/{id}/participants/v2/tags/{participantId}` | [`GET /v1/devices/{device}/groups/{group}`](https://wavepost.dev/api#groups_get) | The field `label` of each participant |
| `GET /api/{session}/groups/{id}/participants/v2/tags/my` | [`GET /v1/devices/{device}/groups/{group}`](https://wavepost.dev/api#groups_get) | The field `label` of each participant, this number included |
| `GET /api/{session}/groups/{id}/picture` | [`GET /v1/devices/{device}/groups/{group}/picture`](https://wavepost.dev/api#groups_picture) |  |
| `GET /api/{session}/groups/{id}/settings/security/info-admin-only` | [`GET /v1/devices/{device}/groups/{group}`](https://wavepost.dev/api#groups_get) |  |
| `GET /api/{session}/groups/{id}/settings/security/member-add-mode` | [`GET /v1/devices/{device}/groups/{group}`](https://wavepost.dev/api#groups_get) |  |
| `GET /api/{session}/groups/{id}/settings/security/member-share-history-mode` | [`GET /v1/devices/{device}/groups/{group}`](https://wavepost.dev/api#groups_get) |  |
| `GET /api/{session}/groups/{id}/settings/security/membership-approval` | [`GET /v1/devices/{device}/groups/{group}`](https://wavepost.dev/api#groups_get) |  |
| `GET /api/{session}/groups/{id}/settings/security/messages-admin-only` | [`GET /v1/devices/{device}/groups/{group}`](https://wavepost.dev/api#groups_get) |  |
| `GET /api/{session}/groups/count` | [`GET /v1/devices/{device}/groups`](https://wavepost.dev/api#groups_list) |  |
| `GET /api/{session}/groups/join-info` | [`GET /v1/devices/{device}/groups/preview`](https://wavepost.dev/api#groups_preview) |  |
| `POST /api/{session}/groups` | Same address, or [`POST /v1/devices/{device}/groups`](https://wavepost.dev/api#groups_create) |  |
| `POST /api/{session}/groups/{id}/admin/demote` | Same address, or [`POST /v1/devices/{device}/groups/{group}/participants/demote`](https://wavepost.dev/api#groups_demote) |  |
| `POST /api/{session}/groups/{id}/admin/promote` | Same address, or [`POST /v1/devices/{device}/groups/{group}/participants/promote`](https://wavepost.dev/api#groups_promote) |  |
| `POST /api/{session}/groups/{id}/invite-code/revoke` | [`POST /v1/devices/{device}/groups/{group}/invite/reset`](https://wavepost.dev/api#groups_reset_invite) |  |
| `POST /api/{session}/groups/{id}/leave` | Same address, or [`POST /v1/devices/{device}/groups/{group}/leave`](https://wavepost.dev/api#groups_leave) |  |
| `POST /api/{session}/groups/{id}/participants/add` | Same address, or [`POST /v1/devices/{device}/groups/{group}/participants`](https://wavepost.dev/api#groups_add) |  |
| `POST /api/{session}/groups/{id}/participants/join-requests/approve` | [`POST /v1/devices/{device}/groups/{group}/requests/approve`](https://wavepost.dev/api#groups_approve) |  |
| `POST /api/{session}/groups/{id}/participants/join-requests/reject` | [`POST /v1/devices/{device}/groups/{group}/requests/reject`](https://wavepost.dev/api#groups_reject) |  |
| `POST /api/{session}/groups/{id}/participants/remove` | Same address, or [`POST /v1/devices/{device}/groups/{group}/participants/remove`](https://wavepost.dev/api#groups_remove) |  |
| `POST /api/{session}/groups/join` | [`POST /v1/devices/{device}/groups/join`](https://wavepost.dev/api#groups_join) |  |
| `POST /api/{session}/groups/refresh` | [`GET /v1/devices/{device}/groups`](https://wavepost.dev/api#groups_list) |  |
| `PUT /api/{session}/groups/{id}/description` | Same address, or [`PUT /v1/devices/{device}/groups/{group}/description`](https://wavepost.dev/api#groups_describe) |  |
| `PUT /api/{session}/groups/{id}/participants/v2/tags/my` | [`PUT /v1/devices/{device}/groups/{group}/member-label`](https://wavepost.dev/api#groups_member_label) |  |
| `PUT /api/{session}/groups/{id}/picture` | [`PUT /v1/devices/{device}/groups/{group}/picture`](https://wavepost.dev/api#groups_set_picture) |  |
| `PUT /api/{session}/groups/{id}/settings/security/info-admin-only` | [`PATCH /v1/devices/{device}/groups/{group}/settings`](https://wavepost.dev/api#groups_settings) |  |
| `PUT /api/{session}/groups/{id}/settings/security/member-add-mode` | [`PATCH /v1/devices/{device}/groups/{group}/settings`](https://wavepost.dev/api#groups_settings) |  |
| `PUT /api/{session}/groups/{id}/settings/security/member-share-history-mode` | [`PATCH /v1/devices/{device}/groups/{group}/settings`](https://wavepost.dev/api#groups_settings) |  |
| `PUT /api/{session}/groups/{id}/settings/security/membership-approval` | [`PATCH /v1/devices/{device}/groups/{group}/settings`](https://wavepost.dev/api#groups_settings) |  |
| `PUT /api/{session}/groups/{id}/settings/security/messages-admin-only` | [`PATCH /v1/devices/{device}/groups/{group}/settings`](https://wavepost.dev/api#groups_settings) |  |
| `PUT /api/{session}/groups/{id}/subject` | Same address, or [`PUT /v1/devices/{device}/groups/{group}/name`](https://wavepost.dev/api#groups_rename) |  |

## Channels

| WAHA | WavePost |
| --- | --- |
| `DELETE /api/{session}/channels/{id}` | [`DELETE /v1/devices/{device}/channels/{channel}`](https://wavepost.dev/api#channels_delete) |
| `GET /api/{session}/channels` | [`GET /v1/devices/{device}/channels`](https://wavepost.dev/api#channels_list) |
| `GET /api/{session}/channels/{id}` | [`GET /v1/devices/{device}/channels/{channel}`](https://wavepost.dev/api#channels_get) |
| `GET /api/{session}/channels/{id}/messages/preview` | [`GET /v1/devices/{device}/channels/{channel}/messages`](https://wavepost.dev/api#channels_messages) |
| `GET /api/{session}/channels/search/countries` | [`GET /v1/channels/countries`](https://wavepost.dev/api#channels_countries) |
| `GET /api/{session}/channels/search/views` | [`GET /v1/devices/{device}/channels/directory`](https://wavepost.dev/api#channels_directory) |
| `POST /api/{session}/channels` | [`POST /v1/devices/{device}/channels`](https://wavepost.dev/api#channels_create) |
| `POST /api/{session}/channels/{id}/follow` | [`POST /v1/devices/{device}/channels/{channel}/follow`](https://wavepost.dev/api#channels_follow) |
| `POST /api/{session}/channels/{id}/mute` | [`POST /v1/devices/{device}/channels/{channel}/mute`](https://wavepost.dev/api#channels_mute) |
| `POST /api/{session}/channels/{id}/unfollow` | [`DELETE /v1/devices/{device}/channels/{channel}/follow`](https://wavepost.dev/api#channels_unfollow) |
| `POST /api/{session}/channels/{id}/unmute` | [`DELETE /v1/devices/{device}/channels/{channel}/mute`](https://wavepost.dev/api#channels_unmute) |
| `POST /api/{session}/channels/search/by-text` | [`GET /v1/devices/{device}/channels/directory`](https://wavepost.dev/api#channels_directory) |
| `POST /api/{session}/channels/search/by-view` | [`GET /v1/devices/{device}/channels/directory`](https://wavepost.dev/api#channels_directory) |

## Status

| WAHA | WavePost | Note |
| --- | --- | --- |
| `GET /api/{session}/status/new-message-id` | [`POST /v1/devices/{device}/status/{id}/audience`](https://wavepost.dev/api#status_send_more) | The same status to more people |
| `POST /api/{session}/status/delete` | [`DELETE /v1/devices/{device}/status/{id}`](https://wavepost.dev/api#status_delete) |  |
| `POST /api/{session}/status/image` | [`POST /v1/devices/{device}/status/image`](https://wavepost.dev/api#status_post_image) |  |
| `POST /api/{session}/status/text` | [`POST /v1/devices/{device}/status/text`](https://wavepost.dev/api#status_post_text) |  |
| `POST /api/{session}/status/video` | [`POST /v1/devices/{device}/status/video`](https://wavepost.dev/api#status_post_video) |  |
| `POST /api/{session}/status/voice` | [`POST /v1/devices/{device}/status/voice`](https://wavepost.dev/api#status_post_voice) |  |

## Calls

| WAHA | WavePost |
| --- | --- |
| `POST /api/{session}/calls/reject` | [`POST /v1/devices/{device}/calls/{call}/reject`](https://wavepost.dev/api#calls_reject) |

## Labels

| WAHA | WavePost |
| --- | --- |
| `DELETE /api/{session}/labels/{labelId}` | [`DELETE /v1/devices/{device}/labels/{label}`](https://wavepost.dev/api#labels_delete) |
| `GET /api/{session}/labels/` | [`GET /v1/devices/{device}/labels`](https://wavepost.dev/api#labels_list) |
| `GET /api/{session}/labels/{labelId}/chats` | [`GET /v1/devices/{device}/labels`](https://wavepost.dev/api#labels_list) |
| `GET /api/{session}/labels/chats/{chatId}` | [`GET /v1/devices/{device}/labels`](https://wavepost.dev/api#labels_list) |
| `POST /api/{session}/labels/` | [`PUT /v1/devices/{device}/labels/{label}`](https://wavepost.dev/api#labels_save) |
| `PUT /api/{session}/labels/{labelId}` | [`PUT /v1/devices/{device}/labels/{label}`](https://wavepost.dev/api#labels_save) |
| `PUT /api/{session}/labels/chats/{chatId}` | [`POST /v1/devices/{device}/labels/{label}/chats/{chat}`](https://wavepost.dev/api#labels_add)<br>[`DELETE /v1/devices/{device}/labels/{label}/chats/{chat}`](https://wavepost.dev/api#labels_take) |

## Profile

| WAHA | WavePost |
| --- | --- |
| `DELETE /api/{session}/profile/picture` | [`DELETE /v1/devices/{device}/profile/picture`](https://wavepost.dev/api#profile_remove_picture) |
| `POST /api/{session}/presence` | Same address, or [`PUT /v1/devices/{device}/profile/presence`](https://wavepost.dev/api#profile_presence)<br>[`POST /v1/devices/{device}/chats/{chat}/typing`](https://wavepost.dev/api#chats_typing) |
| `PUT /api/{session}/profile/name` | [`PUT /v1/devices/{device}/profile/name`](https://wavepost.dev/api#profile_set_name) |
| `PUT /api/{session}/profile/picture` | [`PUT /v1/devices/{device}/profile/picture`](https://wavepost.dev/api#profile_set_picture) |
| `PUT /api/{session}/profile/status` | [`PUT /v1/devices/{device}/profile/about`](https://wavepost.dev/api#profile_set_about) |

## Chatwoot

| WAHA | WavePost | Note |
| --- | --- | --- |
| `DELETE /api/apps/{id}` | [`DELETE /v1/devices/{device}/chatwoot`](https://wavepost.dev/api#chatwoot_disconnect) |  |
| `GET /api/apps/` | [`GET /v1/chatwoot`](https://wavepost.dev/api#chatwoot_list) |  |
| `GET /api/apps/{id}` | [`GET /v1/devices/{device}/chatwoot`](https://wavepost.dev/api#chatwoot_get) |  |
| `GET /api/apps/chatwoot/locales` | [`PATCH /v1/devices/{device}/chatwoot`](https://wavepost.dev/api#chatwoot_connect) | The field `language` |
| `POST /api/apps/` | [`PATCH /v1/devices/{device}/chatwoot`](https://wavepost.dev/api#chatwoot_connect) |  |
| `PUT /api/apps/{id}` | [`PATCH /v1/devices/{device}/chatwoot`](https://wavepost.dev/api#chatwoot_connect) |  |

## Files

| WAHA | WavePost |
| --- | --- |
| `DELETE /api/files/{session}/*parts` | [`DELETE /v1/media/{id}`](https://wavepost.dev/api#media_delete) |
| `POST /api/{session}/media/convert/video` | [`POST /v1/media/convert`](https://wavepost.dev/api#media_convert) |
| `POST /api/{session}/media/convert/voice` | [`POST /v1/media/convert`](https://wavepost.dev/api#media_convert) |

## Keys

| WAHA | WavePost | Note |
| --- | --- | --- |
| `DELETE /api/keys/{id}` | [`DELETE /v1/keys/{id}`](https://wavepost.dev/api#keys_revoke) |  |
| `GET /api/keys/` | [`GET /v1/keys`](https://wavepost.dev/api#keys_list) |  |
| `POST /api/keys/` | [`POST /v1/keys`](https://wavepost.dev/api#keys_create) |  |
| `POST /api/keys/control` | [`POST /v1/keys`](https://wavepost.dev/api#keys_create) |  |
| `POST /api/keys/media` | [`POST /v1/keys`](https://wavepost.dev/api#keys_create) | A key with the permission files |
| `PUT /api/keys/{id}` | [`PATCH /v1/keys/{id}`](https://wavepost.dev/api#keys_change) |  |

## Proxies

| WAHA | WavePost |
| --- | --- |
| `POST /api/proxy/probe/exit-ip` | [`POST /v1/proxies/{proxy}/test`](https://wavepost.dev/api#proxies_test) |

## Server

| WAHA | WavePost | Note |
| --- | --- | --- |
| `GET /` | `/dashboard/` | The dashboard of WavePost |
| `GET /api/{session}/channels/search/categories` | `/v1/openapi.json` |  |
| `GET /api/server/environment` | [`GET /v1/server/settings`](https://wavepost.dev/api#server_settings) |  |
| `GET /api/server/status` | [`GET /v1/server/metrics`](https://wavepost.dev/api#server_metrics) |  |
| `GET /api/server/version` | Same address, or [`GET /v1/server`](https://wavepost.dev/api#server_info) |  |
| `GET /api/version` | Same address, or [`GET /v1/server`](https://wavepost.dev/api#server_info) |  |
| `GET /health` | [`GET /v1/server/health`](https://wavepost.dev/api#server_health) |  |
| `GET /ping` | Same address, or `/health` |  |
| `POST /api/server/stop` | [`POST /v1/server/restart`](https://wavepost.dev/api#server_restart) |  |
| `POST /mcp` | `/mcp` |  |

## No counterpart in WavePost

WavePost has nothing like these routes. They belong to the way WAHA is built.

| WAHA | What it is |
| --- | --- |
| `GET /api/screenshot` | Picture of the browser it runs WhatsApp in |
| `GET /api/server/debug/browser/trace/{session}` | Debug trace of its browser |
| `GET /api/server/debug/cpu` | Debug profile of its processor use |
| `GET /api/server/debug/heapsnapshot` | Debug dump of its memory |
| `POST /api/apps/{app}/{session}/purge` | Empties the storage of its app framework |
| `POST /api/apps/{id}/purge` | Empties the storage of its app framework |
| `POST /webhooks/chatwoot/{session}/{id}` | Address that Chatwoot itself calls |
