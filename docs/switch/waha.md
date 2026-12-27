<!-- Made by scripts/routes.mjs from docs/switch/routes. Change the table there and run the script. -->

# From WAHA to Wigwag

[WAHA](https://github.com/devlikeapro/waha) has 197 routes. For 186 of them Wigwag has an operation, and for 4 another way, such as an address or a command. The other 7 have [no counterpart](#no-counterpart-in-wigwag).

Counted: every route in its controllers, in version 2026.11.1, commit 985aa2d of 2026-12-02. The Wigwag side follows the main branch, so an operation can be newer than the last release.

Names of fields and the shape of an answer differ. Follow a link to see the fields. Where we know that a part is missing in Wigwag, the note says so.
Found a mistake? [Open an issue](https://github.com/blackshrub/wigwag/issues/new) with the route, or correct [the table](routes/waha.tsv).

## Numbers

| WAHA | Wigwag |
| --- | --- |
| `DELETE /api/sessions/{session}` | [`DELETE /v1/devices/{device}`](https://wigwag.tesarg.com/api#devices_delete) |
| `GET /api/{session}/auth/passkey/challenge` | [`GET /v1/devices/{device}/passkey`](https://wigwag.tesarg.com/api#devices_passkey) |
| `GET /api/{session}/auth/passkey/confirmation` | [`GET /v1/devices/{device}/passkey`](https://wigwag.tesarg.com/api#devices_passkey) |
| `GET /api/{session}/auth/qr` | [`GET /v1/devices/{device}/qr`](https://wigwag.tesarg.com/api#devices_qr) |
| `GET /api/{session}/profile` | [`GET /v1/devices/{device}`](https://wigwag.tesarg.com/api#devices_get) |
| `GET /api/sessions/` | [`GET /v1/devices`](https://wigwag.tesarg.com/api#devices_list) |
| `GET /api/sessions/{session}` | [`GET /v1/devices/{device}`](https://wigwag.tesarg.com/api#devices_get) |
| `GET /api/sessions/{session}/capping` | [`GET /v1/devices/{device}/new-chat-limit`](https://wigwag.tesarg.com/api#devices_new_chat_limit) |
| `GET /api/sessions/{session}/me` | [`GET /v1/devices/{device}`](https://wigwag.tesarg.com/api#devices_get) |
| `GET /api/sessions/{session}/timelock` | [`GET /v1/devices/{device}/new-chat-limit`](https://wigwag.tesarg.com/api#devices_new_chat_limit) |
| `POST /api/{session}/auth/passkey` | [`POST /v1/devices/{device}/passkey`](https://wigwag.tesarg.com/api#devices_answer_passkey) |
| `POST /api/{session}/auth/passkey/confirm` | [`POST /v1/devices/{device}/passkey/confirm`](https://wigwag.tesarg.com/api#devices_confirm_passkey) |
| `POST /api/{session}/auth/request-code` | [`POST /v1/devices/{device}/pair-code`](https://wigwag.tesarg.com/api#devices_pair_code) |
| `POST /api/proxy/info` | [`GET /v1/devices/{device}/proxy`](https://wigwag.tesarg.com/api#devices_proxy) |
| `POST /api/proxy/probe/connect` | [`POST /v1/devices/{device}/proxy/check`](https://wigwag.tesarg.com/api#devices_check_proxy) |
| `POST /api/proxy/probe/http` | [`POST /v1/devices/{device}/proxy/check`](https://wigwag.tesarg.com/api#devices_check_proxy) |
| `POST /api/proxy/probe/websocket` | [`POST /v1/devices/{device}/proxy/check`](https://wigwag.tesarg.com/api#devices_check_proxy) |
| `POST /api/sessions` | [`POST /v1/devices`](https://wigwag.tesarg.com/api#devices_create) |
| `POST /api/sessions/{session}/logout` | [`POST /v1/devices/{device}/logout`](https://wigwag.tesarg.com/api#devices_logout) |
| `POST /api/sessions/{session}/proxy/info` | [`GET /v1/devices/{device}/proxy`](https://wigwag.tesarg.com/api#devices_proxy) |
| `POST /api/sessions/{session}/proxy/probe/connect` | [`POST /v1/devices/{device}/proxy/check`](https://wigwag.tesarg.com/api#devices_check_proxy) |
| `POST /api/sessions/{session}/proxy/probe/exit-ip` | [`POST /v1/devices/{device}/proxy/check`](https://wigwag.tesarg.com/api#devices_check_proxy) |
| `POST /api/sessions/{session}/proxy/probe/http` | [`POST /v1/devices/{device}/proxy/check`](https://wigwag.tesarg.com/api#devices_check_proxy) |
| `POST /api/sessions/{session}/proxy/probe/websocket` | [`POST /v1/devices/{device}/proxy/check`](https://wigwag.tesarg.com/api#devices_check_proxy) |
| `POST /api/sessions/{session}/restart` | [`POST /v1/devices/{device}/reconnect`](https://wigwag.tesarg.com/api#devices_reconnect) |
| `POST /api/sessions/{session}/start` | [`POST /v1/devices/{device}/start`](https://wigwag.tesarg.com/api#devices_start) |
| `POST /api/sessions/{session}/stop` | [`POST /v1/devices/{device}/stop`](https://wigwag.tesarg.com/api#devices_stop) |
| `POST /api/sessions/logout/` | [`POST /v1/devices/{device}/logout`](https://wigwag.tesarg.com/api#devices_logout) |
| `POST /api/sessions/start/` | [`POST /v1/devices/{device}/start`](https://wigwag.tesarg.com/api#devices_start) |
| `POST /api/sessions/stop/` | [`POST /v1/devices/{device}/stop`](https://wigwag.tesarg.com/api#devices_stop) |
| `PUT /api/sessions/{session}` | [`PATCH /v1/devices/{device}/settings`](https://wigwag.tesarg.com/api#devices_change_settings)<br>[`PATCH /v1/devices/{device}/webhook`](https://wigwag.tesarg.com/api#devices_set_webhook)<br>[`PUT /v1/devices/{device}/proxy`](https://wigwag.tesarg.com/api#devices_set_proxy) |

## Messages

| WAHA | Wigwag |
| --- | --- |
| `DELETE /api/{session}/chats/{chatId}/messages/{messageId}` | [`DELETE /v1/devices/{device}/messages/{id}`](https://wigwag.tesarg.com/api#messages_revoke)<br>[`POST /v1/devices/{device}/messages/{id}/delete-for-me`](https://wigwag.tesarg.com/api#messages_delete_for_me) |
| `GET /api/{session}/chats/{chatId}/messages` | [`GET /v1/devices/{device}/messages`](https://wigwag.tesarg.com/api#messages_list) |
| `GET /api/{session}/chats/{chatId}/messages/{messageId}` | [`GET /v1/devices/{device}/messages/{id}`](https://wigwag.tesarg.com/api#messages_get) |
| `GET /api/{session}/new-message-id` | [`GET /v1/devices/{device}/new-message-id`](https://wigwag.tesarg.com/api#messages_new_id) |
| `GET /api/files/{session}/*parts` | [`GET /v1/devices/{device}/messages/{id}/file`](https://wigwag.tesarg.com/api#messages_file) |
| `GET /api/messages` | [`GET /v1/devices/{device}/messages`](https://wigwag.tesarg.com/api#messages_list) |
| `GET /api/s3/{bucket}/*parts` | [`GET /v1/devices/{device}/messages/{id}/file`](https://wigwag.tesarg.com/api#messages_file) |
| `GET /api/sendText` | [`POST /v1/devices/{device}/messages/text`](https://wigwag.tesarg.com/api#messages_send_text) |
| `POST /api/{session}/chats/{chatId}/messages/{messageId}/pin` | [`POST /v1/devices/{device}/messages/{id}/pin`](https://wigwag.tesarg.com/api#messages_pin) |
| `POST /api/{session}/chats/{chatId}/messages/{messageId}/unpin` | [`DELETE /v1/devices/{device}/messages/{id}/pin`](https://wigwag.tesarg.com/api#messages_unpin) |
| `POST /api/{session}/events` | [`POST /v1/devices/{device}/messages/event`](https://wigwag.tesarg.com/api#messages_send_event) |
| `POST /api/{session}/events/{id}/cancel` | [`POST /v1/devices/{device}/messages/{id}/call-off`](https://wigwag.tesarg.com/api#messages_call_off) |
| `POST /api/forwardMessage` | [`POST /v1/devices/{device}/messages/{id}/forward`](https://wigwag.tesarg.com/api#messages_forward) |
| `POST /api/reply` | [`POST /v1/devices/{device}/messages/text`](https://wigwag.tesarg.com/api#messages_send_text) |
| `POST /api/send/buttons/reply` | [`POST /v1/devices/{device}/messages/{id}/press`](https://wigwag.tesarg.com/api#messages_press) |
| `POST /api/send/link-custom-preview` | [`POST /v1/devices/{device}/messages/link`](https://wigwag.tesarg.com/api#messages_send_link) |
| `POST /api/sendButtons` | [`POST /v1/devices/{device}/messages/buttons`](https://wigwag.tesarg.com/api#messages_send_buttons) |
| `POST /api/sendContactVcard` | [`POST /v1/devices/{device}/messages/contacts`](https://wigwag.tesarg.com/api#messages_send_contacts) |
| `POST /api/sendFile` | [`POST /v1/devices/{device}/messages/document`](https://wigwag.tesarg.com/api#messages_send_document) |
| `POST /api/sendImage` | [`POST /v1/devices/{device}/messages/image`](https://wigwag.tesarg.com/api#messages_send_image) |
| `POST /api/sendLinkPreview` | [`POST /v1/devices/{device}/messages/link`](https://wigwag.tesarg.com/api#messages_send_link) |
| `POST /api/sendList` | [`POST /v1/devices/{device}/messages/list`](https://wigwag.tesarg.com/api#messages_send_list) |
| `POST /api/sendLocation` | [`POST /v1/devices/{device}/messages/location`](https://wigwag.tesarg.com/api#messages_send_location) |
| `POST /api/sendPoll` | [`POST /v1/devices/{device}/messages/poll`](https://wigwag.tesarg.com/api#messages_send_poll) |
| `POST /api/sendPollVote` | [`PUT /v1/devices/{device}/messages/{id}/vote`](https://wigwag.tesarg.com/api#messages_vote) |
| `POST /api/sendSeen` | [`POST /v1/devices/{device}/messages/{id}/read`](https://wigwag.tesarg.com/api#messages_read)<br>[`DELETE /v1/devices/{device}/chats/{chat}/unread`](https://wigwag.tesarg.com/api#chats_read) |
| `POST /api/sendSticker` | [`POST /v1/devices/{device}/messages/sticker`](https://wigwag.tesarg.com/api#messages_send_sticker) |
| `POST /api/sendText` | [`POST /v1/devices/{device}/messages/text`](https://wigwag.tesarg.com/api#messages_send_text) |
| `POST /api/sendVideo` | [`POST /v1/devices/{device}/messages/video`](https://wigwag.tesarg.com/api#messages_send_video)<br>[`POST /v1/devices/{device}/messages/video-note`](https://wigwag.tesarg.com/api#messages_send_video_note) |
| `POST /api/sendVoice` | [`POST /v1/devices/{device}/messages/voice`](https://wigwag.tesarg.com/api#messages_send_voice) |
| `PUT /api/{session}/chats/{chatId}/messages/{messageId}` | [`PUT /v1/devices/{device}/messages/{id}`](https://wigwag.tesarg.com/api#messages_edit) |
| `PUT /api/reaction` | [`PUT /v1/devices/{device}/messages/{id}/reaction`](https://wigwag.tesarg.com/api#messages_react)<br>[`DELETE /v1/devices/{device}/messages/{id}/reaction`](https://wigwag.tesarg.com/api#messages_unreact) |
| `PUT /api/star` | [`POST /v1/devices/{device}/messages/{id}/star`](https://wigwag.tesarg.com/api#messages_star)<br>[`DELETE /v1/devices/{device}/messages/{id}/star`](https://wigwag.tesarg.com/api#messages_unstar) |

## Chats

| WAHA | Wigwag |
| --- | --- |
| `DELETE /api/{session}/chats/{chatId}` | [`DELETE /v1/devices/{device}/chats/{chat}`](https://wigwag.tesarg.com/api#chats_delete) |
| `DELETE /api/{session}/chats/{chatId}/messages` | [`POST /v1/devices/{device}/chats/{chat}/clear`](https://wigwag.tesarg.com/api#chats_clear) |
| `GET /api/{session}/chats` | [`GET /v1/devices/{device}/chats`](https://wigwag.tesarg.com/api#chats_list) |
| `GET /api/{session}/chats/overview` | [`GET /v1/devices/{device}/chats`](https://wigwag.tesarg.com/api#chats_list) |
| `POST /api/{session}/chats/{chatId}/archive` | [`POST /v1/devices/{device}/chats/{chat}/archive`](https://wigwag.tesarg.com/api#chats_archive) |
| `POST /api/{session}/chats/{chatId}/messages/read` | [`DELETE /v1/devices/{device}/chats/{chat}/unread`](https://wigwag.tesarg.com/api#chats_read)<br>[`POST /v1/devices/{device}/messages/{id}/read`](https://wigwag.tesarg.com/api#messages_read) |
| `POST /api/{session}/chats/{chatId}/unarchive` | [`DELETE /v1/devices/{device}/chats/{chat}/archive`](https://wigwag.tesarg.com/api#chats_unarchive) |
| `POST /api/{session}/chats/{chatId}/unread` | [`POST /v1/devices/{device}/chats/{chat}/unread`](https://wigwag.tesarg.com/api#chats_unread) |
| `POST /api/{session}/chats/overview` | [`GET /v1/devices/{device}/chats`](https://wigwag.tesarg.com/api#chats_list) |
| `POST /api/startTyping` | [`POST /v1/devices/{device}/chats/{chat}/typing`](https://wigwag.tesarg.com/api#chats_typing) |
| `POST /api/stopTyping` | [`POST /v1/devices/{device}/chats/{chat}/typing`](https://wigwag.tesarg.com/api#chats_typing) |

## Contacts

| WAHA | Wigwag |
| --- | --- |
| `GET /api/{session}/chats/{chatId}/picture` | [`GET /v1/devices/{device}/contacts/{contact}/picture`](https://wigwag.tesarg.com/api#contacts_picture)<br>[`GET /v1/devices/{device}/groups/{group}/picture`](https://wigwag.tesarg.com/api#groups_picture) |
| `GET /api/{session}/contacts/{id}` | [`GET /v1/devices/{device}/contacts/{contact}`](https://wigwag.tesarg.com/api#contacts_get) |
| `GET /api/{session}/lids/` | [`GET /v1/devices/{device}/contacts`](https://wigwag.tesarg.com/api#contacts_list) |
| `GET /api/{session}/lids/{lid}` | [`GET /v1/devices/{device}/contacts/{contact}/info`](https://wigwag.tesarg.com/api#contacts_info) |
| `GET /api/{session}/lids/count` | [`GET /v1/devices/{device}/contacts`](https://wigwag.tesarg.com/api#contacts_list) |
| `GET /api/{session}/lids/pn/{phoneNumber}` | [`POST /v1/devices/{device}/contacts/check`](https://wigwag.tesarg.com/api#contacts_check) |
| `GET /api/{session}/presence` | [`GET /v1/devices/{device}/contacts/{contact}/presence`](https://wigwag.tesarg.com/api#contacts_presence) |
| `GET /api/{session}/presence/{chatId}` | [`GET /v1/devices/{device}/contacts/{contact}/presence`](https://wigwag.tesarg.com/api#contacts_presence) |
| `GET /api/checkNumberStatus` | [`POST /v1/devices/{device}/contacts/check`](https://wigwag.tesarg.com/api#contacts_check) |
| `GET /api/contacts/` | [`GET /v1/devices/{device}/contacts/{contact}`](https://wigwag.tesarg.com/api#contacts_get) |
| `GET /api/contacts/about` | [`GET /v1/devices/{device}/contacts/{contact}/info`](https://wigwag.tesarg.com/api#contacts_info) |
| `GET /api/contacts/all` | [`GET /v1/devices/{device}/contacts`](https://wigwag.tesarg.com/api#contacts_list) |
| `GET /api/contacts/check-exists` | [`POST /v1/devices/{device}/contacts/check`](https://wigwag.tesarg.com/api#contacts_check) |
| `GET /api/contacts/profile-picture` | [`GET /v1/devices/{device}/contacts/{contact}/picture`](https://wigwag.tesarg.com/api#contacts_picture) |
| `POST /api/{session}/presence/{chatId}/subscribe` | [`POST /v1/devices/{device}/contacts/{contact}/watch`](https://wigwag.tesarg.com/api#contacts_watch) |
| `POST /api/contacts/block` | [`POST /v1/devices/{device}/contacts/{contact}/block`](https://wigwag.tesarg.com/api#contacts_block) |
| `POST /api/contacts/unblock` | [`DELETE /v1/devices/{device}/contacts/{contact}/block`](https://wigwag.tesarg.com/api#contacts_unblock) |
| `PUT /api/{session}/contacts/{chatId}` | [`PUT /v1/devices/{device}/contacts/{contact}`](https://wigwag.tesarg.com/api#contacts_save) |

## Groups

| WAHA | Wigwag | Note |
| --- | --- | --- |
| `DELETE /api/{session}/groups/{id}` | [`POST /v1/devices/{device}/groups/{group}/leave`](https://wigwag.tesarg.com/api#groups_leave) |  |
| `DELETE /api/{session}/groups/{id}/picture` | [`DELETE /v1/devices/{device}/groups/{group}/picture`](https://wigwag.tesarg.com/api#groups_remove_picture) |  |
| `GET /api/{session}/groups` | [`GET /v1/devices/{device}/groups`](https://wigwag.tesarg.com/api#groups_list) |  |
| `GET /api/{session}/groups/{id}` | [`GET /v1/devices/{device}/groups/{group}`](https://wigwag.tesarg.com/api#groups_get) |  |
| `GET /api/{session}/groups/{id}/invite-code` | [`GET /v1/devices/{device}/groups/{group}/invite`](https://wigwag.tesarg.com/api#groups_invite) |  |
| `GET /api/{session}/groups/{id}/participants/` | [`GET /v1/devices/{device}/groups/{group}`](https://wigwag.tesarg.com/api#groups_get) |  |
| `GET /api/{session}/groups/{id}/participants/join-requests` | [`GET /v1/devices/{device}/groups/{group}/requests`](https://wigwag.tesarg.com/api#groups_requests) |  |
| `GET /api/{session}/groups/{id}/participants/v2` | [`GET /v1/devices/{device}/groups/{group}`](https://wigwag.tesarg.com/api#groups_get) |  |
| `GET /api/{session}/groups/{id}/participants/v2/tags` | [`GET /v1/devices/{device}/groups/{group}`](https://wigwag.tesarg.com/api#groups_get) | The field `label` of each participant |
| `GET /api/{session}/groups/{id}/participants/v2/tags/{participantId}` | [`GET /v1/devices/{device}/groups/{group}`](https://wigwag.tesarg.com/api#groups_get) | The field `label` of each participant |
| `GET /api/{session}/groups/{id}/participants/v2/tags/my` | [`GET /v1/devices/{device}/groups/{group}`](https://wigwag.tesarg.com/api#groups_get) | The field `label` of each participant, this number included |
| `GET /api/{session}/groups/{id}/picture` | [`GET /v1/devices/{device}/groups/{group}/picture`](https://wigwag.tesarg.com/api#groups_picture) |  |
| `GET /api/{session}/groups/{id}/settings/security/info-admin-only` | [`GET /v1/devices/{device}/groups/{group}`](https://wigwag.tesarg.com/api#groups_get) |  |
| `GET /api/{session}/groups/{id}/settings/security/member-add-mode` | [`GET /v1/devices/{device}/groups/{group}`](https://wigwag.tesarg.com/api#groups_get) |  |
| `GET /api/{session}/groups/{id}/settings/security/member-share-history-mode` | [`GET /v1/devices/{device}/groups/{group}`](https://wigwag.tesarg.com/api#groups_get) |  |
| `GET /api/{session}/groups/{id}/settings/security/membership-approval` | [`GET /v1/devices/{device}/groups/{group}`](https://wigwag.tesarg.com/api#groups_get) |  |
| `GET /api/{session}/groups/{id}/settings/security/messages-admin-only` | [`GET /v1/devices/{device}/groups/{group}`](https://wigwag.tesarg.com/api#groups_get) |  |
| `GET /api/{session}/groups/count` | [`GET /v1/devices/{device}/groups`](https://wigwag.tesarg.com/api#groups_list) |  |
| `GET /api/{session}/groups/join-info` | [`GET /v1/devices/{device}/groups/preview`](https://wigwag.tesarg.com/api#groups_preview) |  |
| `POST /api/{session}/groups` | [`POST /v1/devices/{device}/groups`](https://wigwag.tesarg.com/api#groups_create) |  |
| `POST /api/{session}/groups/{id}/admin/demote` | [`POST /v1/devices/{device}/groups/{group}/participants/demote`](https://wigwag.tesarg.com/api#groups_demote) |  |
| `POST /api/{session}/groups/{id}/admin/promote` | [`POST /v1/devices/{device}/groups/{group}/participants/promote`](https://wigwag.tesarg.com/api#groups_promote) |  |
| `POST /api/{session}/groups/{id}/invite-code/revoke` | [`POST /v1/devices/{device}/groups/{group}/invite/reset`](https://wigwag.tesarg.com/api#groups_reset_invite) |  |
| `POST /api/{session}/groups/{id}/leave` | [`POST /v1/devices/{device}/groups/{group}/leave`](https://wigwag.tesarg.com/api#groups_leave) |  |
| `POST /api/{session}/groups/{id}/participants/add` | [`POST /v1/devices/{device}/groups/{group}/participants`](https://wigwag.tesarg.com/api#groups_add) |  |
| `POST /api/{session}/groups/{id}/participants/join-requests/approve` | [`POST /v1/devices/{device}/groups/{group}/requests/approve`](https://wigwag.tesarg.com/api#groups_approve) |  |
| `POST /api/{session}/groups/{id}/participants/join-requests/reject` | [`POST /v1/devices/{device}/groups/{group}/requests/reject`](https://wigwag.tesarg.com/api#groups_reject) |  |
| `POST /api/{session}/groups/{id}/participants/remove` | [`POST /v1/devices/{device}/groups/{group}/participants/remove`](https://wigwag.tesarg.com/api#groups_remove) |  |
| `POST /api/{session}/groups/join` | [`POST /v1/devices/{device}/groups/join`](https://wigwag.tesarg.com/api#groups_join) |  |
| `POST /api/{session}/groups/refresh` | [`GET /v1/devices/{device}/groups`](https://wigwag.tesarg.com/api#groups_list) |  |
| `PUT /api/{session}/groups/{id}/description` | [`PUT /v1/devices/{device}/groups/{group}/description`](https://wigwag.tesarg.com/api#groups_describe) |  |
| `PUT /api/{session}/groups/{id}/participants/v2/tags/my` | [`PUT /v1/devices/{device}/groups/{group}/member-label`](https://wigwag.tesarg.com/api#groups_member_label) |  |
| `PUT /api/{session}/groups/{id}/picture` | [`PUT /v1/devices/{device}/groups/{group}/picture`](https://wigwag.tesarg.com/api#groups_set_picture) |  |
| `PUT /api/{session}/groups/{id}/settings/security/info-admin-only` | [`PATCH /v1/devices/{device}/groups/{group}/settings`](https://wigwag.tesarg.com/api#groups_settings) |  |
| `PUT /api/{session}/groups/{id}/settings/security/member-add-mode` | [`PATCH /v1/devices/{device}/groups/{group}/settings`](https://wigwag.tesarg.com/api#groups_settings) |  |
| `PUT /api/{session}/groups/{id}/settings/security/member-share-history-mode` | [`PATCH /v1/devices/{device}/groups/{group}/settings`](https://wigwag.tesarg.com/api#groups_settings) |  |
| `PUT /api/{session}/groups/{id}/settings/security/membership-approval` | [`PATCH /v1/devices/{device}/groups/{group}/settings`](https://wigwag.tesarg.com/api#groups_settings) |  |
| `PUT /api/{session}/groups/{id}/settings/security/messages-admin-only` | [`PATCH /v1/devices/{device}/groups/{group}/settings`](https://wigwag.tesarg.com/api#groups_settings) |  |
| `PUT /api/{session}/groups/{id}/subject` | [`PUT /v1/devices/{device}/groups/{group}/name`](https://wigwag.tesarg.com/api#groups_rename) |  |

## Channels

| WAHA | Wigwag |
| --- | --- |
| `DELETE /api/{session}/channels/{id}` | [`DELETE /v1/devices/{device}/channels/{channel}`](https://wigwag.tesarg.com/api#channels_delete) |
| `GET /api/{session}/channels` | [`GET /v1/devices/{device}/channels`](https://wigwag.tesarg.com/api#channels_list) |
| `GET /api/{session}/channels/{id}` | [`GET /v1/devices/{device}/channels/{channel}`](https://wigwag.tesarg.com/api#channels_get) |
| `GET /api/{session}/channels/{id}/messages/preview` | [`GET /v1/devices/{device}/channels/{channel}/messages`](https://wigwag.tesarg.com/api#channels_messages) |
| `GET /api/{session}/channels/search/countries` | [`GET /v1/channels/countries`](https://wigwag.tesarg.com/api#channels_countries) |
| `GET /api/{session}/channels/search/views` | [`GET /v1/devices/{device}/channels/directory`](https://wigwag.tesarg.com/api#channels_directory) |
| `POST /api/{session}/channels` | [`POST /v1/devices/{device}/channels`](https://wigwag.tesarg.com/api#channels_create) |
| `POST /api/{session}/channels/{id}/follow` | [`POST /v1/devices/{device}/channels/{channel}/follow`](https://wigwag.tesarg.com/api#channels_follow) |
| `POST /api/{session}/channels/{id}/mute` | [`POST /v1/devices/{device}/channels/{channel}/mute`](https://wigwag.tesarg.com/api#channels_mute) |
| `POST /api/{session}/channels/{id}/unfollow` | [`DELETE /v1/devices/{device}/channels/{channel}/follow`](https://wigwag.tesarg.com/api#channels_unfollow) |
| `POST /api/{session}/channels/{id}/unmute` | [`DELETE /v1/devices/{device}/channels/{channel}/mute`](https://wigwag.tesarg.com/api#channels_unmute) |
| `POST /api/{session}/channels/search/by-text` | [`GET /v1/devices/{device}/channels/directory`](https://wigwag.tesarg.com/api#channels_directory) |
| `POST /api/{session}/channels/search/by-view` | [`GET /v1/devices/{device}/channels/directory`](https://wigwag.tesarg.com/api#channels_directory) |

## Status

| WAHA | Wigwag | Note |
| --- | --- | --- |
| `GET /api/{session}/status/new-message-id` | [`POST /v1/devices/{device}/status/{id}/audience`](https://wigwag.tesarg.com/api#status_send_more) | The same status to more people |
| `POST /api/{session}/status/delete` | [`DELETE /v1/devices/{device}/status/{id}`](https://wigwag.tesarg.com/api#status_delete) |  |
| `POST /api/{session}/status/image` | [`POST /v1/devices/{device}/status/image`](https://wigwag.tesarg.com/api#status_post_image) |  |
| `POST /api/{session}/status/text` | [`POST /v1/devices/{device}/status/text`](https://wigwag.tesarg.com/api#status_post_text) |  |
| `POST /api/{session}/status/video` | [`POST /v1/devices/{device}/status/video`](https://wigwag.tesarg.com/api#status_post_video) |  |
| `POST /api/{session}/status/voice` | [`POST /v1/devices/{device}/status/voice`](https://wigwag.tesarg.com/api#status_post_voice) |  |

## Calls

| WAHA | Wigwag |
| --- | --- |
| `POST /api/{session}/calls/reject` | [`POST /v1/devices/{device}/calls/{call}/reject`](https://wigwag.tesarg.com/api#calls_reject) |

## Labels

| WAHA | Wigwag |
| --- | --- |
| `DELETE /api/{session}/labels/{labelId}` | [`DELETE /v1/devices/{device}/labels/{label}`](https://wigwag.tesarg.com/api#labels_delete) |
| `GET /api/{session}/labels/` | [`GET /v1/devices/{device}/labels`](https://wigwag.tesarg.com/api#labels_list) |
| `GET /api/{session}/labels/{labelId}/chats` | [`GET /v1/devices/{device}/labels`](https://wigwag.tesarg.com/api#labels_list) |
| `GET /api/{session}/labels/chats/{chatId}` | [`GET /v1/devices/{device}/labels`](https://wigwag.tesarg.com/api#labels_list) |
| `POST /api/{session}/labels/` | [`PUT /v1/devices/{device}/labels/{label}`](https://wigwag.tesarg.com/api#labels_save) |
| `PUT /api/{session}/labels/{labelId}` | [`PUT /v1/devices/{device}/labels/{label}`](https://wigwag.tesarg.com/api#labels_save) |
| `PUT /api/{session}/labels/chats/{chatId}` | [`POST /v1/devices/{device}/labels/{label}/chats/{chat}`](https://wigwag.tesarg.com/api#labels_add)<br>[`DELETE /v1/devices/{device}/labels/{label}/chats/{chat}`](https://wigwag.tesarg.com/api#labels_take) |

## Profile

| WAHA | Wigwag |
| --- | --- |
| `DELETE /api/{session}/profile/picture` | [`DELETE /v1/devices/{device}/profile/picture`](https://wigwag.tesarg.com/api#profile_remove_picture) |
| `POST /api/{session}/presence` | [`PUT /v1/devices/{device}/profile/presence`](https://wigwag.tesarg.com/api#profile_presence)<br>[`POST /v1/devices/{device}/chats/{chat}/typing`](https://wigwag.tesarg.com/api#chats_typing) |
| `PUT /api/{session}/profile/name` | [`PUT /v1/devices/{device}/profile/name`](https://wigwag.tesarg.com/api#profile_set_name) |
| `PUT /api/{session}/profile/picture` | [`PUT /v1/devices/{device}/profile/picture`](https://wigwag.tesarg.com/api#profile_set_picture) |
| `PUT /api/{session}/profile/status` | [`PUT /v1/devices/{device}/profile/about`](https://wigwag.tesarg.com/api#profile_set_about) |

## Chatwoot

| WAHA | Wigwag | Note |
| --- | --- | --- |
| `DELETE /api/apps/{id}` | [`DELETE /v1/devices/{device}/chatwoot`](https://wigwag.tesarg.com/api#chatwoot_disconnect) |  |
| `GET /api/apps/` | [`GET /v1/chatwoot`](https://wigwag.tesarg.com/api#chatwoot_list) |  |
| `GET /api/apps/{id}` | [`GET /v1/devices/{device}/chatwoot`](https://wigwag.tesarg.com/api#chatwoot_get) |  |
| `GET /api/apps/chatwoot/locales` | [`PATCH /v1/devices/{device}/chatwoot`](https://wigwag.tesarg.com/api#chatwoot_connect) | The field `language` |
| `POST /api/apps/` | [`PATCH /v1/devices/{device}/chatwoot`](https://wigwag.tesarg.com/api#chatwoot_connect) |  |
| `PUT /api/apps/{id}` | [`PATCH /v1/devices/{device}/chatwoot`](https://wigwag.tesarg.com/api#chatwoot_connect) |  |

## Files

| WAHA | Wigwag |
| --- | --- |
| `DELETE /api/files/{session}/*parts` | [`DELETE /v1/media/{id}`](https://wigwag.tesarg.com/api#media_delete) |
| `POST /api/{session}/media/convert/video` | [`POST /v1/media/convert`](https://wigwag.tesarg.com/api#media_convert) |
| `POST /api/{session}/media/convert/voice` | [`POST /v1/media/convert`](https://wigwag.tesarg.com/api#media_convert) |

## Keys

| WAHA | Wigwag | Note |
| --- | --- | --- |
| `DELETE /api/keys/{id}` | [`DELETE /v1/keys/{id}`](https://wigwag.tesarg.com/api#keys_revoke) |  |
| `GET /api/keys/` | [`GET /v1/keys`](https://wigwag.tesarg.com/api#keys_list) |  |
| `POST /api/keys/` | [`POST /v1/keys`](https://wigwag.tesarg.com/api#keys_create) |  |
| `POST /api/keys/control` | [`POST /v1/keys`](https://wigwag.tesarg.com/api#keys_create) |  |
| `POST /api/keys/media` | [`POST /v1/keys`](https://wigwag.tesarg.com/api#keys_create) | A key with the permission files |
| `PUT /api/keys/{id}` | [`PATCH /v1/keys/{id}`](https://wigwag.tesarg.com/api#keys_change) |  |

## Proxies

| WAHA | Wigwag |
| --- | --- |
| `POST /api/proxy/probe/exit-ip` | [`POST /v1/proxies/{proxy}/test`](https://wigwag.tesarg.com/api#proxies_test) |

## Server

| WAHA | Wigwag | Note |
| --- | --- | --- |
| `GET /` | `/dashboard/` | The dashboard of Wigwag |
| `GET /api/{session}/channels/search/categories` | `/v1/openapi.json` |  |
| `GET /api/server/environment` | [`GET /v1/server/settings`](https://wigwag.tesarg.com/api#server_settings) |  |
| `GET /api/server/status` | [`GET /v1/server/metrics`](https://wigwag.tesarg.com/api#server_metrics) |  |
| `GET /api/server/version` | [`GET /v1/server`](https://wigwag.tesarg.com/api#server_info) |  |
| `GET /api/version` | [`GET /v1/server`](https://wigwag.tesarg.com/api#server_info) |  |
| `GET /health` | [`GET /v1/server/health`](https://wigwag.tesarg.com/api#server_health) |  |
| `GET /ping` | `/health` |  |
| `POST /api/server/stop` | [`POST /v1/server/restart`](https://wigwag.tesarg.com/api#server_restart) |  |
| `POST /mcp` | `/mcp` |  |

## No counterpart in Wigwag

Wigwag has nothing like these routes. They belong to the way WAHA is built.

| WAHA | What it is |
| --- | --- |
| `GET /api/screenshot` | Picture of the browser it runs WhatsApp in |
| `GET /api/server/debug/browser/trace/{session}` | Debug trace of its browser |
| `GET /api/server/debug/cpu` | Debug profile of its processor use |
| `GET /api/server/debug/heapsnapshot` | Debug dump of its memory |
| `POST /api/apps/{app}/{session}/purge` | Empties the storage of its app framework |
| `POST /api/apps/{id}/purge` | Empties the storage of its app framework |
| `POST /webhooks/chatwoot/{session}/{id}` | Address that Chatwoot itself calls |
