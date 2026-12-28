<!-- Made by scripts/routes.mjs from docs/switch/routes. Change the table there and run the script. -->

# From Evolution API to WavePost

[Evolution API](https://github.com/EvolutionAPI/evolution-api) has 209 routes. For 183 of them WavePost has an operation, and for 8 another way, such as an address or a command. The other 18 have [no counterpart](#no-counterpart-in-wavepost).

## At a glance

| | Evolution API | WavePost |
| --- | --- | --- |
| Version | 2.4 candidate | 1.3 |
| Runs beside it | PostgreSQL or MySQL, Redis | nothing |
| Works without registering online | up to 2.3.8 | yes |
| A plain send after a crash | lost | goes out |
| Failed webhook | 10 tries, in memory | tries for hours, on disk |
| Signed webhooks | JWT in a header | yes |
| Limit on new chats | no | on by default, waits |
| Send with an idempotency key | no | yes |
| Memory at rest | 311 MB | 30 MB |
| First answer after a start | 15.2 s | 0.14 s |

How each line was read or measured stands in [the comparison](../comparison.md), with everything else the two can do.

**Your numbers move without a new QR code.** `wavepost move` reads them from Evolution API, with their chats, contacts and webhooks. [How it goes](../move.md).

## Route by route

Counted: every route in its router files, with the full path, in version 2.4.0, commit 43079e4 of 2026-12-18. The WavePost side follows the main branch, so an operation can be newer than the last release.

**The 38 routes most apps use answer here under the address they have in Evolution API** and are marked "same address" below. [What stays the same](../evolution-api.md). For the others:

Names of fields and the shape of an answer differ. Follow a link to see the fields. Where we know that a part is missing in WavePost, the note says so.
Found a mistake? [Open an issue](https://github.com/blackshrub/wavepost/issues/new) with the route, or correct [the table](routes/evolution-api.tsv).

## Numbers

| Evolution API | WavePost | Note |
| --- | --- | --- |
| `POST /instance/create` | Same address, or [`POST /v1/devices`](https://wavepost.dev/api#devices_create) |  |
| `POST /instance/restart/{instanceName}` | Same address, or [`POST /v1/devices/{device}/reconnect`](https://wavepost.dev/api#devices_reconnect) |  |
| `GET /instance/connect/{instanceName}` | Same address, or [`GET /v1/devices/{device}/qr`](https://wavepost.dev/api#devices_qr)<br>[`POST /v1/devices/{device}/pair-code`](https://wavepost.dev/api#devices_pair_code)<br>[`POST /v1/devices/{device}/start`](https://wavepost.dev/api#devices_start) |  |
| `GET /instance/connectionState/{instanceName}` | Same address, or [`GET /v1/devices/{device}`](https://wavepost.dev/api#devices_get) |  |
| `GET /instance/fetchInstances` | Same address, or [`GET /v1/devices`](https://wavepost.dev/api#devices_list) |  |
| `DELETE /instance/logout/{instanceName}` | Same address, or [`POST /v1/devices/{device}/logout`](https://wavepost.dev/api#devices_logout) |  |
| `DELETE /instance/delete/{instanceName}` | Same address, or [`DELETE /v1/devices/{device}`](https://wavepost.dev/api#devices_delete) |  |
| `GET /label/syncLabels/{instanceName}` | [`POST /v1/devices/{device}/resync`](https://wavepost.dev/api#devices_resync) | Fetches labels, chats and settings from WhatsApp again |
| `POST /proxy/set/{instanceName}` | [`PUT /v1/devices/{device}/proxy`](https://wavepost.dev/api#devices_set_proxy) |  |
| `GET /proxy/find/{instanceName}` | [`GET /v1/devices/{device}/proxy`](https://wavepost.dev/api#devices_proxy) |  |
| `POST /settings/set/{instanceName}` | Same address, or [`PATCH /v1/devices/{device}/settings`](https://wavepost.dev/api#devices_change_settings) |  |
| `GET /settings/find/{instanceName}` | Same address, or [`GET /v1/devices/{device}/settings`](https://wavepost.dev/api#devices_settings) |  |

## Messages

| Evolution API | WavePost | Note |
| --- | --- | --- |
| `POST /s3/getMedia/{instanceName}` | [`GET /v1/devices/{device}/messages/{id}/file`](https://wavepost.dev/api#messages_file) |  |
| `POST /s3/getMediaUrl/{instanceName}` | [`POST /v1/devices/{device}/messages/{id}/file-link`](https://wavepost.dev/api#messages_file_link) |  |
| `POST /chat/markMessageAsRead/{instanceName}` | Same address, or [`POST /v1/devices/{device}/messages/{id}/read`](https://wavepost.dev/api#messages_read) |  |
| `POST /chat/markMessageAsPlayed/{instanceName}` | [`POST /v1/devices/{device}/messages/{id}/played`](https://wavepost.dev/api#messages_played) |  |
| `DELETE /chat/deleteMessageForEveryone/{instanceName}` | Same address, or [`DELETE /v1/devices/{device}/messages/{id}`](https://wavepost.dev/api#messages_revoke) |  |
| `POST /chat/getBase64FromMediaMessage/{instanceName}` | Same address, or [`GET /v1/devices/{device}/messages/{id}/file`](https://wavepost.dev/api#messages_file) |  |
| `POST /chat/updateMessage/{instanceName}` | Same address, or [`PUT /v1/devices/{device}/messages/{id}`](https://wavepost.dev/api#messages_edit) |  |
| `POST /chat/findMessages/{instanceName}` | Same address, or [`GET /v1/devices/{device}/messages`](https://wavepost.dev/api#messages_list)<br>[`GET /v1/devices/{device}/contacts`](https://wavepost.dev/api#contacts_list) |  |
| `POST /chat/findStatusMessage/{instanceName}` | [`GET /v1/devices/{device}/messages/{id}/receipts`](https://wavepost.dev/api#messages_receipts)<br>[`GET /v1/devices/{device}/messages/{id}`](https://wavepost.dev/api#messages_get) |  |
| `POST /chat/getPollVote/{instanceName}` | [`GET /v1/devices/{device}/messages/{id}/votes`](https://wavepost.dev/api#messages_votes) |  |
| `POST /group/sendInvite/{instanceName}` | [`POST /v1/devices/{device}/messages/group-invite`](https://wavepost.dev/api#messages_send_group_invite) |  |
| `POST /message/sendTemplate/{instanceName}` | [`POST /v1/devices/{device}/messages/template`](https://wavepost.dev/api#messages_send_template) |  |
| `POST /message/sendText/{instanceName}` | Same address, or [`POST /v1/devices/{device}/messages/text`](https://wavepost.dev/api#messages_send_text) |  |
| `POST /message/sendMedia/{instanceName}` | Same address, or [`POST /v1/devices/{device}/messages/image`](https://wavepost.dev/api#messages_send_image)<br>[`POST /v1/devices/{device}/messages/video`](https://wavepost.dev/api#messages_send_video)<br>[`POST /v1/devices/{device}/messages/document`](https://wavepost.dev/api#messages_send_document) |  |
| `POST /message/sendPtv/{instanceName}` | [`POST /v1/devices/{device}/messages/video-note`](https://wavepost.dev/api#messages_send_video_note) |  |
| `POST /message/sendWhatsAppAudio/{instanceName}` | Same address, or [`POST /v1/devices/{device}/messages/voice`](https://wavepost.dev/api#messages_send_voice)<br>[`POST /v1/devices/{device}/messages/audio`](https://wavepost.dev/api#messages_send_audio) |  |
| `POST /message/sendSticker/{instanceName}` | Same address, or [`POST /v1/devices/{device}/messages/sticker`](https://wavepost.dev/api#messages_send_sticker) |  |
| `POST /message/sendLocation/{instanceName}` | Same address, or [`POST /v1/devices/{device}/messages/location`](https://wavepost.dev/api#messages_send_location) |  |
| `POST /message/sendContact/{instanceName}` | Same address, or [`POST /v1/devices/{device}/messages/contacts`](https://wavepost.dev/api#messages_send_contacts) |  |
| `POST /message/sendReaction/{instanceName}` | Same address, or [`PUT /v1/devices/{device}/messages/{id}/reaction`](https://wavepost.dev/api#messages_react)<br>[`DELETE /v1/devices/{device}/messages/{id}/reaction`](https://wavepost.dev/api#messages_unreact) |  |
| `POST /message/sendPollVote/{instanceName}` | [`PUT /v1/devices/{device}/messages/{id}/vote`](https://wavepost.dev/api#messages_vote) |  |
| `POST /message/sendEventResponse/{instanceName}` | [`PUT /v1/devices/{device}/messages/{id}/answer`](https://wavepost.dev/api#messages_answer_event) | The field `guests` |
| `POST /message/sendPoll/{instanceName}` | Same address, or [`POST /v1/devices/{device}/messages/poll`](https://wavepost.dev/api#messages_send_poll) |  |
| `POST /message/sendProduct/{instanceName}` | [`POST /v1/devices/{device}/messages/product`](https://wavepost.dev/api#messages_send_product) |  |
| `POST /message/sendList/{instanceName}` | Same address, or [`POST /v1/devices/{device}/messages/list`](https://wavepost.dev/api#messages_send_list) |  |
| `POST /message/sendButtons/{instanceName}` | Same address, or [`POST /v1/devices/{device}/messages/buttons`](https://wavepost.dev/api#messages_send_buttons) | A button of the kind `pix` |
| `POST /message/sendCarousel/{instanceName}` | [`POST /v1/devices/{device}/messages/carousel`](https://wavepost.dev/api#messages_send_carousel) |  |

## Chats

| Evolution API | WavePost |
| --- | --- |
| `POST /chat/archiveChat/{instanceName}` | [`POST /v1/devices/{device}/chats/{chat}/archive`](https://wavepost.dev/api#chats_archive)<br>[`DELETE /v1/devices/{device}/chats/{chat}/archive`](https://wavepost.dev/api#chats_unarchive) |
| `POST /chat/markChatUnread/{instanceName}` | [`POST /v1/devices/{device}/chats/{chat}/unread`](https://wavepost.dev/api#chats_unread) |
| `POST /chat/sendPresence/{instanceName}` | Same address, or [`POST /v1/devices/{device}/chats/{chat}/typing`](https://wavepost.dev/api#chats_typing) |
| `POST /chat/findChats/{instanceName}` | Same address, or [`GET /v1/devices/{device}/chats`](https://wavepost.dev/api#chats_list) |
| `GET /chat/findChatByRemoteJid/{instanceName}` | [`GET /v1/devices/{device}/chats/{chat}`](https://wavepost.dev/api#chats_get) |

## Contacts

| Evolution API | WavePost |
| --- | --- |
| `POST /baileys/onWhatsapp/{instanceName}` | [`POST /v1/devices/{device}/contacts/check`](https://wavepost.dev/api#contacts_check) |
| `POST /baileys/profilePictureUrl/{instanceName}` | [`GET /v1/devices/{device}/contacts/{contact}/picture`](https://wavepost.dev/api#contacts_picture) |
| `POST /baileys/getUSyncDevices/{instanceName}` | [`GET /v1/devices/{device}/contacts/{contact}/info`](https://wavepost.dev/api#contacts_info) |
| `POST /chat/whatsappNumbers/{instanceName}` | Same address, or [`POST /v1/devices/{device}/contacts/check`](https://wavepost.dev/api#contacts_check) |
| `POST /chat/fetchProfilePictureUrl/{instanceName}` | Same address, or [`GET /v1/devices/{device}/contacts/{contact}/picture`](https://wavepost.dev/api#contacts_picture) |
| `POST /chat/updateBlockStatus/{instanceName}` | [`POST /v1/devices/{device}/contacts/{contact}/block`](https://wavepost.dev/api#contacts_block)<br>[`DELETE /v1/devices/{device}/contacts/{contact}/block`](https://wavepost.dev/api#contacts_unblock) |
| `POST /chat/findContacts/{instanceName}` | Same address, or [`GET /v1/devices/{device}/contacts`](https://wavepost.dev/api#contacts_list) |
| `POST /chat/fetchProfile/{instanceName}` | [`GET /v1/devices/{device}/contacts/{contact}/info`](https://wavepost.dev/api#contacts_info)<br>[`GET /v1/devices/{device}/contacts/{contact}/picture`](https://wavepost.dev/api#contacts_picture) |
| `POST /chat/fetchLid/{instanceName}` | [`POST /v1/devices/{device}/contacts/check`](https://wavepost.dev/api#contacts_check) |
| `POST /chat/updateContact/{instanceName}` | [`PUT /v1/devices/{device}/contacts/{contact}`](https://wavepost.dev/api#contacts_save) |

## Groups

| Evolution API | WavePost |
| --- | --- |
| `POST /group/create/{instanceName}` | Same address, or [`POST /v1/devices/{device}/groups`](https://wavepost.dev/api#groups_create) |
| `POST /group/updateGroupSubject/{instanceName}` | [`PUT /v1/devices/{device}/groups/{group}/name`](https://wavepost.dev/api#groups_rename) |
| `POST /group/updateGroupPicture/{instanceName}` | [`PUT /v1/devices/{device}/groups/{group}/picture`](https://wavepost.dev/api#groups_set_picture) |
| `POST /group/updateGroupDescription/{instanceName}` | [`PUT /v1/devices/{device}/groups/{group}/description`](https://wavepost.dev/api#groups_describe) |
| `GET /group/findGroupInfos/{instanceName}` | Same address, or [`GET /v1/devices/{device}/groups/{group}`](https://wavepost.dev/api#groups_get) |
| `GET /group/fetchAllGroups/{instanceName}` | Same address, or [`GET /v1/devices/{device}/groups`](https://wavepost.dev/api#groups_list) |
| `GET /group/participants/{instanceName}` | Same address, or [`GET /v1/devices/{device}/groups/{group}`](https://wavepost.dev/api#groups_get) |
| `GET /group/inviteCode/{instanceName}` | [`GET /v1/devices/{device}/groups/{group}/invite`](https://wavepost.dev/api#groups_invite) |
| `GET /group/inviteInfo/{instanceName}` | [`GET /v1/devices/{device}/groups/preview`](https://wavepost.dev/api#groups_preview) |
| `GET /group/acceptInviteCode/{instanceName}` | [`POST /v1/devices/{device}/groups/join`](https://wavepost.dev/api#groups_join) |
| `POST /group/revokeInviteCode/{instanceName}` | [`POST /v1/devices/{device}/groups/{group}/invite/reset`](https://wavepost.dev/api#groups_reset_invite) |
| `POST /group/updateParticipant/{instanceName}` | Same address, or [`POST /v1/devices/{device}/groups/{group}/participants`](https://wavepost.dev/api#groups_add)<br>[`POST /v1/devices/{device}/groups/{group}/participants/remove`](https://wavepost.dev/api#groups_remove)<br>[`POST /v1/devices/{device}/groups/{group}/participants/promote`](https://wavepost.dev/api#groups_promote)<br>[`POST /v1/devices/{device}/groups/{group}/participants/demote`](https://wavepost.dev/api#groups_demote) |
| `POST /group/updateSetting/{instanceName}` | [`PATCH /v1/devices/{device}/groups/{group}/settings`](https://wavepost.dev/api#groups_settings) |
| `POST /group/updateMemberAddMode/{instanceName}` | [`PATCH /v1/devices/{device}/groups/{group}/settings`](https://wavepost.dev/api#groups_settings) |
| `POST /group/toggleEphemeral/{instanceName}` | [`PATCH /v1/devices/{device}/groups/{group}/settings`](https://wavepost.dev/api#groups_settings) |
| `DELETE /group/leaveGroup/{instanceName}` | [`POST /v1/devices/{device}/groups/{group}/leave`](https://wavepost.dev/api#groups_leave) |

## Channels

| Evolution API | WavePost |
| --- | --- |
| `POST /chat/findChannels/{instanceName}` | [`GET /v1/devices/{device}/channels`](https://wavepost.dev/api#channels_list) |

## Status

| Evolution API | WavePost |
| --- | --- |
| `POST /message/sendStatus/{instanceName}` | [`POST /v1/devices/{device}/status/text`](https://wavepost.dev/api#status_post_text)<br>[`POST /v1/devices/{device}/status/image`](https://wavepost.dev/api#status_post_image)<br>[`POST /v1/devices/{device}/status/video`](https://wavepost.dev/api#status_post_video)<br>[`POST /v1/devices/{device}/status/voice`](https://wavepost.dev/api#status_post_voice) |

## Calls

| Evolution API | WavePost |
| --- | --- |
| `POST /call/offer/{instanceName}` | [`POST /v1/devices/{device}/calls`](https://wavepost.dev/api#calls_start) |

## Labels

| Evolution API | WavePost |
| --- | --- |
| `GET /label/findLabels/{instanceName}` | [`GET /v1/devices/{device}/labels`](https://wavepost.dev/api#labels_list) |
| `POST /label/handleLabel/{instanceName}` | [`POST /v1/devices/{device}/labels/{label}/chats/{chat}`](https://wavepost.dev/api#labels_add)<br>[`DELETE /v1/devices/{device}/labels/{label}/chats/{chat}`](https://wavepost.dev/api#labels_take) |

## Profile

| Evolution API | WavePost |
| --- | --- |
| `POST /chat/updateProfileName/{instanceName}` | [`PUT /v1/devices/{device}/profile/name`](https://wavepost.dev/api#profile_set_name) |
| `POST /chat/updateProfileStatus/{instanceName}` | [`PUT /v1/devices/{device}/profile/about`](https://wavepost.dev/api#profile_set_about) |
| `POST /chat/updateProfilePicture/{instanceName}` | [`PUT /v1/devices/{device}/profile/picture`](https://wavepost.dev/api#profile_set_picture) |
| `DELETE /chat/removeProfilePicture/{instanceName}` | [`DELETE /v1/devices/{device}/profile/picture`](https://wavepost.dev/api#profile_remove_picture) |
| `POST /instance/setPresence/{instanceName}` | Same address, or [`PUT /v1/devices/{device}/profile/presence`](https://wavepost.dev/api#profile_presence) |

## Privacy

| Evolution API | WavePost |
| --- | --- |
| `GET /chat/fetchPrivacySettings/{instanceName}` | [`GET /v1/devices/{device}/privacy`](https://wavepost.dev/api#privacy_get) |
| `POST /chat/updatePrivacySettings/{instanceName}` | [`PUT /v1/devices/{device}/privacy/{setting}`](https://wavepost.dev/api#privacy_change) |

## Business and catalog

| Evolution API | WavePost |
| --- | --- |
| `POST /business/getCatalog/{instanceName}` | [`GET /v1/devices/{device}/business/{business}/products`](https://wavepost.dev/api#business_products) |
| `POST /business/getCollections/{instanceName}` | [`GET /v1/devices/{device}/business/{business}/collections`](https://wavepost.dev/api#business_collections) |
| `POST /chat/fetchBusinessProfile/{instanceName}` | [`GET /v1/devices/{device}/business/{business}`](https://wavepost.dev/api#business_get) |

## Official Cloud API

| Evolution API | WavePost | Note |
| --- | --- | --- |
| `POST /evohub/channels/{id}/meta-connect` | [`PUT /v1/devices/{device}/cloud`](https://wavepost.dev/api#cloud_connect) | Directly with Meta, without the hub |
| `GET /webhook/evohub` | `/cloud/webhook` | The hub is a paid service between Evolution and Meta. WavePost connects a number to Meta directly, with `cloud.connect` |
| `POST /webhook/evohub` | `/cloud/webhook` | The hub is a paid service between Evolution and Meta. WavePost connects a number to Meta directly, with `cloud.connect` |
| `GET /webhook/meta` | `/cloud/webhook` | One address for every official number, with the signature checked |
| `POST /webhook/meta` | `/cloud/webhook` | One address for every official number, with the signature checked |
| `POST /template/create/{instanceName}` | [`POST /v1/devices/{device}/cloud/templates`](https://wavepost.dev/api#cloud_create_template) |  |
| `POST /template/edit/{instanceName}` | [`PATCH /v1/devices/{device}/cloud/templates/{template}`](https://wavepost.dev/api#cloud_change_template) |  |
| `DELETE /template/delete/{instanceName}` | [`DELETE /v1/devices/{device}/cloud/templates`](https://wavepost.dev/api#cloud_delete_template) |  |
| `GET /template/find/{instanceName}` | [`GET /v1/devices/{device}/cloud/templates`](https://wavepost.dev/api#cloud_templates) |  |

## Webhooks

| Evolution API | WavePost | Note |
| --- | --- | --- |
| `POST /kafka/set/{instanceName}` | [`POST /v1/webhooks`](https://wavepost.dev/api#webhooks_create) | A webhook with a `kafka://` address |
| `GET /kafka/find/{instanceName}` | [`GET /v1/webhooks`](https://wavepost.dev/api#webhooks_list) | A webhook with a `kafka://` address |
| `POST /nats/set/{instanceName}` | [`POST /v1/webhooks`](https://wavepost.dev/api#webhooks_create) | A webhook with a `nats://` address |
| `GET /nats/find/{instanceName}` | [`GET /v1/webhooks`](https://wavepost.dev/api#webhooks_list) | A webhook with a `nats://` address |
| `POST /pusher/set/{instanceName}` | [`POST /v1/webhooks`](https://wavepost.dev/api#webhooks_create) | A webhook with a `pusher://` address |
| `GET /pusher/find/{instanceName}` | [`GET /v1/webhooks`](https://wavepost.dev/api#webhooks_list) | A webhook with a `pusher://` address |
| `POST /rabbitmq/set/{instanceName}` | [`POST /v1/webhooks`](https://wavepost.dev/api#webhooks_create) | A webhook with an `amqp://` address |
| `GET /rabbitmq/find/{instanceName}` | [`GET /v1/webhooks`](https://wavepost.dev/api#webhooks_list) | A webhook with an `amqp://` address |
| `POST /sqs/set/{instanceName}` | [`POST /v1/webhooks`](https://wavepost.dev/api#webhooks_create) | A webhook with an `sqs://` address |
| `GET /sqs/find/{instanceName}` | [`GET /v1/webhooks`](https://wavepost.dev/api#webhooks_list) | A webhook with an `sqs://` address |
| `POST /webhook/set/{instanceName}` | Same address, or [`POST /v1/webhooks`](https://wavepost.dev/api#webhooks_create) |  |
| `GET /webhook/find/{instanceName}` | Same address, or [`GET /v1/webhooks`](https://wavepost.dev/api#webhooks_list) |  |

## Live events

| Evolution API | WavePost | Note |
| --- | --- | --- |
| `POST /websocket/set/{instanceName}` | `/v1/events` | The live stream is always on. The key decides which numbers it shows |
| `GET /websocket/find/{instanceName}` | `/v1/events` | The live stream is always on. The key decides which numbers it shows |

## Bots

| Evolution API | WavePost | Note |
| --- | --- | --- |
| `POST /dify/create/{instanceName}` | [`POST /v1/devices/{device}/bots`](https://wavepost.dev/api#bots_create) |  |
| `GET /dify/find/{instanceName}` | [`GET /v1/devices/{device}/bots`](https://wavepost.dev/api#bots_list) |  |
| `GET /dify/fetch/{difyId}/{instanceName}` | [`GET /v1/devices/{device}/bots/{id}`](https://wavepost.dev/api#bots_get) |  |
| `PUT /dify/update/{difyId}/{instanceName}` | [`PATCH /v1/devices/{device}/bots/{id}`](https://wavepost.dev/api#bots_update) |  |
| `DELETE /dify/delete/{difyId}/{instanceName}` | [`DELETE /v1/devices/{device}/bots/{id}`](https://wavepost.dev/api#bots_delete) |  |
| `POST /dify/settings/{instanceName}` | [`PATCH /v1/devices/{device}/bots/{id}`](https://wavepost.dev/api#bots_update) | Set in each bot. There are no shared defaults |
| `GET /dify/fetchSettings/{instanceName}` | [`GET /v1/devices/{device}/bots/{id}`](https://wavepost.dev/api#bots_get) | Set in each bot. There are no shared defaults |
| `POST /dify/changeStatus/{instanceName}` | [`POST /v1/devices/{device}/bot-conversations/{chat}/pause`](https://wavepost.dev/api#bots_pause)<br>[`POST /v1/devices/{device}/bot-conversations/{chat}/resume`](https://wavepost.dev/api#bots_resume)<br>[`DELETE /v1/devices/{device}/bot-conversations/{chat}`](https://wavepost.dev/api#bots_end) |  |
| `GET /dify/fetchSessions/{difyId}/{instanceName}` | [`GET /v1/devices/{device}/bot-conversations`](https://wavepost.dev/api#bots_conversations) |  |
| `POST /dify/ignoreJid/{instanceName}` | [`PATCH /v1/devices/{device}/bots/{id}`](https://wavepost.dev/api#bots_update) | The field `except` of the bot |
| `POST /evoai/create/{instanceName}` | [`POST /v1/devices/{device}/bots`](https://wavepost.dev/api#bots_create) |  |
| `GET /evoai/find/{instanceName}` | [`GET /v1/devices/{device}/bots`](https://wavepost.dev/api#bots_list) |  |
| `GET /evoai/fetch/{evoaiId}/{instanceName}` | [`GET /v1/devices/{device}/bots/{id}`](https://wavepost.dev/api#bots_get) | Evo AI speaks A2A, the service `a2a` of a bot |
| `PUT /evoai/update/{evoaiId}/{instanceName}` | [`PATCH /v1/devices/{device}/bots/{id}`](https://wavepost.dev/api#bots_update) | Evo AI speaks A2A, the service `a2a` of a bot |
| `DELETE /evoai/delete/{evoaiId}/{instanceName}` | [`DELETE /v1/devices/{device}/bots/{id}`](https://wavepost.dev/api#bots_delete) | Evo AI speaks A2A, the service `a2a` of a bot |
| `POST /evoai/settings/{instanceName}` | [`PATCH /v1/devices/{device}/bots/{id}`](https://wavepost.dev/api#bots_update) | Set in each bot. There are no shared defaults |
| `GET /evoai/fetchSettings/{instanceName}` | [`GET /v1/devices/{device}/bots/{id}`](https://wavepost.dev/api#bots_get) | Set in each bot. There are no shared defaults |
| `POST /evoai/changeStatus/{instanceName}` | [`POST /v1/devices/{device}/bot-conversations/{chat}/pause`](https://wavepost.dev/api#bots_pause)<br>[`POST /v1/devices/{device}/bot-conversations/{chat}/resume`](https://wavepost.dev/api#bots_resume)<br>[`DELETE /v1/devices/{device}/bot-conversations/{chat}`](https://wavepost.dev/api#bots_end) |  |
| `GET /evoai/fetchSessions/{evoaiId}/{instanceName}` | [`GET /v1/devices/{device}/bot-conversations`](https://wavepost.dev/api#bots_conversations) | Evo AI speaks A2A, the service `a2a` of a bot |
| `POST /evoai/ignoreJid/{instanceName}` | [`PATCH /v1/devices/{device}/bots/{id}`](https://wavepost.dev/api#bots_update) | The field `except` of the bot |
| `POST /evolutionBot/create/{instanceName}` | [`POST /v1/devices/{device}/bots`](https://wavepost.dev/api#bots_create) |  |
| `GET /evolutionBot/find/{instanceName}` | [`GET /v1/devices/{device}/bots`](https://wavepost.dev/api#bots_list) |  |
| `GET /evolutionBot/fetch/{evolutionBotId}/{instanceName}` | [`GET /v1/devices/{device}/bots/{id}`](https://wavepost.dev/api#bots_get) |  |
| `PUT /evolutionBot/update/{evolutionBotId}/{instanceName}` | [`PATCH /v1/devices/{device}/bots/{id}`](https://wavepost.dev/api#bots_update) |  |
| `DELETE /evolutionBot/delete/{evolutionBotId}/{instanceName}` | [`DELETE /v1/devices/{device}/bots/{id}`](https://wavepost.dev/api#bots_delete) |  |
| `POST /evolutionBot/settings/{instanceName}` | [`PATCH /v1/devices/{device}/bots/{id}`](https://wavepost.dev/api#bots_update) | Set in each bot. There are no shared defaults |
| `GET /evolutionBot/fetchSettings/{instanceName}` | [`GET /v1/devices/{device}/bots/{id}`](https://wavepost.dev/api#bots_get) | Set in each bot. There are no shared defaults |
| `POST /evolutionBot/changeStatus/{instanceName}` | [`POST /v1/devices/{device}/bot-conversations/{chat}/pause`](https://wavepost.dev/api#bots_pause)<br>[`POST /v1/devices/{device}/bot-conversations/{chat}/resume`](https://wavepost.dev/api#bots_resume)<br>[`DELETE /v1/devices/{device}/bot-conversations/{chat}`](https://wavepost.dev/api#bots_end) |  |
| `GET /evolutionBot/fetchSessions/{evolutionBotId}/{instanceName}` | [`GET /v1/devices/{device}/bot-conversations`](https://wavepost.dev/api#bots_conversations) |  |
| `POST /evolutionBot/ignoreJid/{instanceName}` | [`PATCH /v1/devices/{device}/bots/{id}`](https://wavepost.dev/api#bots_update) | The field `except` of the bot |
| `POST /flowise/create/{instanceName}` | [`POST /v1/devices/{device}/bots`](https://wavepost.dev/api#bots_create) |  |
| `GET /flowise/find/{instanceName}` | [`GET /v1/devices/{device}/bots`](https://wavepost.dev/api#bots_list) |  |
| `GET /flowise/fetch/{flowiseId}/{instanceName}` | [`GET /v1/devices/{device}/bots/{id}`](https://wavepost.dev/api#bots_get) |  |
| `PUT /flowise/update/{flowiseId}/{instanceName}` | [`PATCH /v1/devices/{device}/bots/{id}`](https://wavepost.dev/api#bots_update) |  |
| `DELETE /flowise/delete/{flowiseId}/{instanceName}` | [`DELETE /v1/devices/{device}/bots/{id}`](https://wavepost.dev/api#bots_delete) |  |
| `POST /flowise/settings/{instanceName}` | [`PATCH /v1/devices/{device}/bots/{id}`](https://wavepost.dev/api#bots_update) | Set in each bot. There are no shared defaults |
| `GET /flowise/fetchSettings/{instanceName}` | [`GET /v1/devices/{device}/bots/{id}`](https://wavepost.dev/api#bots_get) | Set in each bot. There are no shared defaults |
| `POST /flowise/changeStatus/{instanceName}` | [`POST /v1/devices/{device}/bot-conversations/{chat}/pause`](https://wavepost.dev/api#bots_pause)<br>[`POST /v1/devices/{device}/bot-conversations/{chat}/resume`](https://wavepost.dev/api#bots_resume)<br>[`DELETE /v1/devices/{device}/bot-conversations/{chat}`](https://wavepost.dev/api#bots_end) |  |
| `GET /flowise/fetchSessions/{flowiseId}/{instanceName}` | [`GET /v1/devices/{device}/bot-conversations`](https://wavepost.dev/api#bots_conversations) |  |
| `POST /flowise/ignoreJid/{instanceName}` | [`PATCH /v1/devices/{device}/bots/{id}`](https://wavepost.dev/api#bots_update) | The field `except` of the bot |
| `POST /n8n/create/{instanceName}` | [`POST /v1/devices/{device}/bots`](https://wavepost.dev/api#bots_create) |  |
| `GET /n8n/find/{instanceName}` | [`GET /v1/devices/{device}/bots`](https://wavepost.dev/api#bots_list) |  |
| `GET /n8n/fetch/{n8nId}/{instanceName}` | [`GET /v1/devices/{device}/bots/{id}`](https://wavepost.dev/api#bots_get) |  |
| `PUT /n8n/update/{n8nId}/{instanceName}` | [`PATCH /v1/devices/{device}/bots/{id}`](https://wavepost.dev/api#bots_update) |  |
| `DELETE /n8n/delete/{n8nId}/{instanceName}` | [`DELETE /v1/devices/{device}/bots/{id}`](https://wavepost.dev/api#bots_delete) |  |
| `POST /n8n/settings/{instanceName}` | [`PATCH /v1/devices/{device}/bots/{id}`](https://wavepost.dev/api#bots_update) | Set in each bot. There are no shared defaults |
| `GET /n8n/fetchSettings/{instanceName}` | [`GET /v1/devices/{device}/bots/{id}`](https://wavepost.dev/api#bots_get) | Set in each bot. There are no shared defaults |
| `POST /n8n/changeStatus/{instanceName}` | [`POST /v1/devices/{device}/bot-conversations/{chat}/pause`](https://wavepost.dev/api#bots_pause)<br>[`POST /v1/devices/{device}/bot-conversations/{chat}/resume`](https://wavepost.dev/api#bots_resume)<br>[`DELETE /v1/devices/{device}/bot-conversations/{chat}`](https://wavepost.dev/api#bots_end) |  |
| `GET /n8n/fetchSessions/{n8nId}/{instanceName}` | [`GET /v1/devices/{device}/bot-conversations`](https://wavepost.dev/api#bots_conversations) |  |
| `POST /n8n/ignoreJid/{instanceName}` | [`PATCH /v1/devices/{device}/bots/{id}`](https://wavepost.dev/api#bots_update) | The field `except` of the bot |
| `POST /openai/creds/{instanceName}` | [`POST /v1/devices/{device}/bots`](https://wavepost.dev/api#bots_create)<br>[`PATCH /v1/devices/{device}/bots/{id}`](https://wavepost.dev/api#bots_update) | The key is kept in each bot |
| `GET /openai/creds/{instanceName}` | [`GET /v1/devices/{device}/bots`](https://wavepost.dev/api#bots_list) | The key is kept in each bot |
| `DELETE /openai/creds/{openaiCredsId}/{instanceName}` | [`PATCH /v1/devices/{device}/bots/{id}`](https://wavepost.dev/api#bots_update)<br>[`DELETE /v1/devices/{device}/bots/{id}`](https://wavepost.dev/api#bots_delete) | The key is kept in each bot |
| `POST /openai/create/{instanceName}` | [`POST /v1/devices/{device}/bots`](https://wavepost.dev/api#bots_create) |  |
| `GET /openai/find/{instanceName}` | [`GET /v1/devices/{device}/bots`](https://wavepost.dev/api#bots_list) |  |
| `GET /openai/fetch/{openaiBotId}/{instanceName}` | [`GET /v1/devices/{device}/bots/{id}`](https://wavepost.dev/api#bots_get) |  |
| `PUT /openai/update/{openaiBotId}/{instanceName}` | [`PATCH /v1/devices/{device}/bots/{id}`](https://wavepost.dev/api#bots_update) |  |
| `DELETE /openai/delete/{openaiBotId}/{instanceName}` | [`DELETE /v1/devices/{device}/bots/{id}`](https://wavepost.dev/api#bots_delete) |  |
| `POST /openai/settings/{instanceName}` | [`PATCH /v1/devices/{device}/bots/{id}`](https://wavepost.dev/api#bots_update) | Set in each bot. There are no shared defaults |
| `GET /openai/fetchSettings/{instanceName}` | [`GET /v1/devices/{device}/bots/{id}`](https://wavepost.dev/api#bots_get) | Set in each bot. There are no shared defaults |
| `POST /openai/changeStatus/{instanceName}` | [`POST /v1/devices/{device}/bot-conversations/{chat}/pause`](https://wavepost.dev/api#bots_pause)<br>[`POST /v1/devices/{device}/bot-conversations/{chat}/resume`](https://wavepost.dev/api#bots_resume)<br>[`DELETE /v1/devices/{device}/bot-conversations/{chat}`](https://wavepost.dev/api#bots_end) |  |
| `GET /openai/fetchSessions/{openaiBotId}/{instanceName}` | [`GET /v1/devices/{device}/bot-conversations`](https://wavepost.dev/api#bots_conversations) |  |
| `POST /openai/ignoreJid/{instanceName}` | [`PATCH /v1/devices/{device}/bots/{id}`](https://wavepost.dev/api#bots_update) | The field `except` of the bot |
| `GET /openai/getModels/{instanceName}` | [`POST /v1/devices/{device}/bots/models`](https://wavepost.dev/api#bots_models) |  |
| `POST /typebot/create/{instanceName}` | [`POST /v1/devices/{device}/bots`](https://wavepost.dev/api#bots_create) |  |
| `GET /typebot/find/{instanceName}` | [`GET /v1/devices/{device}/bots`](https://wavepost.dev/api#bots_list) |  |
| `GET /typebot/fetch/{typebotId}/{instanceName}` | [`GET /v1/devices/{device}/bots/{id}`](https://wavepost.dev/api#bots_get) |  |
| `PUT /typebot/update/{typebotId}/{instanceName}` | [`PATCH /v1/devices/{device}/bots/{id}`](https://wavepost.dev/api#bots_update) |  |
| `DELETE /typebot/delete/{typebotId}/{instanceName}` | [`DELETE /v1/devices/{device}/bots/{id}`](https://wavepost.dev/api#bots_delete) |  |
| `POST /typebot/settings/{instanceName}` | [`PATCH /v1/devices/{device}/bots/{id}`](https://wavepost.dev/api#bots_update) | Set in each bot. There are no shared defaults |
| `GET /typebot/fetchSettings/{instanceName}` | [`GET /v1/devices/{device}/bots/{id}`](https://wavepost.dev/api#bots_get) | Set in each bot. There are no shared defaults |
| `POST /typebot/start/{instanceName}` | [`POST /v1/devices/{device}/bots/{id}/start`](https://wavepost.dev/api#bots_start) |  |
| `POST /typebot/changeStatus/{instanceName}` | [`POST /v1/devices/{device}/bot-conversations/{chat}/pause`](https://wavepost.dev/api#bots_pause)<br>[`POST /v1/devices/{device}/bot-conversations/{chat}/resume`](https://wavepost.dev/api#bots_resume)<br>[`DELETE /v1/devices/{device}/bot-conversations/{chat}`](https://wavepost.dev/api#bots_end) |  |
| `GET /typebot/fetchSessions/{typebotId}/{instanceName}` | [`GET /v1/devices/{device}/bot-conversations`](https://wavepost.dev/api#bots_conversations) |  |
| `POST /typebot/ignoreJid/{instanceName}` | [`PATCH /v1/devices/{device}/bots/{id}`](https://wavepost.dev/api#bots_update) | The field `except` of the bot |

## Chatwoot

| Evolution API | WavePost |
| --- | --- |
| `POST /chatwoot/set/{instanceName}` | [`PATCH /v1/devices/{device}/chatwoot`](https://wavepost.dev/api#chatwoot_connect) |
| `GET /chatwoot/find/{instanceName}` | [`GET /v1/devices/{device}/chatwoot`](https://wavepost.dev/api#chatwoot_get) |
| `POST /chatwoot/webhook/{instanceName}` | `/chatwoot/webhook` |

## Server

| Evolution API | WavePost | Note |
| --- | --- | --- |
| `GET /` | Same address, or [`GET /v1/server`](https://wavepost.dev/api#server_info) |  |
| `GET /metrics` | `/metrics` |  |
| `POST /verify-creds` | [`GET /v1/server`](https://wavepost.dev/api#server_info) | Any call with the key says whether it is good |

## Whatsapp

| Evolution API | WavePost |
| --- | --- |
| `POST /baileys/sendNode/{instanceName}` | [`POST /v1/devices/{device}/whatsapp/node`](https://wavepost.dev/api#whatsapp_node) |

## Relay

| Evolution API | WavePost | Note |
| --- | --- | --- |
| `POST /webhook/evolution` | [`POST /v1/devices/{device}/relay/messages`](https://wavepost.dev/api#relay_receive) | Your program hands in messages of another channel. Each request is signed, and an id counts once |

## No counterpart in WavePost

WavePost has nothing like these routes. They belong to the way Evolution API is built.

| Evolution API | What it is |
| --- | --- |
| `GET /evohub/plan` | The plan of its own paid hub service |
| `GET /evohub/meta-app-options` | Part of a paid hub between Evolution and Meta. WavePost has no hub: `cloud.connect` puts a number on the API of Meta directly |
| `GET /evohub/channels` | Part of a paid hub between Evolution and Meta. WavePost has no hub: `cloud.connect` puts a number on the API of Meta directly |
| `GET /evohub/channels/{id}` | Part of a paid hub between Evolution and Meta. WavePost has no hub: `cloud.connect` puts a number on the API of Meta directly |
| `GET /evohub/available-channels` | Part of a paid hub between Evolution and Meta. WavePost has no hub: `cloud.connect` puts a number on the API of Meta directly |
| `POST /evohub/link-existing` | Part of a paid hub between Evolution and Meta. WavePost has no hub: `cloud.connect` puts a number on the API of Meta directly |
| `POST /evohub/provision` | Part of a paid hub between Evolution and Meta. WavePost has no hub: `cloud.connect` puts a number on the API of Meta directly |
| `GET /baileys/generateMessageID/{instanceName}` | A step inside its Baileys library, for its voice add-on |
| `POST /baileys/assertSessions/{instanceName}` | A step inside its Baileys library, for its voice add-on |
| `POST /baileys/createParticipantNodes/{instanceName}` | A step inside its Baileys library, for its voice add-on |
| `POST /baileys/generateMessageTag/{instanceName}` | A step inside its Baileys library, for its voice add-on |
| `POST /baileys/signalRepositoryDecryptMessage/{instanceName}` | A step inside its Baileys library, for its voice add-on |
| `POST /baileys/getAuthState/{instanceName}` | A step inside its Baileys library, for its voice add-on |
| `GET /license/status` | Activation of its own license |
| `GET /license/register` | Activation of its own license |
| `GET /license/activate` | Activation of its own license |
| `GET /assets/{file}` | Files of its own manager page |
| `GET /manager/{path}` | Files of its own manager page |
