<!-- Made by scripts/routes.mjs from docs/switch/routes. Change the table there and run the script. -->

# From Evolution API to Wigwag

[Evolution API](https://github.com/EvolutionAPI/evolution-api) has 209 routes. For 183 of them Wigwag has an operation, and for 8 another way, such as an address or a command. The other 18 have [no counterpart](#no-counterpart-in-wigwag).

Counted: every route in its router files, with the full path, in version 2.4.0, commit 43079e4 of 2026-12-18. The Wigwag side follows the main branch, so an operation can be newer than the last release.

Names of fields and the shape of an answer differ. Follow a link to see the fields. Where we know that a part is missing in Wigwag, the note says so.
Found a mistake? [Open an issue](https://github.com/blackshrub/wigwag/issues/new) with the route, or correct [the table](routes/evolution-api.tsv).

## Numbers

| Evolution API | Wigwag | Note |
| --- | --- | --- |
| `POST /instance/create` | [`POST /v1/devices`](https://wigwag.tesarg.com/api#devices_create) |  |
| `POST /instance/restart/{instanceName}` | [`POST /v1/devices/{device}/reconnect`](https://wigwag.tesarg.com/api#devices_reconnect) |  |
| `GET /instance/connect/{instanceName}` | [`GET /v1/devices/{device}/qr`](https://wigwag.tesarg.com/api#devices_qr)<br>[`POST /v1/devices/{device}/pair-code`](https://wigwag.tesarg.com/api#devices_pair_code)<br>[`POST /v1/devices/{device}/start`](https://wigwag.tesarg.com/api#devices_start) |  |
| `GET /instance/connectionState/{instanceName}` | [`GET /v1/devices/{device}`](https://wigwag.tesarg.com/api#devices_get) |  |
| `GET /instance/fetchInstances` | [`GET /v1/devices`](https://wigwag.tesarg.com/api#devices_list) |  |
| `DELETE /instance/logout/{instanceName}` | [`POST /v1/devices/{device}/logout`](https://wigwag.tesarg.com/api#devices_logout) |  |
| `DELETE /instance/delete/{instanceName}` | [`DELETE /v1/devices/{device}`](https://wigwag.tesarg.com/api#devices_delete) |  |
| `GET /label/syncLabels/{instanceName}` | [`POST /v1/devices/{device}/resync`](https://wigwag.tesarg.com/api#devices_resync) | Fetches labels, chats and settings from WhatsApp again |
| `POST /proxy/set/{instanceName}` | [`PUT /v1/devices/{device}/proxy`](https://wigwag.tesarg.com/api#devices_set_proxy) |  |
| `GET /proxy/find/{instanceName}` | [`GET /v1/devices/{device}/proxy`](https://wigwag.tesarg.com/api#devices_proxy) |  |
| `POST /settings/set/{instanceName}` | [`PATCH /v1/devices/{device}/settings`](https://wigwag.tesarg.com/api#devices_change_settings) |  |
| `GET /settings/find/{instanceName}` | [`GET /v1/devices/{device}/settings`](https://wigwag.tesarg.com/api#devices_settings) |  |

## Messages

| Evolution API | Wigwag | Note |
| --- | --- | --- |
| `POST /s3/getMedia/{instanceName}` | [`GET /v1/devices/{device}/messages/{id}/file`](https://wigwag.tesarg.com/api#messages_file) |  |
| `POST /s3/getMediaUrl/{instanceName}` | [`POST /v1/devices/{device}/messages/{id}/file-link`](https://wigwag.tesarg.com/api#messages_file_link) |  |
| `POST /chat/markMessageAsRead/{instanceName}` | [`POST /v1/devices/{device}/messages/{id}/read`](https://wigwag.tesarg.com/api#messages_read) |  |
| `POST /chat/markMessageAsPlayed/{instanceName}` | [`POST /v1/devices/{device}/messages/{id}/played`](https://wigwag.tesarg.com/api#messages_played) |  |
| `DELETE /chat/deleteMessageForEveryone/{instanceName}` | [`DELETE /v1/devices/{device}/messages/{id}`](https://wigwag.tesarg.com/api#messages_revoke) |  |
| `POST /chat/getBase64FromMediaMessage/{instanceName}` | [`GET /v1/devices/{device}/messages/{id}/file`](https://wigwag.tesarg.com/api#messages_file) |  |
| `POST /chat/updateMessage/{instanceName}` | [`PUT /v1/devices/{device}/messages/{id}`](https://wigwag.tesarg.com/api#messages_edit) |  |
| `POST /chat/findMessages/{instanceName}` | [`GET /v1/devices/{device}/messages`](https://wigwag.tesarg.com/api#messages_list)<br>[`GET /v1/devices/{device}/contacts`](https://wigwag.tesarg.com/api#contacts_list) |  |
| `POST /chat/findStatusMessage/{instanceName}` | [`GET /v1/devices/{device}/messages/{id}/receipts`](https://wigwag.tesarg.com/api#messages_receipts)<br>[`GET /v1/devices/{device}/messages/{id}`](https://wigwag.tesarg.com/api#messages_get) |  |
| `POST /chat/getPollVote/{instanceName}` | [`GET /v1/devices/{device}/messages/{id}/votes`](https://wigwag.tesarg.com/api#messages_votes) |  |
| `POST /group/sendInvite/{instanceName}` | [`POST /v1/devices/{device}/messages/group-invite`](https://wigwag.tesarg.com/api#messages_send_group_invite) |  |
| `POST /message/sendTemplate/{instanceName}` | [`POST /v1/devices/{device}/messages/template`](https://wigwag.tesarg.com/api#messages_send_template) |  |
| `POST /message/sendText/{instanceName}` | [`POST /v1/devices/{device}/messages/text`](https://wigwag.tesarg.com/api#messages_send_text) |  |
| `POST /message/sendMedia/{instanceName}` | [`POST /v1/devices/{device}/messages/image`](https://wigwag.tesarg.com/api#messages_send_image)<br>[`POST /v1/devices/{device}/messages/video`](https://wigwag.tesarg.com/api#messages_send_video)<br>[`POST /v1/devices/{device}/messages/document`](https://wigwag.tesarg.com/api#messages_send_document) |  |
| `POST /message/sendPtv/{instanceName}` | [`POST /v1/devices/{device}/messages/video-note`](https://wigwag.tesarg.com/api#messages_send_video_note) |  |
| `POST /message/sendWhatsAppAudio/{instanceName}` | [`POST /v1/devices/{device}/messages/voice`](https://wigwag.tesarg.com/api#messages_send_voice)<br>[`POST /v1/devices/{device}/messages/audio`](https://wigwag.tesarg.com/api#messages_send_audio) |  |
| `POST /message/sendSticker/{instanceName}` | [`POST /v1/devices/{device}/messages/sticker`](https://wigwag.tesarg.com/api#messages_send_sticker) |  |
| `POST /message/sendLocation/{instanceName}` | [`POST /v1/devices/{device}/messages/location`](https://wigwag.tesarg.com/api#messages_send_location) |  |
| `POST /message/sendContact/{instanceName}` | [`POST /v1/devices/{device}/messages/contacts`](https://wigwag.tesarg.com/api#messages_send_contacts) |  |
| `POST /message/sendReaction/{instanceName}` | [`PUT /v1/devices/{device}/messages/{id}/reaction`](https://wigwag.tesarg.com/api#messages_react)<br>[`DELETE /v1/devices/{device}/messages/{id}/reaction`](https://wigwag.tesarg.com/api#messages_unreact) |  |
| `POST /message/sendPollVote/{instanceName}` | [`PUT /v1/devices/{device}/messages/{id}/vote`](https://wigwag.tesarg.com/api#messages_vote) |  |
| `POST /message/sendEventResponse/{instanceName}` | [`PUT /v1/devices/{device}/messages/{id}/answer`](https://wigwag.tesarg.com/api#messages_answer_event) | The field `guests` |
| `POST /message/sendPoll/{instanceName}` | [`POST /v1/devices/{device}/messages/poll`](https://wigwag.tesarg.com/api#messages_send_poll) |  |
| `POST /message/sendProduct/{instanceName}` | [`POST /v1/devices/{device}/messages/product`](https://wigwag.tesarg.com/api#messages_send_product) |  |
| `POST /message/sendList/{instanceName}` | [`POST /v1/devices/{device}/messages/list`](https://wigwag.tesarg.com/api#messages_send_list) |  |
| `POST /message/sendButtons/{instanceName}` | [`POST /v1/devices/{device}/messages/buttons`](https://wigwag.tesarg.com/api#messages_send_buttons) | A button of the kind `pix` |
| `POST /message/sendCarousel/{instanceName}` | [`POST /v1/devices/{device}/messages/carousel`](https://wigwag.tesarg.com/api#messages_send_carousel) |  |

## Chats

| Evolution API | Wigwag |
| --- | --- |
| `POST /chat/archiveChat/{instanceName}` | [`POST /v1/devices/{device}/chats/{chat}/archive`](https://wigwag.tesarg.com/api#chats_archive)<br>[`DELETE /v1/devices/{device}/chats/{chat}/archive`](https://wigwag.tesarg.com/api#chats_unarchive) |
| `POST /chat/markChatUnread/{instanceName}` | [`POST /v1/devices/{device}/chats/{chat}/unread`](https://wigwag.tesarg.com/api#chats_unread) |
| `POST /chat/sendPresence/{instanceName}` | [`POST /v1/devices/{device}/chats/{chat}/typing`](https://wigwag.tesarg.com/api#chats_typing) |
| `POST /chat/findChats/{instanceName}` | [`GET /v1/devices/{device}/chats`](https://wigwag.tesarg.com/api#chats_list) |
| `GET /chat/findChatByRemoteJid/{instanceName}` | [`GET /v1/devices/{device}/chats/{chat}`](https://wigwag.tesarg.com/api#chats_get) |

## Contacts

| Evolution API | Wigwag |
| --- | --- |
| `POST /baileys/onWhatsapp/{instanceName}` | [`POST /v1/devices/{device}/contacts/check`](https://wigwag.tesarg.com/api#contacts_check) |
| `POST /baileys/profilePictureUrl/{instanceName}` | [`GET /v1/devices/{device}/contacts/{contact}/picture`](https://wigwag.tesarg.com/api#contacts_picture) |
| `POST /baileys/getUSyncDevices/{instanceName}` | [`GET /v1/devices/{device}/contacts/{contact}/info`](https://wigwag.tesarg.com/api#contacts_info) |
| `POST /chat/whatsappNumbers/{instanceName}` | [`POST /v1/devices/{device}/contacts/check`](https://wigwag.tesarg.com/api#contacts_check) |
| `POST /chat/fetchProfilePictureUrl/{instanceName}` | [`GET /v1/devices/{device}/contacts/{contact}/picture`](https://wigwag.tesarg.com/api#contacts_picture) |
| `POST /chat/updateBlockStatus/{instanceName}` | [`POST /v1/devices/{device}/contacts/{contact}/block`](https://wigwag.tesarg.com/api#contacts_block)<br>[`DELETE /v1/devices/{device}/contacts/{contact}/block`](https://wigwag.tesarg.com/api#contacts_unblock) |
| `POST /chat/findContacts/{instanceName}` | [`GET /v1/devices/{device}/contacts`](https://wigwag.tesarg.com/api#contacts_list) |
| `POST /chat/fetchProfile/{instanceName}` | [`GET /v1/devices/{device}/contacts/{contact}/info`](https://wigwag.tesarg.com/api#contacts_info)<br>[`GET /v1/devices/{device}/contacts/{contact}/picture`](https://wigwag.tesarg.com/api#contacts_picture) |
| `POST /chat/fetchLid/{instanceName}` | [`POST /v1/devices/{device}/contacts/check`](https://wigwag.tesarg.com/api#contacts_check) |
| `POST /chat/updateContact/{instanceName}` | [`PUT /v1/devices/{device}/contacts/{contact}`](https://wigwag.tesarg.com/api#contacts_save) |

## Groups

| Evolution API | Wigwag |
| --- | --- |
| `POST /group/create/{instanceName}` | [`POST /v1/devices/{device}/groups`](https://wigwag.tesarg.com/api#groups_create) |
| `POST /group/updateGroupSubject/{instanceName}` | [`PUT /v1/devices/{device}/groups/{group}/name`](https://wigwag.tesarg.com/api#groups_rename) |
| `POST /group/updateGroupPicture/{instanceName}` | [`PUT /v1/devices/{device}/groups/{group}/picture`](https://wigwag.tesarg.com/api#groups_set_picture) |
| `POST /group/updateGroupDescription/{instanceName}` | [`PUT /v1/devices/{device}/groups/{group}/description`](https://wigwag.tesarg.com/api#groups_describe) |
| `GET /group/findGroupInfos/{instanceName}` | [`GET /v1/devices/{device}/groups/{group}`](https://wigwag.tesarg.com/api#groups_get) |
| `GET /group/fetchAllGroups/{instanceName}` | [`GET /v1/devices/{device}/groups`](https://wigwag.tesarg.com/api#groups_list) |
| `GET /group/participants/{instanceName}` | [`GET /v1/devices/{device}/groups/{group}`](https://wigwag.tesarg.com/api#groups_get) |
| `GET /group/inviteCode/{instanceName}` | [`GET /v1/devices/{device}/groups/{group}/invite`](https://wigwag.tesarg.com/api#groups_invite) |
| `GET /group/inviteInfo/{instanceName}` | [`GET /v1/devices/{device}/groups/preview`](https://wigwag.tesarg.com/api#groups_preview) |
| `GET /group/acceptInviteCode/{instanceName}` | [`POST /v1/devices/{device}/groups/join`](https://wigwag.tesarg.com/api#groups_join) |
| `POST /group/revokeInviteCode/{instanceName}` | [`POST /v1/devices/{device}/groups/{group}/invite/reset`](https://wigwag.tesarg.com/api#groups_reset_invite) |
| `POST /group/updateParticipant/{instanceName}` | [`POST /v1/devices/{device}/groups/{group}/participants`](https://wigwag.tesarg.com/api#groups_add)<br>[`POST /v1/devices/{device}/groups/{group}/participants/remove`](https://wigwag.tesarg.com/api#groups_remove)<br>[`POST /v1/devices/{device}/groups/{group}/participants/promote`](https://wigwag.tesarg.com/api#groups_promote)<br>[`POST /v1/devices/{device}/groups/{group}/participants/demote`](https://wigwag.tesarg.com/api#groups_demote) |
| `POST /group/updateSetting/{instanceName}` | [`PATCH /v1/devices/{device}/groups/{group}/settings`](https://wigwag.tesarg.com/api#groups_settings) |
| `POST /group/updateMemberAddMode/{instanceName}` | [`PATCH /v1/devices/{device}/groups/{group}/settings`](https://wigwag.tesarg.com/api#groups_settings) |
| `POST /group/toggleEphemeral/{instanceName}` | [`PATCH /v1/devices/{device}/groups/{group}/settings`](https://wigwag.tesarg.com/api#groups_settings) |
| `DELETE /group/leaveGroup/{instanceName}` | [`POST /v1/devices/{device}/groups/{group}/leave`](https://wigwag.tesarg.com/api#groups_leave) |

## Channels

| Evolution API | Wigwag |
| --- | --- |
| `POST /chat/findChannels/{instanceName}` | [`GET /v1/devices/{device}/channels`](https://wigwag.tesarg.com/api#channels_list) |

## Status

| Evolution API | Wigwag |
| --- | --- |
| `POST /message/sendStatus/{instanceName}` | [`POST /v1/devices/{device}/status/text`](https://wigwag.tesarg.com/api#status_post_text)<br>[`POST /v1/devices/{device}/status/image`](https://wigwag.tesarg.com/api#status_post_image)<br>[`POST /v1/devices/{device}/status/video`](https://wigwag.tesarg.com/api#status_post_video)<br>[`POST /v1/devices/{device}/status/voice`](https://wigwag.tesarg.com/api#status_post_voice) |

## Calls

| Evolution API | Wigwag |
| --- | --- |
| `POST /call/offer/{instanceName}` | [`POST /v1/devices/{device}/calls`](https://wigwag.tesarg.com/api#calls_start) |

## Labels

| Evolution API | Wigwag |
| --- | --- |
| `GET /label/findLabels/{instanceName}` | [`GET /v1/devices/{device}/labels`](https://wigwag.tesarg.com/api#labels_list) |
| `POST /label/handleLabel/{instanceName}` | [`POST /v1/devices/{device}/labels/{label}/chats/{chat}`](https://wigwag.tesarg.com/api#labels_add)<br>[`DELETE /v1/devices/{device}/labels/{label}/chats/{chat}`](https://wigwag.tesarg.com/api#labels_take) |

## Profile

| Evolution API | Wigwag |
| --- | --- |
| `POST /chat/updateProfileName/{instanceName}` | [`PUT /v1/devices/{device}/profile/name`](https://wigwag.tesarg.com/api#profile_set_name) |
| `POST /chat/updateProfileStatus/{instanceName}` | [`PUT /v1/devices/{device}/profile/about`](https://wigwag.tesarg.com/api#profile_set_about) |
| `POST /chat/updateProfilePicture/{instanceName}` | [`PUT /v1/devices/{device}/profile/picture`](https://wigwag.tesarg.com/api#profile_set_picture) |
| `DELETE /chat/removeProfilePicture/{instanceName}` | [`DELETE /v1/devices/{device}/profile/picture`](https://wigwag.tesarg.com/api#profile_remove_picture) |
| `POST /instance/setPresence/{instanceName}` | [`PUT /v1/devices/{device}/profile/presence`](https://wigwag.tesarg.com/api#profile_presence) |

## Privacy

| Evolution API | Wigwag |
| --- | --- |
| `GET /chat/fetchPrivacySettings/{instanceName}` | [`GET /v1/devices/{device}/privacy`](https://wigwag.tesarg.com/api#privacy_get) |
| `POST /chat/updatePrivacySettings/{instanceName}` | [`PUT /v1/devices/{device}/privacy/{setting}`](https://wigwag.tesarg.com/api#privacy_change) |

## Business and catalog

| Evolution API | Wigwag |
| --- | --- |
| `POST /business/getCatalog/{instanceName}` | [`GET /v1/devices/{device}/business/{business}/products`](https://wigwag.tesarg.com/api#business_products) |
| `POST /business/getCollections/{instanceName}` | [`GET /v1/devices/{device}/business/{business}/collections`](https://wigwag.tesarg.com/api#business_collections) |
| `POST /chat/fetchBusinessProfile/{instanceName}` | [`GET /v1/devices/{device}/business/{business}`](https://wigwag.tesarg.com/api#business_get) |

## Official Cloud API

| Evolution API | Wigwag | Note |
| --- | --- | --- |
| `POST /evohub/channels/{id}/meta-connect` | [`PUT /v1/devices/{device}/cloud`](https://wigwag.tesarg.com/api#cloud_connect) | Directly with Meta, without the hub |
| `GET /webhook/evohub` | `/cloud/webhook` | The hub is a paid service between Evolution and Meta. Wigwag connects a number to Meta directly, with `cloud.connect` |
| `POST /webhook/evohub` | `/cloud/webhook` | The hub is a paid service between Evolution and Meta. Wigwag connects a number to Meta directly, with `cloud.connect` |
| `GET /webhook/meta` | `/cloud/webhook` | One address for every official number, with the signature checked |
| `POST /webhook/meta` | `/cloud/webhook` | One address for every official number, with the signature checked |
| `POST /template/create/{instanceName}` | [`POST /v1/devices/{device}/cloud/templates`](https://wigwag.tesarg.com/api#cloud_create_template) |  |
| `POST /template/edit/{instanceName}` | [`PATCH /v1/devices/{device}/cloud/templates/{template}`](https://wigwag.tesarg.com/api#cloud_change_template) |  |
| `DELETE /template/delete/{instanceName}` | [`DELETE /v1/devices/{device}/cloud/templates`](https://wigwag.tesarg.com/api#cloud_delete_template) |  |
| `GET /template/find/{instanceName}` | [`GET /v1/devices/{device}/cloud/templates`](https://wigwag.tesarg.com/api#cloud_templates) |  |

## Webhooks

| Evolution API | Wigwag | Note |
| --- | --- | --- |
| `POST /kafka/set/{instanceName}` | [`POST /v1/webhooks`](https://wigwag.tesarg.com/api#webhooks_create) | A webhook with a `kafka://` address |
| `GET /kafka/find/{instanceName}` | [`GET /v1/webhooks`](https://wigwag.tesarg.com/api#webhooks_list) | A webhook with a `kafka://` address |
| `POST /nats/set/{instanceName}` | [`POST /v1/webhooks`](https://wigwag.tesarg.com/api#webhooks_create) | A webhook with a `nats://` address |
| `GET /nats/find/{instanceName}` | [`GET /v1/webhooks`](https://wigwag.tesarg.com/api#webhooks_list) | A webhook with a `nats://` address |
| `POST /pusher/set/{instanceName}` | [`POST /v1/webhooks`](https://wigwag.tesarg.com/api#webhooks_create) | A webhook with a `pusher://` address |
| `GET /pusher/find/{instanceName}` | [`GET /v1/webhooks`](https://wigwag.tesarg.com/api#webhooks_list) | A webhook with a `pusher://` address |
| `POST /rabbitmq/set/{instanceName}` | [`POST /v1/webhooks`](https://wigwag.tesarg.com/api#webhooks_create) | A webhook with an `amqp://` address |
| `GET /rabbitmq/find/{instanceName}` | [`GET /v1/webhooks`](https://wigwag.tesarg.com/api#webhooks_list) | A webhook with an `amqp://` address |
| `POST /sqs/set/{instanceName}` | [`POST /v1/webhooks`](https://wigwag.tesarg.com/api#webhooks_create) | A webhook with an `sqs://` address |
| `GET /sqs/find/{instanceName}` | [`GET /v1/webhooks`](https://wigwag.tesarg.com/api#webhooks_list) | A webhook with an `sqs://` address |
| `POST /webhook/set/{instanceName}` | [`POST /v1/webhooks`](https://wigwag.tesarg.com/api#webhooks_create) |  |
| `GET /webhook/find/{instanceName}` | [`GET /v1/webhooks`](https://wigwag.tesarg.com/api#webhooks_list) |  |

## Live events

| Evolution API | Wigwag | Note |
| --- | --- | --- |
| `POST /websocket/set/{instanceName}` | `/v1/events` | The live stream is always on. The key decides which numbers it shows |
| `GET /websocket/find/{instanceName}` | `/v1/events` | The live stream is always on. The key decides which numbers it shows |

## Bots

| Evolution API | Wigwag | Note |
| --- | --- | --- |
| `POST /dify/create/{instanceName}` | [`POST /v1/devices/{device}/bots`](https://wigwag.tesarg.com/api#bots_create) |  |
| `GET /dify/find/{instanceName}` | [`GET /v1/devices/{device}/bots`](https://wigwag.tesarg.com/api#bots_list) |  |
| `GET /dify/fetch/{difyId}/{instanceName}` | [`GET /v1/devices/{device}/bots/{id}`](https://wigwag.tesarg.com/api#bots_get) |  |
| `PUT /dify/update/{difyId}/{instanceName}` | [`PATCH /v1/devices/{device}/bots/{id}`](https://wigwag.tesarg.com/api#bots_update) |  |
| `DELETE /dify/delete/{difyId}/{instanceName}` | [`DELETE /v1/devices/{device}/bots/{id}`](https://wigwag.tesarg.com/api#bots_delete) |  |
| `POST /dify/settings/{instanceName}` | [`PATCH /v1/devices/{device}/bots/{id}`](https://wigwag.tesarg.com/api#bots_update) | Set in each bot. There are no shared defaults |
| `GET /dify/fetchSettings/{instanceName}` | [`GET /v1/devices/{device}/bots/{id}`](https://wigwag.tesarg.com/api#bots_get) | Set in each bot. There are no shared defaults |
| `POST /dify/changeStatus/{instanceName}` | [`POST /v1/devices/{device}/bot-conversations/{chat}/pause`](https://wigwag.tesarg.com/api#bots_pause)<br>[`POST /v1/devices/{device}/bot-conversations/{chat}/resume`](https://wigwag.tesarg.com/api#bots_resume)<br>[`DELETE /v1/devices/{device}/bot-conversations/{chat}`](https://wigwag.tesarg.com/api#bots_end) |  |
| `GET /dify/fetchSessions/{difyId}/{instanceName}` | [`GET /v1/devices/{device}/bot-conversations`](https://wigwag.tesarg.com/api#bots_conversations) |  |
| `POST /dify/ignoreJid/{instanceName}` | [`PATCH /v1/devices/{device}/bots/{id}`](https://wigwag.tesarg.com/api#bots_update) | The field `except` of the bot |
| `POST /evoai/create/{instanceName}` | [`POST /v1/devices/{device}/bots`](https://wigwag.tesarg.com/api#bots_create) |  |
| `GET /evoai/find/{instanceName}` | [`GET /v1/devices/{device}/bots`](https://wigwag.tesarg.com/api#bots_list) |  |
| `GET /evoai/fetch/{evoaiId}/{instanceName}` | [`GET /v1/devices/{device}/bots/{id}`](https://wigwag.tesarg.com/api#bots_get) | Evo AI speaks A2A, the service `a2a` of a bot |
| `PUT /evoai/update/{evoaiId}/{instanceName}` | [`PATCH /v1/devices/{device}/bots/{id}`](https://wigwag.tesarg.com/api#bots_update) | Evo AI speaks A2A, the service `a2a` of a bot |
| `DELETE /evoai/delete/{evoaiId}/{instanceName}` | [`DELETE /v1/devices/{device}/bots/{id}`](https://wigwag.tesarg.com/api#bots_delete) | Evo AI speaks A2A, the service `a2a` of a bot |
| `POST /evoai/settings/{instanceName}` | [`PATCH /v1/devices/{device}/bots/{id}`](https://wigwag.tesarg.com/api#bots_update) | Set in each bot. There are no shared defaults |
| `GET /evoai/fetchSettings/{instanceName}` | [`GET /v1/devices/{device}/bots/{id}`](https://wigwag.tesarg.com/api#bots_get) | Set in each bot. There are no shared defaults |
| `POST /evoai/changeStatus/{instanceName}` | [`POST /v1/devices/{device}/bot-conversations/{chat}/pause`](https://wigwag.tesarg.com/api#bots_pause)<br>[`POST /v1/devices/{device}/bot-conversations/{chat}/resume`](https://wigwag.tesarg.com/api#bots_resume)<br>[`DELETE /v1/devices/{device}/bot-conversations/{chat}`](https://wigwag.tesarg.com/api#bots_end) |  |
| `GET /evoai/fetchSessions/{evoaiId}/{instanceName}` | [`GET /v1/devices/{device}/bot-conversations`](https://wigwag.tesarg.com/api#bots_conversations) | Evo AI speaks A2A, the service `a2a` of a bot |
| `POST /evoai/ignoreJid/{instanceName}` | [`PATCH /v1/devices/{device}/bots/{id}`](https://wigwag.tesarg.com/api#bots_update) | The field `except` of the bot |
| `POST /evolutionBot/create/{instanceName}` | [`POST /v1/devices/{device}/bots`](https://wigwag.tesarg.com/api#bots_create) |  |
| `GET /evolutionBot/find/{instanceName}` | [`GET /v1/devices/{device}/bots`](https://wigwag.tesarg.com/api#bots_list) |  |
| `GET /evolutionBot/fetch/{evolutionBotId}/{instanceName}` | [`GET /v1/devices/{device}/bots/{id}`](https://wigwag.tesarg.com/api#bots_get) |  |
| `PUT /evolutionBot/update/{evolutionBotId}/{instanceName}` | [`PATCH /v1/devices/{device}/bots/{id}`](https://wigwag.tesarg.com/api#bots_update) |  |
| `DELETE /evolutionBot/delete/{evolutionBotId}/{instanceName}` | [`DELETE /v1/devices/{device}/bots/{id}`](https://wigwag.tesarg.com/api#bots_delete) |  |
| `POST /evolutionBot/settings/{instanceName}` | [`PATCH /v1/devices/{device}/bots/{id}`](https://wigwag.tesarg.com/api#bots_update) | Set in each bot. There are no shared defaults |
| `GET /evolutionBot/fetchSettings/{instanceName}` | [`GET /v1/devices/{device}/bots/{id}`](https://wigwag.tesarg.com/api#bots_get) | Set in each bot. There are no shared defaults |
| `POST /evolutionBot/changeStatus/{instanceName}` | [`POST /v1/devices/{device}/bot-conversations/{chat}/pause`](https://wigwag.tesarg.com/api#bots_pause)<br>[`POST /v1/devices/{device}/bot-conversations/{chat}/resume`](https://wigwag.tesarg.com/api#bots_resume)<br>[`DELETE /v1/devices/{device}/bot-conversations/{chat}`](https://wigwag.tesarg.com/api#bots_end) |  |
| `GET /evolutionBot/fetchSessions/{evolutionBotId}/{instanceName}` | [`GET /v1/devices/{device}/bot-conversations`](https://wigwag.tesarg.com/api#bots_conversations) |  |
| `POST /evolutionBot/ignoreJid/{instanceName}` | [`PATCH /v1/devices/{device}/bots/{id}`](https://wigwag.tesarg.com/api#bots_update) | The field `except` of the bot |
| `POST /flowise/create/{instanceName}` | [`POST /v1/devices/{device}/bots`](https://wigwag.tesarg.com/api#bots_create) |  |
| `GET /flowise/find/{instanceName}` | [`GET /v1/devices/{device}/bots`](https://wigwag.tesarg.com/api#bots_list) |  |
| `GET /flowise/fetch/{flowiseId}/{instanceName}` | [`GET /v1/devices/{device}/bots/{id}`](https://wigwag.tesarg.com/api#bots_get) |  |
| `PUT /flowise/update/{flowiseId}/{instanceName}` | [`PATCH /v1/devices/{device}/bots/{id}`](https://wigwag.tesarg.com/api#bots_update) |  |
| `DELETE /flowise/delete/{flowiseId}/{instanceName}` | [`DELETE /v1/devices/{device}/bots/{id}`](https://wigwag.tesarg.com/api#bots_delete) |  |
| `POST /flowise/settings/{instanceName}` | [`PATCH /v1/devices/{device}/bots/{id}`](https://wigwag.tesarg.com/api#bots_update) | Set in each bot. There are no shared defaults |
| `GET /flowise/fetchSettings/{instanceName}` | [`GET /v1/devices/{device}/bots/{id}`](https://wigwag.tesarg.com/api#bots_get) | Set in each bot. There are no shared defaults |
| `POST /flowise/changeStatus/{instanceName}` | [`POST /v1/devices/{device}/bot-conversations/{chat}/pause`](https://wigwag.tesarg.com/api#bots_pause)<br>[`POST /v1/devices/{device}/bot-conversations/{chat}/resume`](https://wigwag.tesarg.com/api#bots_resume)<br>[`DELETE /v1/devices/{device}/bot-conversations/{chat}`](https://wigwag.tesarg.com/api#bots_end) |  |
| `GET /flowise/fetchSessions/{flowiseId}/{instanceName}` | [`GET /v1/devices/{device}/bot-conversations`](https://wigwag.tesarg.com/api#bots_conversations) |  |
| `POST /flowise/ignoreJid/{instanceName}` | [`PATCH /v1/devices/{device}/bots/{id}`](https://wigwag.tesarg.com/api#bots_update) | The field `except` of the bot |
| `POST /n8n/create/{instanceName}` | [`POST /v1/devices/{device}/bots`](https://wigwag.tesarg.com/api#bots_create) |  |
| `GET /n8n/find/{instanceName}` | [`GET /v1/devices/{device}/bots`](https://wigwag.tesarg.com/api#bots_list) |  |
| `GET /n8n/fetch/{n8nId}/{instanceName}` | [`GET /v1/devices/{device}/bots/{id}`](https://wigwag.tesarg.com/api#bots_get) |  |
| `PUT /n8n/update/{n8nId}/{instanceName}` | [`PATCH /v1/devices/{device}/bots/{id}`](https://wigwag.tesarg.com/api#bots_update) |  |
| `DELETE /n8n/delete/{n8nId}/{instanceName}` | [`DELETE /v1/devices/{device}/bots/{id}`](https://wigwag.tesarg.com/api#bots_delete) |  |
| `POST /n8n/settings/{instanceName}` | [`PATCH /v1/devices/{device}/bots/{id}`](https://wigwag.tesarg.com/api#bots_update) | Set in each bot. There are no shared defaults |
| `GET /n8n/fetchSettings/{instanceName}` | [`GET /v1/devices/{device}/bots/{id}`](https://wigwag.tesarg.com/api#bots_get) | Set in each bot. There are no shared defaults |
| `POST /n8n/changeStatus/{instanceName}` | [`POST /v1/devices/{device}/bot-conversations/{chat}/pause`](https://wigwag.tesarg.com/api#bots_pause)<br>[`POST /v1/devices/{device}/bot-conversations/{chat}/resume`](https://wigwag.tesarg.com/api#bots_resume)<br>[`DELETE /v1/devices/{device}/bot-conversations/{chat}`](https://wigwag.tesarg.com/api#bots_end) |  |
| `GET /n8n/fetchSessions/{n8nId}/{instanceName}` | [`GET /v1/devices/{device}/bot-conversations`](https://wigwag.tesarg.com/api#bots_conversations) |  |
| `POST /n8n/ignoreJid/{instanceName}` | [`PATCH /v1/devices/{device}/bots/{id}`](https://wigwag.tesarg.com/api#bots_update) | The field `except` of the bot |
| `POST /openai/creds/{instanceName}` | [`POST /v1/devices/{device}/bots`](https://wigwag.tesarg.com/api#bots_create)<br>[`PATCH /v1/devices/{device}/bots/{id}`](https://wigwag.tesarg.com/api#bots_update) | The key is kept in each bot |
| `GET /openai/creds/{instanceName}` | [`GET /v1/devices/{device}/bots`](https://wigwag.tesarg.com/api#bots_list) | The key is kept in each bot |
| `DELETE /openai/creds/{openaiCredsId}/{instanceName}` | [`PATCH /v1/devices/{device}/bots/{id}`](https://wigwag.tesarg.com/api#bots_update)<br>[`DELETE /v1/devices/{device}/bots/{id}`](https://wigwag.tesarg.com/api#bots_delete) | The key is kept in each bot |
| `POST /openai/create/{instanceName}` | [`POST /v1/devices/{device}/bots`](https://wigwag.tesarg.com/api#bots_create) |  |
| `GET /openai/find/{instanceName}` | [`GET /v1/devices/{device}/bots`](https://wigwag.tesarg.com/api#bots_list) |  |
| `GET /openai/fetch/{openaiBotId}/{instanceName}` | [`GET /v1/devices/{device}/bots/{id}`](https://wigwag.tesarg.com/api#bots_get) |  |
| `PUT /openai/update/{openaiBotId}/{instanceName}` | [`PATCH /v1/devices/{device}/bots/{id}`](https://wigwag.tesarg.com/api#bots_update) |  |
| `DELETE /openai/delete/{openaiBotId}/{instanceName}` | [`DELETE /v1/devices/{device}/bots/{id}`](https://wigwag.tesarg.com/api#bots_delete) |  |
| `POST /openai/settings/{instanceName}` | [`PATCH /v1/devices/{device}/bots/{id}`](https://wigwag.tesarg.com/api#bots_update) | Set in each bot. There are no shared defaults |
| `GET /openai/fetchSettings/{instanceName}` | [`GET /v1/devices/{device}/bots/{id}`](https://wigwag.tesarg.com/api#bots_get) | Set in each bot. There are no shared defaults |
| `POST /openai/changeStatus/{instanceName}` | [`POST /v1/devices/{device}/bot-conversations/{chat}/pause`](https://wigwag.tesarg.com/api#bots_pause)<br>[`POST /v1/devices/{device}/bot-conversations/{chat}/resume`](https://wigwag.tesarg.com/api#bots_resume)<br>[`DELETE /v1/devices/{device}/bot-conversations/{chat}`](https://wigwag.tesarg.com/api#bots_end) |  |
| `GET /openai/fetchSessions/{openaiBotId}/{instanceName}` | [`GET /v1/devices/{device}/bot-conversations`](https://wigwag.tesarg.com/api#bots_conversations) |  |
| `POST /openai/ignoreJid/{instanceName}` | [`PATCH /v1/devices/{device}/bots/{id}`](https://wigwag.tesarg.com/api#bots_update) | The field `except` of the bot |
| `GET /openai/getModels/{instanceName}` | [`POST /v1/devices/{device}/bots/models`](https://wigwag.tesarg.com/api#bots_models) |  |
| `POST /typebot/create/{instanceName}` | [`POST /v1/devices/{device}/bots`](https://wigwag.tesarg.com/api#bots_create) |  |
| `GET /typebot/find/{instanceName}` | [`GET /v1/devices/{device}/bots`](https://wigwag.tesarg.com/api#bots_list) |  |
| `GET /typebot/fetch/{typebotId}/{instanceName}` | [`GET /v1/devices/{device}/bots/{id}`](https://wigwag.tesarg.com/api#bots_get) |  |
| `PUT /typebot/update/{typebotId}/{instanceName}` | [`PATCH /v1/devices/{device}/bots/{id}`](https://wigwag.tesarg.com/api#bots_update) |  |
| `DELETE /typebot/delete/{typebotId}/{instanceName}` | [`DELETE /v1/devices/{device}/bots/{id}`](https://wigwag.tesarg.com/api#bots_delete) |  |
| `POST /typebot/settings/{instanceName}` | [`PATCH /v1/devices/{device}/bots/{id}`](https://wigwag.tesarg.com/api#bots_update) | Set in each bot. There are no shared defaults |
| `GET /typebot/fetchSettings/{instanceName}` | [`GET /v1/devices/{device}/bots/{id}`](https://wigwag.tesarg.com/api#bots_get) | Set in each bot. There are no shared defaults |
| `POST /typebot/start/{instanceName}` | [`POST /v1/devices/{device}/bots/{id}/start`](https://wigwag.tesarg.com/api#bots_start) |  |
| `POST /typebot/changeStatus/{instanceName}` | [`POST /v1/devices/{device}/bot-conversations/{chat}/pause`](https://wigwag.tesarg.com/api#bots_pause)<br>[`POST /v1/devices/{device}/bot-conversations/{chat}/resume`](https://wigwag.tesarg.com/api#bots_resume)<br>[`DELETE /v1/devices/{device}/bot-conversations/{chat}`](https://wigwag.tesarg.com/api#bots_end) |  |
| `GET /typebot/fetchSessions/{typebotId}/{instanceName}` | [`GET /v1/devices/{device}/bot-conversations`](https://wigwag.tesarg.com/api#bots_conversations) |  |
| `POST /typebot/ignoreJid/{instanceName}` | [`PATCH /v1/devices/{device}/bots/{id}`](https://wigwag.tesarg.com/api#bots_update) | The field `except` of the bot |

## Chatwoot

| Evolution API | Wigwag |
| --- | --- |
| `POST /chatwoot/set/{instanceName}` | [`PATCH /v1/devices/{device}/chatwoot`](https://wigwag.tesarg.com/api#chatwoot_connect) |
| `GET /chatwoot/find/{instanceName}` | [`GET /v1/devices/{device}/chatwoot`](https://wigwag.tesarg.com/api#chatwoot_get) |
| `POST /chatwoot/webhook/{instanceName}` | `/chatwoot/webhook` |

## Server

| Evolution API | Wigwag | Note |
| --- | --- | --- |
| `GET /` | [`GET /v1/server`](https://wigwag.tesarg.com/api#server_info) |  |
| `GET /metrics` | `/metrics` |  |
| `POST /verify-creds` | [`GET /v1/server`](https://wigwag.tesarg.com/api#server_info) | Any call with the key says whether it is good |

## Whatsapp

| Evolution API | Wigwag |
| --- | --- |
| `POST /baileys/sendNode/{instanceName}` | [`POST /v1/devices/{device}/whatsapp/node`](https://wigwag.tesarg.com/api#whatsapp_node) |

## Relay

| Evolution API | Wigwag | Note |
| --- | --- | --- |
| `POST /webhook/evolution` | [`POST /v1/devices/{device}/relay/messages`](https://wigwag.tesarg.com/api#relay_receive) | Your program hands in messages of another channel. Each request is signed, and an id counts once |

## No counterpart in Wigwag

Wigwag has nothing like these routes. They belong to the way Evolution API is built.

| Evolution API | What it is |
| --- | --- |
| `GET /evohub/plan` | The plan of its own paid hub service |
| `GET /evohub/meta-app-options` | Part of a paid hub between Evolution and Meta. Wigwag has no hub: `cloud.connect` puts a number on the API of Meta directly |
| `GET /evohub/channels` | Part of a paid hub between Evolution and Meta. Wigwag has no hub: `cloud.connect` puts a number on the API of Meta directly |
| `GET /evohub/channels/{id}` | Part of a paid hub between Evolution and Meta. Wigwag has no hub: `cloud.connect` puts a number on the API of Meta directly |
| `GET /evohub/available-channels` | Part of a paid hub between Evolution and Meta. Wigwag has no hub: `cloud.connect` puts a number on the API of Meta directly |
| `POST /evohub/link-existing` | Part of a paid hub between Evolution and Meta. Wigwag has no hub: `cloud.connect` puts a number on the API of Meta directly |
| `POST /evohub/provision` | Part of a paid hub between Evolution and Meta. Wigwag has no hub: `cloud.connect` puts a number on the API of Meta directly |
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
