-- The tables of Evolution API 2.3.8 that WavePost reads, with one made-up number that is linked and two that are not.
CREATE TABLE "Instance" (id, name, connectionStatus, ownerJid, profileName, integration, number, token, createdAt);
CREATE TABLE "Session" (id, sessionId, creds, createdAt);
CREATE TABLE "Webhook" (id, url, headers, enabled, events, webhookByEvents, webhookBase64, instanceId);
CREATE TABLE "Proxy" (id, enabled, host, port, protocol, username, password, instanceId);
CREATE TABLE "Setting" (id, rejectCall, groupsIgnore, alwaysOnline, readMessages, readStatus, instanceId);
CREATE TABLE "Chatwoot" (id, enabled, accountId, token, url, nameInbox, instanceId);
CREATE TABLE "Chat" (id, remoteJid, name, unreadMessages, createdAt, updatedAt, instanceId);
CREATE TABLE "Contact" (id, remoteJid, pushName, createdAt, instanceId);
CREATE TABLE "_prisma_migrations" (migration_name);
INSERT INTO "_prisma_migrations" VALUES ('20240609181238_init'), ('20251122003044_add_chat_instance_remotejid_unique');
INSERT INTO "Instance" VALUES
  ('0b8f3c1e-5d2a-4c7e-9a41-6f2d8e7b1c90', 'harbour', 'open', '447700900001@s.whatsapp.net', 'Harbour Kitchen', 'WHATSAPP-BAILEYS', NULL, 'B6D711FCDE4D4FD5936544120E713976', '2026-12-28 04:00:00'),
  ('i2', 'cloud', 'open', NULL, NULL, 'WHATSAPP-BUSINESS', '447700900008', 'cloud-token', '2026-12-28 04:01:00'),
  ('i3', 'empty', 'close', NULL, NULL, 'WHATSAPP-BAILEYS', NULL, 'empty-token', '2026-12-28 04:02:00');
INSERT INTO "Webhook" VALUES ('w1', 'https://shop.example.com/evolution', '{"authorization": "Bearer shop", "jwt_key": "secret"}', 1,
  '["MESSAGES_UPSERT", "CONNECTION_UPDATE", "GROUPS_UPSERT", "GROUP_UPDATE", "PRESENCE_UPDATE"]', 0, 1, '0b8f3c1e-5d2a-4c7e-9a41-6f2d8e7b1c90');
INSERT INTO "Proxy" VALUES ('p1', 1, 'proxy.example.com', '1080', 'socks5', 'shop', 'p@ss', '0b8f3c1e-5d2a-4c7e-9a41-6f2d8e7b1c90');
INSERT INTO "Setting" VALUES ('t1', 1, 0, 0, 0, 0, '0b8f3c1e-5d2a-4c7e-9a41-6f2d8e7b1c90');
INSERT INTO "Chatwoot" VALUES ('c1', 1, '1', 'chatwoot-token', 'https://chat.example.com', 'WhatsApp', '0b8f3c1e-5d2a-4c7e-9a41-6f2d8e7b1c90');
INSERT INTO "Chat" VALUES
  ('h1', '447700900002@s.whatsapp.net', 'Ana', 3, '2026-12-28 04:10:00', '2026-12-28 04:20:00', '0b8f3c1e-5d2a-4c7e-9a41-6f2d8e7b1c90'),
  ('h2', '120363000000000001@g.us', NULL, 0, '2026-12-28 04:11:00', '2026-12-28 04:21:00', '0b8f3c1e-5d2a-4c7e-9a41-6f2d8e7b1c90');
INSERT INTO "Contact" VALUES
  ('n1', '447700900002@s.whatsapp.net', 'Ana', '2026-12-28 04:10:00', '0b8f3c1e-5d2a-4c7e-9a41-6f2d8e7b1c90'),
  ('n2', '120363000000000001@g.us', 'Harbour team', '2026-12-28 04:11:00', '0b8f3c1e-5d2a-4c7e-9a41-6f2d8e7b1c90');
