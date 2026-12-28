-- Made by Evolution API 2.3.8 in an empty PostgreSQL 17 (pg_dump --inserts), only the tables WavePost reads.
CREATE SCHEMA evolution_api;
CREATE TYPE evolution_api."DeviceMessage" AS ENUM (
    'ios',
    'android',
    'web',
    'unknown',
    'desktop'
);
CREATE TYPE evolution_api."DifyBotType" AS ENUM (
    'chatBot',
    'textGenerator',
    'agent',
    'workflow'
);
CREATE TYPE evolution_api."InstanceConnectionStatus" AS ENUM (
    'open',
    'close',
    'connecting'
);
CREATE TYPE evolution_api."OpenaiBotType" AS ENUM (
    'assistant',
    'chatCompletion'
);
CREATE TYPE evolution_api."SessionStatus" AS ENUM (
    'opened',
    'closed',
    'paused'
);
CREATE TYPE evolution_api."TriggerOperator" AS ENUM (
    'contains',
    'equals',
    'startsWith',
    'endsWith',
    'regex'
);
CREATE TYPE evolution_api."TriggerType" AS ENUM (
    'all',
    'keyword',
    'none',
    'advanced'
);
CREATE TABLE evolution_api."Instance" (
    id text NOT NULL,
    name character varying(255) NOT NULL,
    "connectionStatus" evolution_api."InstanceConnectionStatus" DEFAULT 'open'::evolution_api."InstanceConnectionStatus" NOT NULL,
    "ownerJid" character varying(100),
    "profilePicUrl" character varying(500),
    integration character varying(100),
    number character varying(100),
    token character varying(255),
    "clientName" character varying(100),
    "createdAt" timestamp without time zone DEFAULT CURRENT_TIMESTAMP,
    "updatedAt" timestamp without time zone,
    "profileName" character varying(100),
    "businessId" character varying(100),
    "disconnectionAt" timestamp without time zone,
    "disconnectionObject" jsonb,
    "disconnectionReasonCode" integer
);
CREATE TABLE evolution_api."Session" (
    id text NOT NULL,
    "sessionId" text NOT NULL,
    creds text,
    "createdAt" timestamp without time zone DEFAULT CURRENT_TIMESTAMP NOT NULL
);
CREATE TABLE evolution_api."Webhook" (
    id text NOT NULL,
    url character varying(500) NOT NULL,
    enabled boolean DEFAULT true,
    events jsonb,
    "webhookByEvents" boolean DEFAULT false,
    "webhookBase64" boolean DEFAULT false,
    "createdAt" timestamp without time zone DEFAULT CURRENT_TIMESTAMP,
    "updatedAt" timestamp without time zone NOT NULL,
    "instanceId" text NOT NULL,
    headers jsonb
);
CREATE TABLE evolution_api."Proxy" (
    id text NOT NULL,
    enabled boolean DEFAULT false NOT NULL,
    host character varying(100) NOT NULL,
    port character varying(100) NOT NULL,
    protocol character varying(100) NOT NULL,
    username character varying(100) NOT NULL,
    password character varying(100) NOT NULL,
    "createdAt" timestamp without time zone DEFAULT CURRENT_TIMESTAMP,
    "updatedAt" timestamp without time zone NOT NULL,
    "instanceId" text NOT NULL
);
CREATE TABLE evolution_api."Setting" (
    id text NOT NULL,
    "rejectCall" boolean DEFAULT false NOT NULL,
    "msgCall" character varying(100),
    "groupsIgnore" boolean DEFAULT false NOT NULL,
    "alwaysOnline" boolean DEFAULT false NOT NULL,
    "readMessages" boolean DEFAULT false NOT NULL,
    "readStatus" boolean DEFAULT false NOT NULL,
    "syncFullHistory" boolean DEFAULT false NOT NULL,
    "createdAt" timestamp without time zone DEFAULT CURRENT_TIMESTAMP,
    "updatedAt" timestamp without time zone NOT NULL,
    "instanceId" text NOT NULL,
    "wavoipToken" character varying(100)
);
CREATE TABLE evolution_api."Chatwoot" (
    id text NOT NULL,
    enabled boolean DEFAULT true,
    "accountId" character varying(100),
    token character varying(100),
    url character varying(500),
    "nameInbox" character varying(100),
    "signMsg" boolean DEFAULT false,
    "signDelimiter" character varying(100),
    number character varying(100),
    "reopenConversation" boolean DEFAULT false,
    "conversationPending" boolean DEFAULT false,
    "mergeBrazilContacts" boolean DEFAULT false,
    "importContacts" boolean DEFAULT false,
    "importMessages" boolean DEFAULT false,
    "daysLimitImportMessages" integer,
    "createdAt" timestamp without time zone DEFAULT CURRENT_TIMESTAMP,
    "updatedAt" timestamp without time zone NOT NULL,
    "instanceId" text NOT NULL,
    logo character varying(500),
    organization character varying(100),
    "ignoreJids" jsonb
);
CREATE TABLE evolution_api."Chat" (
    id text NOT NULL,
    "remoteJid" character varying(100) NOT NULL,
    labels jsonb,
    "createdAt" timestamp without time zone DEFAULT CURRENT_TIMESTAMP,
    "updatedAt" timestamp without time zone,
    "instanceId" text NOT NULL,
    name character varying(100),
    "unreadMessages" integer DEFAULT 0 NOT NULL
);
CREATE TABLE evolution_api."Contact" (
    id text NOT NULL,
    "remoteJid" character varying(100) NOT NULL,
    "pushName" character varying(100),
    "profilePicUrl" character varying(500),
    "createdAt" timestamp without time zone DEFAULT CURRENT_TIMESTAMP,
    "updatedAt" timestamp without time zone,
    "instanceId" text NOT NULL
);
CREATE TABLE evolution_api._prisma_migrations (
    id character varying(36) NOT NULL,
    checksum character varying(64) NOT NULL,
    finished_at timestamp with time zone,
    migration_name character varying(255) NOT NULL,
    logs text,
    rolled_back_at timestamp with time zone,
    started_at timestamp with time zone DEFAULT now() NOT NULL,
    applied_steps_count integer DEFAULT 0 NOT NULL
);
INSERT INTO evolution_api."Instance" VALUES ('e1699d4e-ab60-41dc-a1a4-5542169250ff', 'empty', 'close', NULL, NULL, 'WHATSAPP-BAILEYS', NULL, '13CFFEFF-85FE-43CB-96B0-058533647EFA', 'evolution_exchange', '2026-12-28 05:13:59.562', '2026-12-28 05:13:59.562', NULL, NULL, NULL, NULL, NULL);
INSERT INTO evolution_api."Instance" VALUES ('7845e123-f95c-4720-9b63-1b94d2aaef41', 'cloud', 'open', NULL, NULL, 'WHATSAPP-BUSINESS', '447700900008', 'cloud-token', 'evolution_exchange', '2026-12-28 05:13:59.614', '2026-12-28 05:13:59.614', NULL, '1', NULL, NULL, NULL);
INSERT INTO evolution_api."Instance" VALUES ('0b8f3c1e-5d2a-4c7e-9a41-6f2d8e7b1c90', 'harbour', 'close', '447700900001@s.whatsapp.net', NULL, 'WHATSAPP-BAILEYS', NULL, 'B6D711FCDE4D4FD5936544120E713976', 'evolution_exchange', '2026-12-28 04:00:00', '2026-12-28 05:13:59.497', NULL, NULL, NULL, NULL, NULL);
INSERT INTO evolution_api."Session" VALUES ('s1', '0b8f3c1e-5d2a-4c7e-9a41-6f2d8e7b1c90', '"{\"noiseKey\":{\"private\":{\"type\":\"Buffer\",\"data\":\"gMDBncKbLYhW7Wdo+HQDHDo+HkS2zY5vlhlURrNT92g=\"},\"public\":{\"type\":\"Buffer\",\"data\":\"vdFBRr13GRT/BEBUkcKcjAi+t8LmlPDjSR5e9KsjHns=\"}},\"pairingEphemeralKeyPair\":{\"private\":{\"type\":\"Buffer\",\"data\":\"WHgoyLMBrNGKPzB188BXowXh9yqpOKVpGJN8Vj8+R2I=\"},\"public\":{\"type\":\"Buffer\",\"data\":\"Sl/teY5dcXY/w/hMDoQIwoxdKTFp1xU7qLO0ZHnil3U=\"}},\"signedIdentityKey\":{\"private\":{\"type\":\"Buffer\",\"data\":\"iI22lIJDTqHBbrilJreshvJ/ruvay8kjrQ8u7N2TDVo=\"},\"public\":{\"type\":\"Buffer\",\"data\":\"ND7jjcLjKf2sdkljXlSbJmlcYvPRDgYHpktNOCwCFE0=\"}},\"signedPreKey\":{\"keyPair\":{\"private\":{\"type\":\"Buffer\",\"data\":\"yC9pjPdABw/HfaMktx6ISIRV4fi8Smbs8MCTqnE7TWk=\"},\"public\":{\"type\":\"Buffer\",\"data\":\"4YuNlzJDCKDgNG7A9EGB7n5Uy55h7zAnOi/fM6b29ws=\"}},\"signature\":{\"type\":\"Buffer\",\"data\":\"0W2fsDgXi+eZ10Jlsp59elywc0c5SvYgMq++8ngmCzefxvkaIvKwFVepxA+9vv+Upn2nlXp4gXKWe3tyqDDYDQ==\"},\"keyId\":1},\"registrationId\":27,\"advSecretKey\":\"YV2ZhlvJHqsWe6yNSXDZWdAE9AvfDvfPXdA80X/uIe8=\",\"processedHistoryMessages\":[],\"nextPreKeyId\":8,\"firstUnuploadedPreKeyId\":8,\"accountSyncCounter\":0,\"accountSettings\":{\"unarchiveChats\":false},\"registered\":true,\"account\":{\"details\":\"CIetSxCAm63ZBhgHIAAoAA==\",\"accountSignatureKey\":\"boOxQjQ33rY9hjQei1ju3ePNrjg/IjLOJlc6G/YA2Ts=\",\"accountSignature\":\"q5+HTlbpiRKA/98D9xGSssy/HdbaQnJKK8Not5FMd1q0jezK8BJXnKQboL2fqWd44YuNaF6Q+2xPYGFmU/oViQ==\",\"deviceSignature\":\"BCEByW5xYk8qBxemYkLCSTK7tqyTHPkH+/UzGNEt8zCuarJ4EiCn2XKIj7AvRmWoTRpfg3DVxUVpyvZYRjDJAQ==\"},\"me\":{\"id\":\"447700900001:7@s.whatsapp.net\",\"name\":\"Harbour Kitchen\",\"lid\":\"100000000000001:7@lid\"},\"signalIdentities\":[{\"identifier\":{\"name\":\"100000000000001:7@lid\",\"deviceId\":0},\"identifierKey\":{\"type\":\"Buffer\",\"data\":\"BW6DsUI0N962PYY0HotY7t3jza44PyIyziZXOhv2ANk7\"}}],\"platform\":\"android\",\"myAppStateKeyId\":\"AAD//0oc\"}"', '2026-12-28 05:14:16.30886');
INSERT INTO evolution_api."Webhook" VALUES ('cmy6to3bp0001oagom0fvjbf8', 'https://shop.example.com/evolution', true, '["MESSAGES_UPSERT", "CONNECTION_UPDATE", "GROUPS_UPSERT", "GROUP_UPDATE"]', false, true, '2026-12-28 05:13:59.509', '2026-12-28 05:13:59.509', '0b8f3c1e-5d2a-4c7e-9a41-6f2d8e7b1c90', '{"authorization": "Bearer shop"}');
INSERT INTO evolution_api."Setting" VALUES ('cmy6to3dh0005oago7lpn9q55', false, '', false, false, false, false, false, '2026-12-28 05:13:59.572', '2026-12-28 05:13:59.572', 'e1699d4e-ab60-41dc-a1a4-5542169250ff', '');
INSERT INTO evolution_api."Setting" VALUES ('cmy6to3er0007oagouw03r2wu', false, '', false, false, false, false, false, '2026-12-28 05:13:59.619', '2026-12-28 05:13:59.619', '7845e123-f95c-4720-9b63-1b94d2aaef41', '');
INSERT INTO evolution_api."Setting" VALUES ('cmy6to3c40003oagorp2vjnao', true, '', false, false, false, false, false, '2026-12-28 05:13:59.524', '2026-12-28 05:13:59.524', '0b8f3c1e-5d2a-4c7e-9a41-6f2d8e7b1c90', '');
INSERT INTO evolution_api."Chat" VALUES ('h1', '447700900002@s.whatsapp.net', NULL, '2026-12-28 05:14:16.310347', '2026-12-28 04:20:00', '0b8f3c1e-5d2a-4c7e-9a41-6f2d8e7b1c90', 'Ana', 3);
INSERT INTO evolution_api."Contact" VALUES ('n1', '447700900002@s.whatsapp.net', 'Ana', NULL, '2026-12-28 05:14:16.311305', '2026-12-28 04:20:00', '0b8f3c1e-5d2a-4c7e-9a41-6f2d8e7b1c90');
INSERT INTO evolution_api._prisma_migrations VALUES ('b5d9691b-7ce9-466e-b213-8d33e98edb93', '84053d218d69e85953f7533bbfced9171e762c02c88ab944aaaa75b17f18e161', '2026-12-28 05:12:16.984238+00', '20251122003044_add_chat_instance_remotejid_unique', NULL, NULL, '2026-12-28 05:12:16.976743+00', 1);
