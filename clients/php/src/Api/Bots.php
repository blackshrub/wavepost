<?php
// Made by clients/make.mjs from /v1/openapi.json. Do not change it by hand.

namespace WavePost\Api;

use WavePost\{File, Gateway, NotGiven, Types};

/**
 * @phpstan-import-type Address from Types
 * @phpstan-import-type Bot from Types
 * @phpstan-import-type Choices from Types
 * @phpstan-import-type Done from Types
 * @phpstan-import-type Hours from Types
 * @phpstan-import-type Listen from Types
 * @phpstan-import-type Match from Types
 * @phpstan-import-type Nudge from Types
 * @phpstan-import-type Service from Types
 * @phpstan-import-type Talk from Types
 * @phpstan-import-type Tried2 from Types
 * @phpstan-import-type Where from Types
 */
final class Bots
{
    public function __construct(private readonly Gateway $gateway)
    {
    }

    /**
     * Read where a bot and one chat stand.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $chat Who gets a message: a phone number with country code, a username such as `@demo`, or the address of a group or channel.
     * @return Talk
     */
    public function conversation(string $device, string $chat): array
    {
        return $this->gateway->call('GET', '/v1/devices/{device}/bot-conversations/{chat}', get_defined_vars());
    }

    /**
     * List the chats that a bot talks in, or is paused in.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string|null|NotGiven $bot Only the chats of this bot.
     * @param string|null|NotGiven $chat Only this chat. The answer is empty when no bot was there.
     * @param int|null|NotGiven $limit 1 to 500, 100 when left out. The latest come first.
     * @param bool|null|NotGiven $paused `true` gives the chats that wait for a person, `false` those where a bot talks.
     * @return list<Talk>
     */
    public function conversations(string $device, string|null|NotGiven $bot = NotGiven::Value, string|null|NotGiven $chat = NotGiven::Value, int|null|NotGiven $limit = NotGiven::Value, bool|null|NotGiven $paused = NotGiven::Value): array
    {
        return $this->gateway->call('GET', '/v1/devices/{device}/bot-conversations', get_defined_vars());
    }

    /**
     * Let a program answer the people who write: your own, n8n, Typebot, Dify, Flowise, OpenAI, Langflow, Dialogflow and more.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param Where|NotGiven $chats Where the bot answers: `direct` for chats with one person, `groups` or `everywhere`.
     * @param Choices|NotGiven $choices
     * @param int|NotGiven $collect_seconds Wait until the person wrote nothing for so many seconds, and give the bot everything at once. At most 60.
     * @param string|null|NotGiven $end_mark Words in an answer of the bot that end the conversation, such as `#end`. The person does not see them.
     * @param int|NotGiven $ends_after_minutes A conversation ends when nobody wrote for so many minutes. 1440 when left out, 0 means never.
     * @param list<Address>|NotGiven $except Never these people and groups.
     * @param string|null|NotGiven $gateway_url Where the bot's program reaches this gateway, such as `https://whatsapp.example.com`. With it the bot gets links to the files people send. They work for a day and need no key.
     * @param string|null|NotGiven $goodbye Sent when a conversation ends by a word or by silence.
     * @param Hours|null|NotGiven $hours
     * @param Listen|null|NotGiven $listen
     * @param Match|NotGiven $match `contains` one of the words, is `exact` one of them, `starts_with` one, or fits a `pattern`, a regular expression.
     * @param int|NotGiven $most_answers_per_hour More answers than this to one chat within an hour look like two robots that talk to each other, and the bot goes quiet there for an hour. 100 when left out, 0 means no limit.
     * @param string|NotGiven $name What you call the bot in lists. Customers do not see it.
     * @param Nudge|null|NotGiven $nudge
     * @param string|null|NotGiven $on_failure Sent when the bot cannot answer.
     * @param list<Address>|NotGiven $only Only these people and groups.
     * @param bool|NotGiven $only_when_named In a group, answer only when somebody mentions this number or replies to it.
     * @param bool|NotGiven $only_when_they_start Stay silent where your side wrote the first message of the last 24 hours.
     * @param list<string>|NotGiven $pause_words When your side writes exactly one of these in a chat, the bot is quiet there until it is resumed.
     * @param bool|NotGiven $paused The bot stays and answers nobody.
     * @param string|null|NotGiven $person_mark Words in an answer of the bot that call a person, such as `#person`. The person does not see them.
     * @param list<string>|NotGiven $person_words Whoever writes exactly one of these gets a person. The bot is quiet from then on.
     * @param int|NotGiven $quiet_minutes_after_person So long the bot is quiet in a chat after a person of your side wrote there or was called. 60 when left out, 0 means it goes on at once, -1 means until it is resumed.
     * @param bool|NotGiven $reactions Give emoji reactions to the bot too.
     * @param int|NotGiven $restart_after_minutes A new conversation starts no sooner than so many minutes after the last one ended.
     * @param list<string>|NotGiven $resume_words When your side writes exactly one of these in a chat, the bot answers there again.
     * @param Service|NotGiven $service The program that answers.
     * @param bool|NotGiven $split Every paragraph becomes its own message.
     * @param list<string>|NotGiven $stop_words Whoever writes exactly one of these ends the conversation.
     * @param bool|NotGiven $typing Show "typing" while the bot thinks.
     * @param int|NotGiven $typing_seconds Show "typing" for so many seconds before each message of the answer. At most 30.
     * @param array<string, mixed>|NotGiven $variables Your own values for the bot, next to what it knows about the person.
     * @param list<string>|NotGiven $words Words that start it. Empty means every message. Bots with words come before bots without.
     * @return Bot
     */
    public function create(string $device, string|NotGiven $chats = NotGiven::Value, string|NotGiven $choices = NotGiven::Value, int|NotGiven $collect_seconds = NotGiven::Value, string|null|NotGiven $end_mark = NotGiven::Value, int|NotGiven $ends_after_minutes = NotGiven::Value, array|NotGiven $except = NotGiven::Value, string|null|NotGiven $gateway_url = NotGiven::Value, string|null|NotGiven $goodbye = NotGiven::Value, array|null|NotGiven $hours = NotGiven::Value, array|null|NotGiven $listen = NotGiven::Value, string|NotGiven $match = NotGiven::Value, int|NotGiven $most_answers_per_hour = NotGiven::Value, string|NotGiven $name = NotGiven::Value, array|null|NotGiven $nudge = NotGiven::Value, string|null|NotGiven $on_failure = NotGiven::Value, array|NotGiven $only = NotGiven::Value, bool|NotGiven $only_when_named = NotGiven::Value, bool|NotGiven $only_when_they_start = NotGiven::Value, array|NotGiven $pause_words = NotGiven::Value, bool|NotGiven $paused = NotGiven::Value, string|null|NotGiven $person_mark = NotGiven::Value, array|NotGiven $person_words = NotGiven::Value, int|NotGiven $quiet_minutes_after_person = NotGiven::Value, bool|NotGiven $reactions = NotGiven::Value, int|NotGiven $restart_after_minutes = NotGiven::Value, array|NotGiven $resume_words = NotGiven::Value, array|NotGiven $service = NotGiven::Value, bool|NotGiven $split = NotGiven::Value, array|NotGiven $stop_words = NotGiven::Value, bool|NotGiven $typing = NotGiven::Value, int|NotGiven $typing_seconds = NotGiven::Value, array|NotGiven $variables = NotGiven::Value, array|NotGiven $words = NotGiven::Value, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/bots', get_defined_vars(), maps: ['variables']);
    }

    /**
     * Remove a bot and its conversations. The messages stay.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $id The id of the bot, from `bots.list`.
     * @return Done
     */
    public function delete(string $device, string $id, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('DELETE', '/v1/devices/{device}/bots/{id}', get_defined_vars());
    }

    /**
     * End a conversation, and a pause with it. The next message starts a new one.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $chat Who gets a message: a phone number with country code, a username such as `@demo`, or the address of a group or channel.
     * @return Done
     */
    public function end(string $device, string $chat, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('DELETE', '/v1/devices/{device}/bot-conversations/{chat}', get_defined_vars());
    }

    /**
     * Read one bot.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $id The id of the bot, from `bots.list`.
     * @return Bot
     */
    public function get(string $device, string $id): array
    {
        return $this->gateway->call('GET', '/v1/devices/{device}/bots/{id}', get_defined_vars());
    }

    /**
     * List the bots of a device.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @return list<Bot>
     */
    public function list(string $device): array
    {
        return $this->gateway->call('GET', '/v1/devices/{device}/bots', get_defined_vars());
    }

    /**
     * List the models of OpenAI or a service that speaks like it, to choose one for a bot.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param Service $service A service of the type `openai`. Its `model` may be left out.
     * @param string|null|NotGiven $bot Use the saved key of this bot, when you leave the key out.
     * @return list<string>
     */
    public function models(string $device, array $service, string|null|NotGiven $bot = NotGiven::Value, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/bots/models', get_defined_vars());
    }

    /**
     * Make the bots of a device quiet in one chat, also in one where no bot talked yet.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $chat Who gets a message: a phone number with country code, a username such as `@demo`, or the address of a group or channel.
     * @param int|null|NotGiven $minutes How long. Until somebody resumes it when left out.
     * @return Talk
     */
    public function pause(string $device, string $chat, int|null|NotGiven $minutes = NotGiven::Value, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/bot-conversations/{chat}/pause', get_defined_vars());
    }

    /**
     * Let the bot answer in a chat again, from where it was.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $chat Who gets a message: a phone number with country code, a username such as `@demo`, or the address of a group or channel.
     * @return Done
     */
    public function resume(string $device, string $chat, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/bot-conversations/{chat}/resume', get_defined_vars());
    }

    /**
     * Start a bot in a chat without waiting for a message there. It ends a pause and the conversation before.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $id The id of the bot, from `bots.list`.
     * @param string $chat Who gets a message: a phone number with country code, a username such as `@demo`, or the address of a group or channel.
     * @param string|null|NotGiven $text What the bot answers first, as if the person had written it. A flow that greets by itself needs none.
     * @param array<string, mixed>|NotGiven $variables Your own values for this conversation, such as an order number.
     * @return Talk
     */
    public function start(string $device, string $id, string $chat, string|null|NotGiven $text = NotGiven::Value, array|NotGiven $variables = NotGiven::Value, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/bots/{id}/start', get_defined_vars(), maps: ['variables']);
    }

    /**
     * Ask a bot something and read its answer here. Nothing goes to WhatsApp.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $id The id of the bot, from `bots.list`.
     * @param string $text What the person writes.
     * @param bool|NotGiven $anyway Ask also when the bot would leave this message alone because of its words or its hours.
     * @param array{chats?: 'direct'|'groups'|'everywhere', choices?: 'list'|'poll'|'numbers'|'buttons', collect_seconds?: int, end_mark?: string|null, ends_after_minutes?: int, except?: list<string>, gateway_url?: string|null, goodbye?: string|null, hours?: array{days?: list<int>, from: string, outside?: bool, timezone: string, until: string}|null, listen?: array{key?: string|null, language?: string|null, model?: string|null, url?: string|null}|null, match?: 'starts_with'|'contains'|'exact'|'pattern', most_answers_per_hour?: int, name?: string, nudge?: array{after_minutes?: int, tell_bot?: string|null, text?: string|null}|null, on_failure?: string|null, only?: list<string>, only_when_named?: bool, only_when_they_start?: bool, pause_words?: list<string>, paused?: bool, person_mark?: string|null, person_words?: list<string>, quiet_minutes_after_person?: int, reactions?: bool, restart_after_minutes?: int, resume_words?: list<string>, service?: array{type: 'practice'}|array{headers?: array<string, string>, key?: string|null, type: 'http', url: string}|array{key?: string|null, type: 'n8n', url: string, user?: string|null}|array{type: 'typebot', typebot: string, url: string}|array{app?: 'workflow'|'completion'|'chat', input?: string|null, key?: string|null, output?: string|null, type: 'dify', url: string}|array{key?: string|null, type: 'flowise', url: string}|array{api?: 'chat'|'responses', instructions?: string, key?: string|null, may_call_person?: bool, model?: string, more?: array<string, mixed>, remember?: int|null, tools?: list<array{description: string, headers?: array<string, string>, name: string, parameters?: array<string, mixed>, url: string}>, type: 'openai', url?: string|null}|array{key?: string|null, type: 'langflow', url: string}|array{key?: string|null, type: 'a2a', url: string}|array{agent?: string|null, key?: string|null, language?: string|null, type: 'dialogflow', url?: string|null}|array{key?: string|null, type: 'voiceflow', url?: string|null, version?: string|null}|array{type: 'botpress', url: string}|array{key?: string|null, type: 'rasa', url: string}|array{key?: string|null, type: 'direct_line', url?: string|null}, split?: bool, stop_words?: list<string>, typing?: bool, typing_seconds?: int, variables?: array<string, mixed>, words?: list<string>}|null|NotGiven $changes Fields of the bot to try with other values, without saving them. The bot that answers people stays as it is.
     * @param string|null|NotGiven $conversation From the answer before, to go on with that conversation.
     * @param array<string, mixed>|NotGiven $variables Your own values for this conversation.
     * @return Tried2
     */
    public function test(string $device, string $id, string $text, bool|NotGiven $anyway = NotGiven::Value, array|null|NotGiven $changes = NotGiven::Value, string|null|NotGiven $conversation = NotGiven::Value, array|NotGiven $variables = NotGiven::Value, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/bots/{id}/test', get_defined_vars(), maps: ['variables']);
    }

    /**
     * Change a bot. Only the fields you send change, and a key you leave out stays.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $id
     * @param 'direct'|'groups'|'everywhere'|NotGiven $chats Where the bot answers: `direct` for chats with one person, `groups` or `everywhere`.
     * @param 'list'|'poll'|'numbers'|'buttons'|NotGiven $choices How the answers to pick from look in the chat.
     * @param int|NotGiven $collect_seconds Wait until the person wrote nothing for so many seconds, and give the bot everything at once. At most 60.
     * @param string|null|NotGiven $end_mark Words in an answer of the bot that end the conversation, such as `#end`. The person does not see them.
     * @param int|NotGiven $ends_after_minutes A conversation ends when nobody wrote for so many minutes. 1440 when left out, 0 means never.
     * @param list<string>|NotGiven $except Never these people and groups.
     * @param string|null|NotGiven $gateway_url Where the bot's program reaches this gateway, such as `https://whatsapp.example.com`. With it the bot gets links to the files people send. They work for a day and need no key.
     * @param string|null|NotGiven $goodbye Sent when a conversation ends by a word or by silence.
     * @param array{days?: list<int>, from: string, outside?: bool, timezone: string, until: string}|null|NotGiven $hours Opening hours on the clock of a place.
     * @param array{key?: string|null, language?: string|null, model?: string|null, url?: string|null}|null|NotGiven $listen Turns voice messages into text before the bot gets them.
     * @param 'starts_with'|'contains'|'exact'|'pattern'|NotGiven $match `contains` one of the words, is `exact` one of them, `starts_with` one, or fits a `pattern`, a regular expression.
     * @param int|NotGiven $most_answers_per_hour More answers than this to one chat within an hour look like two robots that talk to each other, and the bot goes quiet there for an hour. 100 when left out, 0 means no limit.
     * @param string|NotGiven $name What you call the bot in lists. Customers do not see it.
     * @param array{after_minutes?: int, tell_bot?: string|null, text?: string|null}|null|NotGiven $nudge What happens when the person does not answer.
     * @param string|null|NotGiven $on_failure Sent when the bot cannot answer.
     * @param list<string>|NotGiven $only Only these people and groups.
     * @param bool|NotGiven $only_when_named In a group, answer only when somebody mentions this number or replies to it.
     * @param bool|NotGiven $only_when_they_start Stay silent where your side wrote the first message of the last 24 hours.
     * @param list<string>|NotGiven $pause_words When your side writes exactly one of these in a chat, the bot is quiet there until it is resumed.
     * @param bool|NotGiven $paused The bot stays and answers nobody.
     * @param string|null|NotGiven $person_mark Words in an answer of the bot that call a person, such as `#person`. The person does not see them.
     * @param list<string>|NotGiven $person_words Whoever writes exactly one of these gets a person. The bot is quiet from then on.
     * @param int|NotGiven $quiet_minutes_after_person So long the bot is quiet in a chat after a person of your side wrote there or was called. 60 when left out, 0 means it goes on at once, -1 means until it is resumed.
     * @param bool|NotGiven $reactions Give emoji reactions to the bot too.
     * @param int|NotGiven $restart_after_minutes A new conversation starts no sooner than so many minutes after the last one ended.
     * @param list<string>|NotGiven $resume_words When your side writes exactly one of these in a chat, the bot answers there again.
     * @param array{type: 'practice'}|array{headers?: array<string, string>, key?: string|null, type: 'http', url: string}|array{key?: string|null, type: 'n8n', url: string, user?: string|null}|array{type: 'typebot', typebot: string, url: string}|array{app?: 'workflow'|'completion'|'chat', input?: string|null, key?: string|null, output?: string|null, type: 'dify', url: string}|array{key?: string|null, type: 'flowise', url: string}|array{api?: 'chat'|'responses', instructions?: string, key?: string|null, may_call_person?: bool, model?: string, more?: array<string, mixed>, remember?: int|null, tools?: list<array{description: string, headers?: array<string, string>, name: string, parameters?: array<string, mixed>, url: string}>, type: 'openai', url?: string|null}|array{key?: string|null, type: 'langflow', url: string}|array{key?: string|null, type: 'a2a', url: string}|array{agent?: string|null, key?: string|null, language?: string|null, type: 'dialogflow', url?: string|null}|array{key?: string|null, type: 'voiceflow', url?: string|null, version?: string|null}|array{type: 'botpress', url: string}|array{key?: string|null, type: 'rasa', url: string}|array{key?: string|null, type: 'direct_line', url?: string|null}|NotGiven $service The program that answers.
     * @param bool|NotGiven $split Every paragraph becomes its own message.
     * @param list<string>|NotGiven $stop_words Whoever writes exactly one of these ends the conversation.
     * @param bool|NotGiven $typing Show "typing" while the bot thinks.
     * @param int|NotGiven $typing_seconds Show "typing" for so many seconds before each message of the answer. At most 30.
     * @param array<string, mixed>|NotGiven $variables Your own values for the bot, next to what it knows about the person.
     * @param list<string>|NotGiven $words Words that start it. Empty means every message. Bots with words come before bots without.
     * @return Bot
     */
    public function update(string $device, string $id, string|NotGiven $chats = NotGiven::Value, string|NotGiven $choices = NotGiven::Value, int|NotGiven $collect_seconds = NotGiven::Value, string|null|NotGiven $end_mark = NotGiven::Value, int|NotGiven $ends_after_minutes = NotGiven::Value, array|NotGiven $except = NotGiven::Value, string|null|NotGiven $gateway_url = NotGiven::Value, string|null|NotGiven $goodbye = NotGiven::Value, array|null|NotGiven $hours = NotGiven::Value, array|null|NotGiven $listen = NotGiven::Value, string|NotGiven $match = NotGiven::Value, int|NotGiven $most_answers_per_hour = NotGiven::Value, string|NotGiven $name = NotGiven::Value, array|null|NotGiven $nudge = NotGiven::Value, string|null|NotGiven $on_failure = NotGiven::Value, array|NotGiven $only = NotGiven::Value, bool|NotGiven $only_when_named = NotGiven::Value, bool|NotGiven $only_when_they_start = NotGiven::Value, array|NotGiven $pause_words = NotGiven::Value, bool|NotGiven $paused = NotGiven::Value, string|null|NotGiven $person_mark = NotGiven::Value, array|NotGiven $person_words = NotGiven::Value, int|NotGiven $quiet_minutes_after_person = NotGiven::Value, bool|NotGiven $reactions = NotGiven::Value, int|NotGiven $restart_after_minutes = NotGiven::Value, array|NotGiven $resume_words = NotGiven::Value, array|NotGiven $service = NotGiven::Value, bool|NotGiven $split = NotGiven::Value, array|NotGiven $stop_words = NotGiven::Value, bool|NotGiven $typing = NotGiven::Value, int|NotGiven $typing_seconds = NotGiven::Value, array|NotGiven $variables = NotGiven::Value, array|NotGiven $words = NotGiven::Value, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('PATCH', '/v1/devices/{device}/bots/{id}', get_defined_vars(), maps: ['variables']);
    }
}
