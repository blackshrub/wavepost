<!-- Made by scripts/routes.mjs from docs/switch/routes. Change the table there and run the script. -->

# From waxum to WavePost

[waxum](https://github.com/imtaqin/waxum) has 323 routes. For 297 of them WavePost has an operation, and for 14 another way, such as an address or a command. The other 12 have [no counterpart](#no-counterpart-in-wavepost).

## At a glance

| | waxum | WavePost |
| --- | --- | --- |
| Version | 0.19 | 1.3 |
| Runs beside it | nothing | nothing |
| Works without registering online | yes | yes |
| A plain send after a crash | lost | goes out |
| Failed webhook | list of failures on disk | tries for hours, on disk |
| Signed webhooks | yes | yes |
| Limit on new chats | setting, refuses | on by default, waits |
| Send with an idempotency key | no | yes |
| Memory at rest | 32 MB | 30 MB |
| First answer after a start | 0.13 s | 0.14 s |

How each line was read or measured stands in [the comparison](../comparison.md), with everything else the two can do.

**Your numbers** link again with a QR code today. [Moving them without one](../move.md) comes next.

## Route by route

Counted: every route in its route files, in version 0.19.0, commit cc08112 of 2026-12-24. The WavePost side follows the main branch, so an operation can be newer than the last release.

Names of fields and the shape of an answer differ. Follow a link to see the fields. Where we know that a part is missing in WavePost, the note says so.
Found a mistake? [Open an issue](https://github.com/blackshrub/wavepost/issues/new) with the route, or correct [the table](routes/waxum.tsv).

## Numbers

| waxum | WavePost | Note |
| --- | --- | --- |
| `DELETE /{session_id}` | [`DELETE /v1/devices/{device}`](https://wavepost.dev/api#devices_delete) |  |
| `DELETE /{session_id}/settings/new-chat-limit` | [`PATCH /v1/devices/{device}/settings`](https://wavepost.dev/api#devices_change_settings) |  |
| `DELETE /{session_id}/tags/{tag}` | [`PATCH /v1/devices/{device}/settings`](https://wavepost.dev/api#devices_change_settings) | The field `tags` |
| `GET /` | [`GET /v1/devices`](https://wavepost.dev/api#devices_list) | Its console starts here too. The dashboard of WavePost is at `/dashboard/` |
| `GET /qr-svg/{sid}` | [`GET /v1/devices/{device}/qr`](https://wavepost.dev/api#devices_qr) |  |
| `GET /search` | [`GET /v1/devices`](https://wavepost.dev/api#devices_list) |  |
| `GET /tags` | [`GET /v1/tags`](https://wavepost.dev/api#devices_tags) |  |
| `GET /{session_id}` | [`GET /v1/devices/{device}`](https://wavepost.dev/api#devices_get) |  |
| `GET /{session_id}/capping` | [`GET /v1/devices/{device}/new-chat-limit`](https://wavepost.dev/api#devices_new_chat_limit) |  |
| `GET /{session_id}/connect/wait` | [`POST /v1/devices`](https://wavepost.dev/api#devices_create)<br>[`GET /v1/devices/{device}/qr`](https://wavepost.dev/api#devices_qr)<br>[`GET /v1/devices/{device}`](https://wavepost.dev/api#devices_get) | The live steps come over /v1/events |
| `GET /{session_id}/device` | [`GET /v1/devices/{device}`](https://wavepost.dev/api#devices_get) |  |
| `GET /{session_id}/history-sync` | [`GET /v1/devices/{device}/settings`](https://wavepost.dev/api#devices_settings) |  |
| `GET /{session_id}/passkey` | [`GET /v1/devices/{device}/passkey`](https://wavepost.dev/api#devices_passkey) |  |
| `GET /{session_id}/profile` | [`GET /v1/devices/{device}`](https://wavepost.dev/api#devices_get) |  |
| `GET /{session_id}/qr` | [`GET /v1/devices/{device}/qr`](https://wavepost.dev/api#devices_qr) |  |
| `GET /{session_id}/reconnect` | [`GET /v1/devices/{device}/settings`](https://wavepost.dev/api#devices_settings) | The field `reconnect_tries` |
| `GET /{session_id}/settings/new-chat-limit` | [`GET /v1/devices/{device}/new-chats`](https://wavepost.dev/api#devices_new_chats) |  |
| `GET /{session_id}/status` | [`GET /v1/devices/{device}`](https://wavepost.dev/api#devices_get) |  |
| `GET /{session_id}/tags` | [`GET /v1/devices/{device}/settings`](https://wavepost.dev/api#devices_settings) | The field `tags` |
| `POST /` | [`POST /v1/devices`](https://wavepost.dev/api#devices_create) |  |
| `POST /disconnect-all` | [`POST /v1/devices/stop`](https://wavepost.dev/api#devices_stop_many) |  |
| `POST /purge` | [`POST /v1/devices/purge`](https://wavepost.dev/api#devices_purge) |  |
| `POST /reconnect-all` | [`POST /v1/devices/start`](https://wavepost.dev/api#devices_start_many) |  |
| `POST /sessions` | [`POST /v1/devices`](https://wavepost.dev/api#devices_create) |  |
| `POST /sessions/cloud` | [`POST /v1/devices`](https://wavepost.dev/api#devices_create)<br>[`PUT /v1/devices/{device}/cloud`](https://wavepost.dev/api#cloud_connect) |  |
| `POST /sessions/{sid}/{op}` | [`POST /v1/devices/{device}/start`](https://wavepost.dev/api#devices_start)<br>[`POST /v1/devices/{device}/stop`](https://wavepost.dev/api#devices_stop)<br>[`POST /v1/devices/{device}/logout`](https://wavepost.dev/api#devices_logout)<br>[`DELETE /v1/devices/{device}`](https://wavepost.dev/api#devices_delete) |  |
| `POST /{session_id}/appstate/resync` | [`POST /v1/devices/{device}/resync`](https://wavepost.dev/api#devices_resync) |  |
| `POST /{session_id}/connect` | [`POST /v1/devices/{device}/start`](https://wavepost.dev/api#devices_start)<br>[`POST /v1/devices/{device}/reconnect`](https://wavepost.dev/api#devices_reconnect) |  |
| `POST /{session_id}/disconnect` | [`POST /v1/devices/{device}/stop`](https://wavepost.dev/api#devices_stop) |  |
| `POST /{session_id}/export` | [`POST /v1/devices/{device}/export`](https://wavepost.dev/api#devices_export) |  |
| `POST /{session_id}/import` | [`POST /v1/devices/import`](https://wavepost.dev/api#devices_import) |  |
| `POST /{session_id}/logout` | [`POST /v1/devices/{device}/logout`](https://wavepost.dev/api#devices_logout) |  |
| `POST /{session_id}/pair` | [`POST /v1/devices/{device}/pair-code`](https://wavepost.dev/api#devices_pair_code) |  |
| `POST /{session_id}/passkey` | [`POST /v1/devices/{device}/passkey`](https://wavepost.dev/api#devices_answer_passkey) |  |
| `POST /{session_id}/passkey/confirm` | [`POST /v1/devices/{device}/passkey/confirm`](https://wavepost.dev/api#devices_confirm_passkey) |  |
| `POST /{session_id}/pause` | [`POST /v1/devices/{device}/stop`](https://wavepost.dev/api#devices_stop) |  |
| `POST /{session_id}/resume` | [`POST /v1/devices/{device}/start`](https://wavepost.dev/api#devices_start) |  |
| `POST /{session_id}/settings/link-previews` | [`PATCH /v1/devices/{device}/settings`](https://wavepost.dev/api#devices_change_settings) | The field `link_previews` |
| `POST /{session_id}/tags` | [`PATCH /v1/devices/{device}/settings`](https://wavepost.dev/api#devices_change_settings) | The field `tags` |
| `PUT /{session_id}/history-sync` | [`PATCH /v1/devices/{device}/settings`](https://wavepost.dev/api#devices_change_settings) |  |
| `PUT /{session_id}/reconnect` | [`PATCH /v1/devices/{device}/settings`](https://wavepost.dev/api#devices_change_settings) | The field `reconnect_tries` |
| `PUT /{session_id}/settings/new-chat-limit` | [`PATCH /v1/devices/{device}/settings`](https://wavepost.dev/api#devices_change_settings) | Limits per minute and per day. Another length of time is not offered |
| `PUT /{session_id}/tags` | [`PATCH /v1/devices/{device}/settings`](https://wavepost.dev/api#devices_change_settings) | The field `tags` |

## Messages

| waxum | WavePost | Note |
| --- | --- | --- |
| `GET /messages/search` | [`GET /v1/devices/{device}/messages/search`](https://wavepost.dev/api#messages_search) | One call for each device |
| `GET /{session_id}/messages` | [`GET /v1/devices/{device}/messages`](https://wavepost.dev/api#messages_list) |  |
| `GET /{session_id}/messages/chat/{chat_jid}` | [`GET /v1/devices/{device}/messages`](https://wavepost.dev/api#messages_list) |  |
| `GET /{session_id}/messages/search` | [`GET /v1/devices/{device}/messages/search`](https://wavepost.dev/api#messages_search) |  |
| `GET /{session_id}/messages/starred` | [`GET /v1/devices/{device}/messages`](https://wavepost.dev/api#messages_list) |  |
| `GET /{session_id}/polls/{chat}/{message_id}` | [`GET /v1/devices/{device}/messages/{id}/votes`](https://wavepost.dev/api#messages_votes) |  |
| `GET /{session_id}/store/chats/{jid}/kinds` | [`GET /v1/devices/{device}/messages`](https://wavepost.dev/api#messages_list) |  |
| `GET /{session_id}/store/chats/{jid}/links` | [`GET /v1/devices/{device}/messages`](https://wavepost.dev/api#messages_list) |  |
| `GET /{session_id}/store/chats/{jid}/messages` | [`GET /v1/devices/{device}/messages`](https://wavepost.dev/api#messages_list) |  |
| `GET /{session_id}/store/chats/{jid}/messages/{id}` | [`GET /v1/devices/{device}/messages/{id}`](https://wavepost.dev/api#messages_get) |  |
| `GET /{session_id}/store/chats/{jid}/messages/{id}/reactions` | [`GET /v1/devices/{device}/messages/{id}/reactions`](https://wavepost.dev/api#messages_reactions) |  |
| `GET /{session_id}/store/chats/{jid}/messages/{id}/receipts` | [`GET /v1/devices/{device}/messages/{id}/receipts`](https://wavepost.dev/api#messages_receipts) |  |
| `GET /{session_id}/store/recent` | [`GET /v1/devices/{device}/messages`](https://wavepost.dev/api#messages_list) |  |
| `GET /{session_id}/store/search` | [`GET /v1/devices/{device}/messages/search`](https://wavepost.dev/api#messages_search) |  |
| `GET /{session_id}/store/starred` | [`GET /v1/devices/{device}/messages`](https://wavepost.dev/api#messages_list) |  |
| `POST /{session_id}/cloud/flows/{flow_id}/send` | [`POST /v1/devices/{device}/messages/flow`](https://wavepost.dev/api#messages_send_flow) |  |
| `POST /{session_id}/media/download` | [`GET /v1/devices/{device}/messages/{id}/file`](https://wavepost.dev/api#messages_file) | By the id of the message. You need no media keys |
| `POST /{session_id}/messages/audio` | [`POST /v1/devices/{device}/messages/audio`](https://wavepost.dev/api#messages_send_audio)<br>[`POST /v1/devices/{device}/messages/voice`](https://wavepost.dev/api#messages_send_voice) |  |
| `POST /{session_id}/messages/buttons` | [`POST /v1/devices/{device}/messages/buttons`](https://wavepost.dev/api#messages_send_buttons) |  |
| `POST /{session_id}/messages/buttons-response` | [`POST /v1/devices/{device}/messages/{id}/press`](https://wavepost.dev/api#messages_press) |  |
| `POST /{session_id}/messages/cancel-payment` | [`POST /v1/devices/{device}/messages/{id}/payment-answer`](https://wavepost.dev/api#messages_answer_payment) |  |
| `POST /{session_id}/messages/catalog` | [`POST /v1/devices/{device}/messages/catalog`](https://wavepost.dev/api#messages_send_catalog) |  |
| `POST /{session_id}/messages/comment` | [`POST /v1/devices/{device}/messages/{id}/comments`](https://wavepost.dev/api#messages_comment) |  |
| `POST /{session_id}/messages/contact` | [`POST /v1/devices/{device}/messages/contacts`](https://wavepost.dev/api#messages_send_contacts) |  |
| `POST /{session_id}/messages/cta-url` | [`POST /v1/devices/{device}/messages/buttons`](https://wavepost.dev/api#messages_send_buttons) |  |
| `POST /{session_id}/messages/decline-payment` | [`POST /v1/devices/{device}/messages/{id}/payment-answer`](https://wavepost.dev/api#messages_answer_payment) |  |
| `POST /{session_id}/messages/delete-for-me` | [`POST /v1/devices/{device}/messages/{id}/delete-for-me`](https://wavepost.dev/api#messages_delete_for_me) |  |
| `POST /{session_id}/messages/document` | [`POST /v1/devices/{device}/messages/document`](https://wavepost.dev/api#messages_send_document) | WavePost does not quote messages that never existed (`fake_reply`) |
| `POST /{session_id}/messages/edit` | [`PUT /v1/devices/{device}/messages/{id}`](https://wavepost.dev/api#messages_edit) |  |
| `POST /{session_id}/messages/forward` | [`POST /v1/devices/{device}/messages/{id}/forward`](https://wavepost.dev/api#messages_forward) |  |
| `POST /{session_id}/messages/highly-structured` | [`POST /v1/devices/{device}/messages/raw`](https://wavepost.dev/api#messages_send_raw) |  |
| `POST /{session_id}/messages/image` | [`POST /v1/devices/{device}/messages/image`](https://wavepost.dev/api#messages_send_image) | WavePost does not quote messages that never existed (`fake_reply`) |
| `POST /{session_id}/messages/interactive` | [`POST /v1/devices/{device}/messages/buttons`](https://wavepost.dev/api#messages_send_buttons) | A button of the kind `other` |
| `POST /{session_id}/messages/interactive-response` | [`POST /v1/devices/{device}/messages/{id}/press`](https://wavepost.dev/api#messages_press) |  |
| `POST /{session_id}/messages/invoice` | [`POST /v1/devices/{device}/messages/invoice`](https://wavepost.dev/api#messages_send_invoice) |  |
| `POST /{session_id}/messages/list` | [`POST /v1/devices/{device}/messages/list`](https://wavepost.dev/api#messages_send_list) |  |
| `POST /{session_id}/messages/list-response` | [`POST /v1/devices/{device}/messages/{id}/press`](https://wavepost.dev/api#messages_press) |  |
| `POST /{session_id}/messages/location` | [`POST /v1/devices/{device}/messages/location`](https://wavepost.dev/api#messages_send_location) |  |
| `POST /{session_id}/messages/newsletter-admin-invite` | [`POST /v1/devices/{device}/messages/channel-admin-invite`](https://wavepost.dev/api#messages_send_channel_admin_invite) |  |
| `POST /{session_id}/messages/newsletter-follower-invite` | [`POST /v1/devices/{device}/messages/channel-invite`](https://wavepost.dev/api#messages_send_channel_invite) |  |
| `POST /{session_id}/messages/newsletter-forward` | [`POST /v1/devices/{device}/messages/{id}/forward`](https://wavepost.dev/api#messages_forward) | Names the channel it came from |
| `POST /{session_id}/messages/order` | [`POST /v1/devices/{device}/messages/order`](https://wavepost.dev/api#messages_send_order) |  |
| `POST /{session_id}/messages/order-details` | [`POST /v1/devices/{device}/messages/bill`](https://wavepost.dev/api#messages_send_bill) |  |
| `POST /{session_id}/messages/order-status` | [`POST /v1/devices/{device}/messages/order-status`](https://wavepost.dev/api#messages_send_order_status) |  |
| `POST /{session_id}/messages/payment-invite` | [`POST /v1/devices/{device}/messages/raw`](https://wavepost.dev/api#messages_send_raw) |  |
| `POST /{session_id}/messages/pin` | [`POST /v1/devices/{device}/messages/{id}/pin`](https://wavepost.dev/api#messages_pin)<br>[`DELETE /v1/devices/{device}/messages/{id}/pin`](https://wavepost.dev/api#messages_unpin) |  |
| `POST /{session_id}/messages/poll` | [`POST /v1/devices/{device}/messages/poll`](https://wavepost.dev/api#messages_send_poll) |  |
| `POST /{session_id}/messages/poll-update` | [`PUT /v1/devices/{device}/messages/{id}/vote`](https://wavepost.dev/api#messages_vote) |  |
| `POST /{session_id}/messages/product` | [`POST /v1/devices/{device}/messages/product`](https://wavepost.dev/api#messages_send_product) |  |
| `POST /{session_id}/messages/product-list` | [`POST /v1/devices/{device}/messages/products`](https://wavepost.dev/api#messages_send_products) |  |
| `POST /{session_id}/messages/quick-reply` | [`POST /v1/devices/{device}/messages/buttons`](https://wavepost.dev/api#messages_send_buttons) |  |
| `POST /{session_id}/messages/react` | [`PUT /v1/devices/{device}/messages/{id}/reaction`](https://wavepost.dev/api#messages_react)<br>[`DELETE /v1/devices/{device}/messages/{id}/reaction`](https://wavepost.dev/api#messages_unreact) |  |
| `POST /{session_id}/messages/read` | [`POST /v1/devices/{device}/messages/{id}/read`](https://wavepost.dev/api#messages_read) |  |
| `POST /{session_id}/messages/request-payment` | [`POST /v1/devices/{device}/messages/payment-request`](https://wavepost.dev/api#messages_request_payment) |  |
| `POST /{session_id}/messages/revoke` | [`DELETE /v1/devices/{device}/messages/{id}`](https://wavepost.dev/api#messages_revoke) |  |
| `POST /{session_id}/messages/scheduled-call` | [`POST /v1/devices/{device}/messages/scheduled-call`](https://wavepost.dev/api#messages_plan_call) |  |
| `POST /{session_id}/messages/scheduled-call-edit` | [`POST /v1/devices/{device}/messages/{id}/call-off`](https://wavepost.dev/api#messages_call_off) |  |
| `POST /{session_id}/messages/send-payment` | [`POST /v1/devices/{device}/messages/raw`](https://wavepost.dev/api#messages_send_raw) |  |
| `POST /{session_id}/messages/star` | [`POST /v1/devices/{device}/messages/{id}/star`](https://wavepost.dev/api#messages_star)<br>[`DELETE /v1/devices/{device}/messages/{id}/star`](https://wavepost.dev/api#messages_unstar) |  |
| `POST /{session_id}/messages/sticker` | [`POST /v1/devices/{device}/messages/sticker`](https://wavepost.dev/api#messages_send_sticker) |  |
| `POST /{session_id}/messages/template` | [`POST /v1/devices/{device}/messages/raw`](https://wavepost.dev/api#messages_send_raw) |  |
| `POST /{session_id}/messages/template-button-reply` | [`POST /v1/devices/{device}/messages/{id}/press`](https://wavepost.dev/api#messages_press) |  |
| `POST /{session_id}/messages/text` | [`POST /v1/devices/{device}/messages/text`](https://wavepost.dev/api#messages_send_text) | WavePost does not quote messages that never existed (`fake_reply`) |
| `POST /{session_id}/messages/video` | [`POST /v1/devices/{device}/messages/video`](https://wavepost.dev/api#messages_send_video) | WavePost does not quote messages that never existed (`fake_reply`) |
| `POST /{session_id}/polls/{chat}/{message_id}/vote` | [`PUT /v1/devices/{device}/messages/{id}/vote`](https://wavepost.dev/api#messages_vote) |  |
| `POST /{session_id}/spam/report` | [`POST /v1/devices/{device}/messages/{id}/report`](https://wavepost.dev/api#messages_report)<br>[`POST /v1/devices/{device}/groups/{group}/report-to-whatsapp`](https://wavepost.dev/api#groups_report_to_whatsapp) |  |
| `POST /{session_id}/status/react` | [`PUT /v1/devices/{device}/messages/{id}/reaction`](https://wavepost.dev/api#messages_react) |  |

## Chats

| waxum | WavePost |
| --- | --- |
| `DELETE /{session_id}/chats/{jid}` | [`DELETE /v1/devices/{device}/chats/{chat}`](https://wavepost.dev/api#chats_delete) |
| `GET /{session_id}/chats` | [`GET /v1/devices/{device}/chats`](https://wavepost.dev/api#chats_list) |
| `GET /{session_id}/chats/{jid}/exists` | [`GET /v1/devices/{device}/chats/{chat}`](https://wavepost.dev/api#chats_get) |
| `GET /{session_id}/store/chats` | [`GET /v1/devices/{device}/chats`](https://wavepost.dev/api#chats_list) |
| `GET /{session_id}/store/chats/{jid}` | [`GET /v1/devices/{device}/chats/{chat}`](https://wavepost.dev/api#chats_get) |
| `POST /{session_id}/chats/{jid}/archive` | [`POST /v1/devices/{device}/chats/{chat}/archive`](https://wavepost.dev/api#chats_archive)<br>[`DELETE /v1/devices/{device}/chats/{chat}/archive`](https://wavepost.dev/api#chats_unarchive) |
| `POST /{session_id}/chats/{jid}/clear` | [`POST /v1/devices/{device}/chats/{chat}/clear`](https://wavepost.dev/api#chats_clear) |
| `POST /{session_id}/chats/{jid}/mute` | [`POST /v1/devices/{device}/chats/{chat}/mute`](https://wavepost.dev/api#chats_mute)<br>[`DELETE /v1/devices/{device}/chats/{chat}/mute`](https://wavepost.dev/api#chats_unmute) |
| `POST /{session_id}/chats/{jid}/pin` | [`POST /v1/devices/{device}/chats/{chat}/pin`](https://wavepost.dev/api#chats_pin)<br>[`DELETE /v1/devices/{device}/chats/{chat}/pin`](https://wavepost.dev/api#chats_unpin) |
| `POST /{session_id}/chats/{jid}/read` | [`DELETE /v1/devices/{device}/chats/{chat}/unread`](https://wavepost.dev/api#chats_read)<br>[`POST /v1/devices/{device}/chats/{chat}/unread`](https://wavepost.dev/api#chats_unread) |
| `POST /{session_id}/chatstate/send` | [`POST /v1/devices/{device}/chats/{chat}/typing`](https://wavepost.dev/api#chats_typing) |
| `POST /{session_id}/chatstate/typing` | [`POST /v1/devices/{device}/chats/{chat}/typing`](https://wavepost.dev/api#chats_typing) |
| `POST /{session_id}/cloud/typing` | [`POST /v1/devices/{device}/chats/{chat}/typing`](https://wavepost.dev/api#chats_typing) |
| `PUT /{session_id}/chats/{jid}/disappearing` | [`PUT /v1/devices/{device}/chats/{chat}/disappearing`](https://wavepost.dev/api#chats_disappearing) |

## Contacts

| waxum | WavePost | Note |
| --- | --- | --- |
| `DELETE /{session_id}/cloud/blocked-users` | [`DELETE /v1/devices/{device}/contacts/{contact}/block`](https://wavepost.dev/api#contacts_unblock) |  |
| `GET /{session_id}/blocking/check/{jid}` | [`GET /v1/devices/{device}/blocks`](https://wavepost.dev/api#contacts_blocked) | Look for the person in the list |
| `GET /{session_id}/blocking/list` | [`GET /v1/devices/{device}/blocks`](https://wavepost.dev/api#contacts_blocked) |  |
| `GET /{session_id}/cloud/blocked-users` | [`GET /v1/devices/{device}/blocks`](https://wavepost.dev/api#contacts_blocked) |  |
| `GET /{session_id}/contacts` | [`GET /v1/devices/{device}/contacts`](https://wavepost.dev/api#contacts_list) |  |
| `GET /{session_id}/contacts/{jid}/lid` | [`POST /v1/devices/{device}/contacts/check`](https://wavepost.dev/api#contacts_check) |  |
| `GET /{session_id}/contacts/{jid}/picture` | [`GET /v1/devices/{device}/contacts/{contact}/picture`](https://wavepost.dev/api#contacts_picture) |  |
| `GET /{session_id}/store/contacts` | [`GET /v1/devices/{device}/contacts`](https://wavepost.dev/api#contacts_list) |  |
| `GET /{session_id}/store/contacts/{jid}` | [`GET /v1/devices/{device}/contacts/{contact}`](https://wavepost.dev/api#contacts_get) |  |
| `POST /{session_id}/blocking/block` | [`POST /v1/devices/{device}/contacts/{contact}/block`](https://wavepost.dev/api#contacts_block) |  |
| `POST /{session_id}/blocking/unblock` | [`DELETE /v1/devices/{device}/contacts/{contact}/block`](https://wavepost.dev/api#contacts_unblock) |  |
| `POST /{session_id}/cloud/blocked-users` | [`POST /v1/devices/{device}/contacts/{contact}/block`](https://wavepost.dev/api#contacts_block) |  |
| `POST /{session_id}/contacts/check` | [`POST /v1/devices/{device}/contacts/check`](https://wavepost.dev/api#contacts_check) |  |
| `POST /{session_id}/contacts/info` | [`GET /v1/devices/{device}/contacts/{contact}/info`](https://wavepost.dev/api#contacts_info) |  |
| `POST /{session_id}/contacts/users` | [`GET /v1/devices/{device}/contacts/{contact}/info`](https://wavepost.dev/api#contacts_info) |  |
| `POST /{session_id}/presence/subscribe` | [`POST /v1/devices/{device}/contacts/{contact}/watch`](https://wavepost.dev/api#contacts_watch) |  |
| `PUT /{session_id}/contacts/{jid}` | [`PUT /v1/devices/{device}/contacts/{contact}`](https://wavepost.dev/api#contacts_save) |  |

## Groups

| waxum | WavePost |
| --- | --- |
| `DELETE /{session_id}/groups/{group_jid}/admins` | [`POST /v1/devices/{device}/groups/{group}/participants/demote`](https://wavepost.dev/api#groups_demote) |
| `DELETE /{session_id}/groups/{group_jid}/participants` | [`POST /v1/devices/{device}/groups/{group}/participants/remove`](https://wavepost.dev/api#groups_remove) |
| `GET /{session_id}/groups` | [`GET /v1/devices/{device}/groups`](https://wavepost.dev/api#groups_list) |
| `GET /{session_id}/groups/invite/{code}` | [`GET /v1/devices/{device}/groups/preview`](https://wavepost.dev/api#groups_preview) |
| `GET /{session_id}/groups/{group_jid}` | [`GET /v1/devices/{device}/groups/{group}`](https://wavepost.dev/api#groups_get) |
| `GET /{session_id}/groups/{group_jid}/info` | [`GET /v1/devices/{device}/groups/{group}`](https://wavepost.dev/api#groups_get) |
| `GET /{session_id}/groups/{group_jid}/invite-link` | [`GET /v1/devices/{device}/groups/{group}/invite`](https://wavepost.dev/api#groups_invite)<br>[`POST /v1/devices/{device}/groups/{group}/invite/reset`](https://wavepost.dev/api#groups_reset_invite) |
| `POST /{session_id}/groups` | [`POST /v1/devices/{device}/groups`](https://wavepost.dev/api#groups_create) |
| `POST /{session_id}/groups/join` | [`POST /v1/devices/{device}/groups/join`](https://wavepost.dev/api#groups_join) |
| `POST /{session_id}/groups/{group_jid}/admins` | [`POST /v1/devices/{device}/groups/{group}/participants/promote`](https://wavepost.dev/api#groups_promote) |
| `POST /{session_id}/groups/{group_jid}/leave` | [`POST /v1/devices/{device}/groups/{group}/leave`](https://wavepost.dev/api#groups_leave) |
| `POST /{session_id}/groups/{group_jid}/participants` | [`POST /v1/devices/{device}/groups/{group}/participants`](https://wavepost.dev/api#groups_add) |
| `PUT /{session_id}/groups/{group_jid}/description` | [`PUT /v1/devices/{device}/groups/{group}/description`](https://wavepost.dev/api#groups_describe) |
| `PUT /{session_id}/groups/{group_jid}/picture` | [`PUT /v1/devices/{device}/groups/{group}/picture`](https://wavepost.dev/api#groups_set_picture) |
| `PUT /{session_id}/groups/{group_jid}/settings` | [`PATCH /v1/devices/{device}/groups/{group}/settings`](https://wavepost.dev/api#groups_settings) |
| `PUT /{session_id}/groups/{group_jid}/subject` | [`PUT /v1/devices/{device}/groups/{group}/name`](https://wavepost.dev/api#groups_rename) |

## Communities

| waxum | WavePost |
| --- | --- |
| `GET /{session_id}/communities` | [`GET /v1/devices/{device}/communities`](https://wavepost.dev/api#communities_list) |
| `GET /{session_id}/communities/{jid}/subgroups` | [`GET /v1/devices/{device}/communities/{community}/groups`](https://wavepost.dev/api#communities_groups) |
| `POST /{session_id}/communities` | [`POST /v1/devices/{device}/communities`](https://wavepost.dev/api#communities_create) |
| `POST /{session_id}/communities/{jid}/subgroups/{subgroup}/join` | [`POST /v1/devices/{device}/communities/{community}/groups/{group}/join`](https://wavepost.dev/api#communities_join_group) |

## Channels

| waxum | WavePost |
| --- | --- |
| `DELETE /{session_id}/newsletters/{jid}` | [`DELETE /v1/devices/{device}/channels/{channel}`](https://wavepost.dev/api#channels_delete) |
| `GET /{session_id}/newsletters/invite/{code}` | [`GET /v1/devices/{device}/channels/preview`](https://wavepost.dev/api#channels_preview) |
| `GET /{session_id}/newsletters/subscribed` | [`GET /v1/devices/{device}/channels`](https://wavepost.dev/api#channels_list) |
| `GET /{session_id}/newsletters/{jid}/admin-info` | [`GET /v1/devices/{device}/channels/{channel}/admins`](https://wavepost.dev/api#channels_admins) |
| `GET /{session_id}/newsletters/{jid}/followers` | [`GET /v1/devices/{device}/channels/{channel}/followers`](https://wavepost.dev/api#channels_followers) |
| `GET /{session_id}/newsletters/{jid}/messages` | [`GET /v1/devices/{device}/channels/{channel}/messages`](https://wavepost.dev/api#channels_messages) |
| `GET /{session_id}/newsletters/{jid}/metadata` | [`GET /v1/devices/{device}/channels/{channel}`](https://wavepost.dev/api#channels_get) |
| `POST /{session_id}/newsletters` | [`POST /v1/devices/{device}/channels`](https://wavepost.dev/api#channels_create)<br>[`PUT /v1/devices/{device}/channels/{channel}/picture`](https://wavepost.dev/api#channels_set_picture) |
| `POST /{session_id}/newsletters/{jid}/change-owner` | [`POST /v1/devices/{device}/channels/{channel}/owner`](https://wavepost.dev/api#channels_transfer) |
| `POST /{session_id}/newsletters/{jid}/demote` | [`POST /v1/devices/{device}/channels/{channel}/admins/demote`](https://wavepost.dev/api#channels_demote) |
| `POST /{session_id}/newsletters/{jid}/join` | [`POST /v1/devices/{device}/channels/{channel}/follow`](https://wavepost.dev/api#channels_follow) |
| `POST /{session_id}/newsletters/{jid}/leave` | [`DELETE /v1/devices/{device}/channels/{channel}/follow`](https://wavepost.dev/api#channels_unfollow) |
| `POST /{session_id}/newsletters/{jid}/messages/{server_id}/react` | [`POST /v1/devices/{device}/channels/{channel}/messages/{server_id}/reaction`](https://wavepost.dev/api#channels_react) |
| `POST /{session_id}/newsletters/{jid}/mute` | [`POST /v1/devices/{device}/channels/{channel}/mute`](https://wavepost.dev/api#channels_mute)<br>[`DELETE /v1/devices/{device}/channels/{channel}/mute`](https://wavepost.dev/api#channels_unmute) |

## Status

| waxum | WavePost |
| --- | --- |
| `POST /{session_id}/status/image` | [`POST /v1/devices/{device}/status/image`](https://wavepost.dev/api#status_post_image) |
| `POST /{session_id}/status/text` | [`POST /v1/devices/{device}/status/text`](https://wavepost.dev/api#status_post_text) |
| `POST /{session_id}/status/{message_id}/revoke` | [`DELETE /v1/devices/{device}/status/{id}`](https://wavepost.dev/api#status_delete) |

## Calls

| waxum | WavePost | Note |
| --- | --- | --- |
| `GET /{session_id}/calls/media/ws` | `/call/audio` | With `sound: client` in calls_start or calls_answer |
| `GET /{session_id}/calls/{call_id}/recording.wav` | [`GET /v1/devices/{device}/calls/{call}/recording`](https://wavepost.dev/api#calls_recording) |  |
| `POST /{session_id}/calls/accept` | [`POST /v1/devices/{device}/calls/{call}/answer`](https://wavepost.dev/api#calls_answer) | The field `say` |
| `POST /{session_id}/calls/play` | [`POST /v1/devices/{device}/calls`](https://wavepost.dev/api#calls_start) |  |
| `POST /{session_id}/calls/reject` | [`POST /v1/devices/{device}/calls/{call}/reject`](https://wavepost.dev/api#calls_reject) |  |
| `POST /{session_id}/calls/ring` | [`POST /v1/devices/{device}/calls`](https://wavepost.dev/api#calls_start) |  |
| `POST /{session_id}/calls/terminate` | [`POST /v1/devices/{device}/calls/{call}/hangup`](https://wavepost.dev/api#calls_hang_up) |  |
| `POST /{session_id}/calls/tts` | [`POST /v1/devices/{device}/calls`](https://wavepost.dev/api#calls_start) | The field `say` |
| `POST /{session_id}/calls/video-orientation` | `/call/video` | The first byte of each picture on the video socket is the turn. A change is told to the other phone |
| `POST /{session_id}/calls/{call_id}/transcript` | [`POST /v1/devices/{device}/calls/{call}/words`](https://wavepost.dev/api#calls_words) |  |

## Labels

| waxum | WavePost |
| --- | --- |
| `DELETE /{session_id}/labels/{label_id}` | [`DELETE /v1/devices/{device}/labels/{label}`](https://wavepost.dev/api#labels_delete) |
| `DELETE /{session_id}/labels/{label_id}/chats/{chat_jid}` | [`DELETE /v1/devices/{device}/labels/{label}/chats/{chat}`](https://wavepost.dev/api#labels_take) |
| `POST /{session_id}/labels` | [`PUT /v1/devices/{device}/labels/{label}`](https://wavepost.dev/api#labels_save) |
| `POST /{session_id}/labels/{label_id}/chats/{chat_jid}` | [`POST /v1/devices/{device}/labels/{label}/chats/{chat}`](https://wavepost.dev/api#labels_add) |
| `POST /{session_id}/labels/{label_id}/messages` | [`POST /v1/devices/{device}/labels/{label}/messages/{id}`](https://wavepost.dev/api#labels_add_message) |
| `POST /{session_id}/labels/{label_id}/messages/remove` | [`DELETE /v1/devices/{device}/labels/{label}/messages/{id}`](https://wavepost.dev/api#labels_take_message) |

## Profile

| waxum | WavePost |
| --- | --- |
| `DELETE /{session_id}/profile/picture` | [`DELETE /v1/devices/{device}/profile/picture`](https://wavepost.dev/api#profile_remove_picture) |
| `POST /{session_id}/cloud/business-profile/photo` | [`PUT /v1/devices/{device}/profile/picture`](https://wavepost.dev/api#profile_set_picture) |
| `POST /{session_id}/presence/set` | [`PUT /v1/devices/{device}/profile/presence`](https://wavepost.dev/api#profile_presence) |
| `PUT /{session_id}/profile` | [`PUT /v1/devices/{device}/profile/name`](https://wavepost.dev/api#profile_set_name)<br>[`PUT /v1/devices/{device}/profile/about`](https://wavepost.dev/api#profile_set_about)<br>[`PUT /v1/devices/{device}/profile/note`](https://wavepost.dev/api#profile_set_note)<br>[`PUT /v1/devices/{device}/profile/picture`](https://wavepost.dev/api#profile_set_picture) |

## Privacy

| waxum | WavePost |
| --- | --- |
| `GET /{session_id}/privacy/settings` | [`GET /v1/devices/{device}/privacy`](https://wavepost.dev/api#privacy_get) |
| `PUT /{session_id}/privacy/disappearing` | [`PUT /v1/devices/{device}/privacy/new-chats-disappear`](https://wavepost.dev/api#privacy_new_chats_disappear) |
| `PUT /{session_id}/privacy/settings` | [`PUT /v1/devices/{device}/privacy/{setting}`](https://wavepost.dev/api#privacy_change) |

## Business and catalog

| waxum | WavePost |
| --- | --- |
| `DELETE /{session_id}/business/cover-photo/{photo_id}` | [`DELETE /v1/devices/{device}/business/cover/{photo}`](https://wavepost.dev/api#business_remove_cover) |
| `GET /{session_id}/business/catalog` | [`GET /v1/devices/{device}/business/{business}/products`](https://wavepost.dev/api#business_products) |
| `GET /{session_id}/business/collections` | [`GET /v1/devices/{device}/business/{business}/collections`](https://wavepost.dev/api#business_collections) |
| `GET /{session_id}/business/order` | [`GET /v1/devices/{device}/business/{business}/orders/{order}`](https://wavepost.dev/api#business_order)<br>[`GET /v1/devices/{device}/messages/{id}/order`](https://wavepost.dev/api#messages_order) |
| `GET /{session_id}/cloud/business-profile` | [`GET /v1/devices/{device}/business/{business}`](https://wavepost.dev/api#business_get) |
| `PATCH /{session_id}/business/profile` | [`PATCH /v1/devices/{device}/business`](https://wavepost.dev/api#business_change) |
| `POST /{session_id}/cloud/business-profile` | [`PATCH /v1/devices/{device}/business`](https://wavepost.dev/api#business_change) |

## Official Cloud API

| waxum | WavePost | Note |
| --- | --- | --- |
| `DELETE /{session_id}/cloud/credit-sharing/{allocation_config_id}` | [`POST /v1/devices/{device}/cloud/graph`](https://wavepost.dev/api#cloud_graph) | With `path`: `<allocation>` |
| `DELETE /{session_id}/cloud/flows/{flow_id}` | [`DELETE /v1/devices/{device}/cloud/flows/{flow}`](https://wavepost.dev/api#cloud_delete_flow) |  |
| `DELETE /{session_id}/cloud/media/{media_id}` | [`DELETE /v1/devices/{device}/cloud/media/{media}`](https://wavepost.dev/api#cloud_delete_media) |  |
| `DELETE /{session_id}/cloud/qr-codes/{code}` | [`DELETE /v1/devices/{device}/cloud/qr-codes/{code}`](https://wavepost.dev/api#cloud_delete_qr_code) |  |
| `DELETE /{session_id}/cloud/subscribed-apps` | [`POST /v1/devices/{device}/cloud/graph`](https://wavepost.dev/api#cloud_graph) | With `path`: `{account}/subscribed_apps` |
| `DELETE /{session_id}/cloud/templates` | [`DELETE /v1/devices/{device}/cloud/templates`](https://wavepost.dev/api#cloud_delete_template) |  |
| `GET /{session_id}/cloud/analytics` | [`GET /v1/devices/{device}/cloud/analytics`](https://wavepost.dev/api#cloud_analytics) |  |
| `GET /{session_id}/cloud/assigned-users` | [`POST /v1/devices/{device}/cloud/graph`](https://wavepost.dev/api#cloud_graph) | With `path`: `{account}/assigned_users` |
| `GET /{session_id}/cloud/business-compliance` | [`POST /v1/devices/{device}/cloud/graph`](https://wavepost.dev/api#cloud_graph) | With `path`: `{number}/business_compliance_info` |
| `GET /{session_id}/cloud/business-portfolio` | [`POST /v1/devices/{device}/cloud/graph`](https://wavepost.dev/api#cloud_graph) | With `path`: `<business>` |
| `GET /{session_id}/cloud/client-wabas` | [`POST /v1/devices/{device}/cloud/graph`](https://wavepost.dev/api#cloud_graph) | With `path`: `<business>/client_whatsapp_business_accounts` |
| `GET /{session_id}/cloud/commerce-settings` | [`GET /v1/devices/{device}/cloud/shop`](https://wavepost.dev/api#cloud_shop) |  |
| `GET /{session_id}/cloud/conversation-analytics` | [`GET /v1/devices/{device}/cloud/analytics`](https://wavepost.dev/api#cloud_analytics) | With `about`: `conversations` |
| `GET /{session_id}/cloud/credit-lines` | [`POST /v1/devices/{device}/cloud/graph`](https://wavepost.dev/api#cloud_graph) | With `path`: `<business>/extendedcredits` |
| `GET /{session_id}/cloud/credit-lines/{credit_line_id}/allocations` | [`POST /v1/devices/{device}/cloud/graph`](https://wavepost.dev/api#cloud_graph) | With `path`: `<credit line>/owning_credit_allocation_configs` |
| `GET /{session_id}/cloud/credit-sharing/{allocation_config_id}` | [`POST /v1/devices/{device}/cloud/graph`](https://wavepost.dev/api#cloud_graph) | With `path`: `<allocation>` |
| `GET /{session_id}/cloud/debug-token` | [`GET /v1/devices/{device}/cloud/token`](https://wavepost.dev/api#cloud_token) |  |
| `GET /{session_id}/cloud/flow-endpoint/public-key` | [`GET /v1/devices/{device}/cloud/flow-endpoint`](https://wavepost.dev/api#cloud_flow_endpoint) |  |
| `GET /{session_id}/cloud/flows` | [`GET /v1/devices/{device}/cloud/flows`](https://wavepost.dev/api#cloud_flows) |  |
| `GET /{session_id}/cloud/flows/{flow_id}` | [`GET /v1/devices/{device}/cloud/flows/{flow}`](https://wavepost.dev/api#cloud_flow) |  |
| `GET /{session_id}/cloud/flows/{flow_id}/assets` | [`GET /v1/devices/{device}/cloud/flows/{flow}/json`](https://wavepost.dev/api#cloud_flow_json) |  |
| `GET /{session_id}/cloud/flows/{flow_id}/metrics` | [`GET /v1/devices/{device}/cloud/flows/{flow}/metrics`](https://wavepost.dev/api#cloud_flow_metrics) |  |
| `GET /{session_id}/cloud/media/{media_id}` | [`GET /v1/devices/{device}/cloud/media/{media}`](https://wavepost.dev/api#cloud_media) |  |
| `GET /{session_id}/cloud/media/{media_id}/download` | [`GET /v1/devices/{device}/cloud/media/{media}/file`](https://wavepost.dev/api#cloud_media_file) |  |
| `GET /{session_id}/cloud/owned-wabas` | [`POST /v1/devices/{device}/cloud/graph`](https://wavepost.dev/api#cloud_graph) | With `path`: `<business>/owned_whatsapp_business_accounts` |
| `GET /{session_id}/cloud/phone-number` | [`GET /v1/devices/{device}/cloud`](https://wavepost.dev/api#cloud_get) |  |
| `GET /{session_id}/cloud/phone-numbers` | [`GET /v1/devices/{device}/cloud/numbers`](https://wavepost.dev/api#cloud_numbers) |  |
| `GET /{session_id}/cloud/qr-codes` | [`GET /v1/devices/{device}/cloud/qr-codes`](https://wavepost.dev/api#cloud_qr_codes) |  |
| `GET /{session_id}/cloud/qr-codes/{code}` | [`GET /v1/devices/{device}/cloud/qr-codes/{code}`](https://wavepost.dev/api#cloud_qr_code) |  |
| `GET /{session_id}/cloud/subscribed-apps` | [`POST /v1/devices/{device}/cloud/graph`](https://wavepost.dev/api#cloud_graph) | With `path`: `{account}/subscribed_apps` |
| `GET /{session_id}/cloud/system-users` | [`POST /v1/devices/{device}/cloud/graph`](https://wavepost.dev/api#cloud_graph) | With `path`: `<business>/system_users` |
| `GET /{session_id}/cloud/templates` | [`GET /v1/devices/{device}/cloud/templates`](https://wavepost.dev/api#cloud_templates) |  |
| `GET /{session_id}/cloud/templates/namespace` | [`POST /v1/devices/{device}/cloud/graph`](https://wavepost.dev/api#cloud_graph) | With `path`: `{account}`, `query`: `fields=message_template_namespace` |
| `GET /{session_id}/cloud/templates/{template_id}` | [`GET /v1/devices/{device}/cloud/templates/{template}`](https://wavepost.dev/api#cloud_template) |  |
| `GET /{session_id}/cloud/waba` | [`POST /v1/devices/{device}/cloud/graph`](https://wavepost.dev/api#cloud_graph) | With `path`: `{account}` |
| `GET /{session_id}/cloud/webhook` | [`GET /v1/devices/{device}/cloud`](https://wavepost.dev/api#cloud_get) | The fields `webhook` and `verify_token` |
| `POST /{session_id}/cloud/assigned-users` | [`POST /v1/devices/{device}/cloud/graph`](https://wavepost.dev/api#cloud_graph) | With `path`: `{account}/assigned_users` |
| `POST /{session_id}/cloud/business-compliance` | [`POST /v1/devices/{device}/cloud/graph`](https://wavepost.dev/api#cloud_graph) | With `path`: `{number}/business_compliance_info` |
| `POST /{session_id}/cloud/commerce-settings` | [`PATCH /v1/devices/{device}/cloud/shop`](https://wavepost.dev/api#cloud_change_shop) |  |
| `POST /{session_id}/cloud/connect` | [`PUT /v1/devices/{device}/cloud`](https://wavepost.dev/api#cloud_connect) |  |
| `POST /{session_id}/cloud/credit-sharing` | [`POST /v1/devices/{device}/cloud/graph`](https://wavepost.dev/api#cloud_graph) | With `path`: `<credit line>/whatsapp_credit_sharing_and_attach` |
| `POST /{session_id}/cloud/deregister` | [`POST /v1/devices/{device}/cloud/deregister`](https://wavepost.dev/api#cloud_deregister) |  |
| `POST /{session_id}/cloud/embedded-signup/exchange` | [`POST /v1/cloud/sign-up`](https://wavepost.dev/api#cloud_sign_up) |  |
| `POST /{session_id}/cloud/flow-endpoint` | [`PUT /v1/devices/{device}/cloud/flow-endpoint`](https://wavepost.dev/api#cloud_set_flow_endpoint) |  |
| `POST /{session_id}/cloud/flow-endpoint/exchange` | `/cloud/flow/{device}` | Opens each question of Meta, asks your address and seals the answer |
| `POST /{session_id}/cloud/flows` | [`POST /v1/devices/{device}/cloud/flows`](https://wavepost.dev/api#cloud_create_flow) |  |
| `POST /{session_id}/cloud/flows-migrate` | [`POST /v1/devices/{device}/cloud/flows/copy`](https://wavepost.dev/api#cloud_copy_flows) |  |
| `POST /{session_id}/cloud/flows/{flow_id}` | [`PATCH /v1/devices/{device}/cloud/flows/{flow}`](https://wavepost.dev/api#cloud_change_flow) |  |
| `POST /{session_id}/cloud/flows/{flow_id}/deprecate` | [`POST /v1/devices/{device}/cloud/flows/{flow}/retire`](https://wavepost.dev/api#cloud_retire_flow) |  |
| `POST /{session_id}/cloud/flows/{flow_id}/publish` | [`POST /v1/devices/{device}/cloud/flows/{flow}/publish`](https://wavepost.dev/api#cloud_publish_flow) |  |
| `POST /{session_id}/cloud/media` | [`POST /v1/devices/{device}/cloud/media`](https://wavepost.dev/api#cloud_upload_media) |  |
| `POST /{session_id}/cloud/qr-codes` | [`POST /v1/devices/{device}/cloud/qr-codes`](https://wavepost.dev/api#cloud_create_qr_code) |  |
| `POST /{session_id}/cloud/qr-codes/{code}` | [`PATCH /v1/devices/{device}/cloud/qr-codes/{code}`](https://wavepost.dev/api#cloud_change_qr_code) |  |
| `POST /{session_id}/cloud/register` | [`POST /v1/devices/{device}/cloud/register`](https://wavepost.dev/api#cloud_register) |  |
| `POST /{session_id}/cloud/request-code` | [`POST /v1/devices/{device}/cloud/request-code`](https://wavepost.dev/api#cloud_request_code) |  |
| `POST /{session_id}/cloud/subscribed-apps` | [`PUT /v1/devices/{device}/cloud`](https://wavepost.dev/api#cloud_connect) | WavePost does this by itself when you give the field `gateway` |
| `POST /{session_id}/cloud/templates` | [`POST /v1/devices/{device}/cloud/templates`](https://wavepost.dev/api#cloud_create_template) |  |
| `POST /{session_id}/cloud/templates/{template_id}` | [`PATCH /v1/devices/{device}/cloud/templates/{template}`](https://wavepost.dev/api#cloud_change_template) |  |
| `POST /{session_id}/cloud/two-step-pin` | [`PUT /v1/devices/{device}/cloud/pin`](https://wavepost.dev/api#cloud_set_pin) |  |
| `POST /{session_id}/cloud/verify-code` | [`POST /v1/devices/{device}/cloud/verify-code`](https://wavepost.dev/api#cloud_verify_code) |  |
| `POST /{session_id}/cloud/webhook` | [`PUT /v1/devices/{device}/cloud`](https://wavepost.dev/api#cloud_connect) | The field `gateway` |
| `PUT /{session_id}/cloud/flows/{flow_id}/json` | [`PUT /v1/devices/{device}/cloud/flows/{flow}/json`](https://wavepost.dev/api#cloud_set_flow_json) |  |

## Webhooks

| waxum | WavePost | Note |
| --- | --- | --- |
| `DELETE /{session_id}/webhooks/{webhook_id}` | [`DELETE /v1/webhooks/{id}`](https://wavepost.dev/api#webhooks_delete) |  |
| `GET /{session_id}/webhooks` | [`GET /v1/webhooks`](https://wavepost.dev/api#webhooks_list) |  |
| `GET /{session_id}/webhooks/dlq` | [`GET /v1/webhooks/{id}/deliveries`](https://wavepost.dev/api#webhooks_deliveries) |  |
| `POST /webhooks/reenable-all` | [`PATCH /v1/webhooks/{id}`](https://wavepost.dev/api#webhooks_update) | One call for each webhook |
| `POST /{session_id}/webhooks` | [`POST /v1/webhooks`](https://wavepost.dev/api#webhooks_create) |  |
| `POST /{session_id}/webhooks/dlq/{entry_id}/replay` | [`POST /v1/deliveries/{id}/resend`](https://wavepost.dev/api#webhooks_resend) |  |
| `POST /{session_id}/webhooks/{webhook_id}/enable` | [`PATCH /v1/webhooks/{id}`](https://wavepost.dev/api#webhooks_update) |  |

## Live events

| waxum | WavePost |
| --- | --- |
| `GET /events/tail` | `/v1/events` |
| `GET /{session_id}/store/events` | `/v1/events` |

## Blasts

| waxum | WavePost | Note |
| --- | --- | --- |
| `GET /blasts` | [`GET /v1/devices/{device}/blasts`](https://wavepost.dev/api#blasts_list) | One call for each device |
| `GET /{session_id}/blasts` | [`GET /v1/devices/{device}/blasts`](https://wavepost.dev/api#blasts_list) |  |
| `GET /{session_id}/blasts/{id}` | [`GET /v1/devices/{device}/blasts/{id}`](https://wavepost.dev/api#blasts_get) |  |
| `GET /{session_id}/blasts/{id}/recipients` | [`GET /v1/devices/{device}/blasts/{id}/recipients`](https://wavepost.dev/api#blasts_recipients) |  |
| `POST /{session_id}/blast` | [`POST /v1/devices/{device}/blasts`](https://wavepost.dev/api#blasts_create) | The field `skip_blasts` |
| `POST /{session_id}/blasts/{id}/cancel` | [`POST /v1/devices/{device}/blasts/{id}/cancel`](https://wavepost.dev/api#blasts_cancel) |  |
| `POST /{session_id}/blasts/{id}/retry` | [`POST /v1/devices/{device}/blasts/{id}/retry`](https://wavepost.dev/api#blasts_retry) |  |

## Planned messages

| waxum | WavePost | Note |
| --- | --- | --- |
| `DELETE /{session_id}/scheduled/{id}` | [`POST /v1/devices/{device}/schedules/{id}/cancel`](https://wavepost.dev/api#schedules_cancel) |  |
| `GET /scheduled` | [`GET /v1/devices/{device}/schedules`](https://wavepost.dev/api#schedules_list) | One call for each device |
| `GET /{session_id}/scheduled` | [`GET /v1/devices/{device}/schedules`](https://wavepost.dev/api#schedules_list) |  |

## Files

| waxum | WavePost |
| --- | --- |
| `POST /{session_id}/media/upload` | [`POST /v1/media`](https://wavepost.dev/api#media_upload) |

## Keys

| waxum | WavePost | Note |
| --- | --- | --- |
| `GET /tokens` | [`GET /v1/keys`](https://wavepost.dev/api#keys_list) |  |
| `POST /tokens` | [`POST /v1/keys`](https://wavepost.dev/api#keys_create) | `devices: ["shop-*"]` makes a key for all numbers whose name starts with `shop-` |
| `POST /tokens/{id}/revoke` | [`DELETE /v1/keys/{id}`](https://wavepost.dev/api#keys_revoke) |  |

## Server

| waxum | WavePost |
| --- | --- |
| `GET /api/v1/info` | [`GET /v1/server`](https://wavepost.dev/api#server_info) |
| `GET /health` | `/health` |
| `GET /livez` | `/health` |
| `GET /login` | `/dashboard/` |
| `GET /metrics` | `/metrics` |
| `GET /readyz` | `/health` |
| `GET /s/{sid}` | `/dashboard/` |
| `GET /stats` | [`GET /v1/server/metrics`](https://wavepost.dev/api#server_metrics)<br>[`GET /v1/devices`](https://wavepost.dev/api#devices_list) |
| `GET /{session_id}/bridge/ws` | `/v1/devices/{device}/bridge` |
| `POST /login` | `/dashboard/` |
| `POST /logout` | `/dashboard/` |

## Quick replies

| waxum | WavePost |
| --- | --- |
| `DELETE /{session_id}/quick-replies/{id}` | [`DELETE /v1/devices/{device}/quick-replies/{id}`](https://wavepost.dev/api#quick_replies_delete) |
| `PUT /{session_id}/quick-replies` | [`PUT /v1/devices/{device}/quick-replies/{id}`](https://wavepost.dev/api#quick_replies_save) |

## Whatsapp

| waxum | WavePost |
| --- | --- |
| `GET /{session_id}/bots` | [`GET /v1/devices/{device}/whatsapp/bots`](https://wavepost.dev/api#whatsapp_bots) |
| `POST /{session_id}/mex/mutate` | [`POST /v1/devices/{device}/whatsapp/query`](https://wavepost.dev/api#whatsapp_query) |
| `POST /{session_id}/mex/query` | [`POST /v1/devices/{device}/whatsapp/query`](https://wavepost.dev/api#whatsapp_query) |

## Speech

| waxum | WavePost |
| --- | --- |
| `GET /tts/preview` | [`POST /v1/speech`](https://wavepost.dev/api#speech_say) |
| `GET /voices` | [`GET /v1/speech/voices`](https://wavepost.dev/api#speech_voices) |

## No counterpart in WavePost

WavePost has nothing like these routes. They belong to the way waxum is built.

| waxum | What it is |
| --- | --- |
| `DELETE /{session_id}/tctoken/expired` | Clears old privacy tokens in the store of its protocol library |
| `GET /assets/art/{name}` | Picture file of its console |
| `GET /assets/console.css` | Style file of its console |
| `GET /assets/logo.png` | Picture file of its console |
| `GET /assets/playground.js` | Script file of its console |
| `GET /data` | Piece of HTML its console loads for the overview |
| `GET /status` | State of its own NATS stream |
| `GET /streams/{stream_name}/consumers` | Console of its own NATS stream |
| `GET /{session_id}/tctoken/list` | Looks into the privacy tokens in the store of its protocol library |
| `GET /{session_id}/tctoken/{jid}` | Looks into the privacy tokens in the store of its protocol library |
| `POST /streams/{stream_name}/purge` | Empties its own NATS stream |
| `POST /{session_id}/tctoken/issue` | Asks for privacy tokens by hand, a step of the protocol library |
