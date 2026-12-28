-- Made by WAHA 2026.11.1 with the engine NOWEB in an empty PostgreSQL 18 (pg_dump --inserts), its own tables.
CREATE TABLE public.api_key (
    id text NOT NULL,
    key text,
    "isActive" integer,
    session text,
    data text
);
CREATE TABLE public.me (
    id text NOT NULL,
    data text
);
CREATE TABLE public.session_config (
    id text NOT NULL,
    data text
);
CREATE TABLE public.session_worker (
    id text,
    worker text,
    data text
);
INSERT INTO public.api_key VALUES ('2', 'open-harbour', 1, 'harbour', '{"id":"2"}');
INSERT INTO public.session_config VALUES ('harbour', '{"id":"harbour","config":{"metadata":{"user.id":"7"},"proxy":null,"noweb":{"markOnline":true,"store":{"enabled":true,"fullSync":false}},"webhooks":[{"url":"https://shop.example.com/waha","events":["message","session.status"],"hmac":{"key":"secret"},"retries":{"policy":"constant","delaySeconds":2,"attempts":15},"customHeaders":[{"name":"X-Shop","value":"1"}]},{"url":"https://shop.example.com/all","events":["*"]}]}}');
INSERT INTO public.session_worker VALUES ('harbour', '', '{"id":"harbour","worker":""}');
