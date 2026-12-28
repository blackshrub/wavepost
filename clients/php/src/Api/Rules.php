<?php
// Made by clients/make.mjs from /v1/openapi.json. Do not change it by hand.

namespace WavePost\Api;

use WavePost\{File, Gateway, NotGiven, Types};

/**
 * @phpstan-import-type Address from Types
 * @phpstan-import-type Content from Types
 * @phpstan-import-type Done from Types
 * @phpstan-import-type Hours from Types
 * @phpstan-import-type Match from Types
 * @phpstan-import-type Rule from Types
 * @phpstan-import-type Tried from Types
 * @phpstan-import-type Where from Types
 */
final class Rules
{
    public function __construct(private readonly Gateway $gateway)
    {
    }

    /**
     * Answer, react, label or forward by itself when a message fits.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param Where|NotGiven $chats Where the rule counts: `direct` for chats with one person, `groups` or `everywhere`.
     * @param int|null|NotGiven $cooldown_seconds The same person sets this rule off once in this time. 60 when left out, so two robots cannot chat for ever.
     * @param bool|NotGiven $first_only Only the first message a person ever sends, for a welcome.
     * @param string|null|NotGiven $follow_up Start this follow-up for the person. Nothing changes for somebody who is in the middle of it.
     * @param Address|null|NotGiven $forward_to
     * @param list<Address>|NotGiven $from Only messages from these people.
     * @param bool|NotGiven $go_on Try the rules after this one too.
     * @param Hours|null|NotGiven $hours
     * @param list<string>|NotGiven $kinds Only messages of these kinds, such as `voice` or `image`. Every kind when left out.
     * @param string|null|NotGiven $label Put this label on the chat.
     * @param bool|NotGiven $mark_read The message is marked as read.
     * @param Match|NotGiven $match `contains` one of the words, is `exact` one of them, `starts_with` one, or fits a `pattern`, a regular expression.
     * @param int|null|NotGiven $most_answers_per_hour So many automatic answers one chat gets in an hour, and three times as many in a day. After that the rule is quiet there, because another robot is probably answering it. 20 when left out, 0 means no limit.
     * @param string|NotGiven $name What you call the rule in lists.
     * @param bool|NotGiven $paused The rule stays and does nothing.
     * @param bool|NotGiven $quote Quote the message in the reply.
     * @param string|null|NotGiven $react An emoji the message gets.
     * @param Content|null|NotGiven $reply `{{name}}`, `{{phone}}` and `{{text}}` are filled in.
     * @param int|NotGiven $typing_seconds Show "typing" for this long before the reply. At most 30.
     * @param list<string>|NotGiven $words Upper and lower case count as the same. Empty means every message.
     * @return Rule
     */
    public function create(string $device, string|NotGiven $chats = NotGiven::Value, int|null|NotGiven $cooldown_seconds = NotGiven::Value, bool|NotGiven $first_only = NotGiven::Value, string|null|NotGiven $follow_up = NotGiven::Value, string|null|NotGiven $forward_to = NotGiven::Value, array|NotGiven $from = NotGiven::Value, bool|NotGiven $go_on = NotGiven::Value, array|null|NotGiven $hours = NotGiven::Value, array|NotGiven $kinds = NotGiven::Value, string|null|NotGiven $label = NotGiven::Value, bool|NotGiven $mark_read = NotGiven::Value, string|NotGiven $match = NotGiven::Value, int|null|NotGiven $most_answers_per_hour = NotGiven::Value, string|NotGiven $name = NotGiven::Value, bool|NotGiven $paused = NotGiven::Value, bool|NotGiven $quote = NotGiven::Value, string|null|NotGiven $react = NotGiven::Value, array|null|NotGiven $reply = NotGiven::Value, int|NotGiven $typing_seconds = NotGiven::Value, array|NotGiven $words = NotGiven::Value, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/rules', get_defined_vars());
    }

    /**
     * Remove a rule.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $id The id of the rule, from `rules.list`.
     * @return Done
     */
    public function delete(string $device, string $id, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('DELETE', '/v1/devices/{device}/rules/{id}', get_defined_vars());
    }

    /**
     * Read one rule.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $id The id of the rule, from `rules.list`.
     * @return Rule
     */
    public function get(string $device, string $id): array
    {
        return $this->gateway->call('GET', '/v1/devices/{device}/rules/{id}', get_defined_vars());
    }

    /**
     * List the automatic answers of a device.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @return list<Rule>
     */
    public function list(string $device): array
    {
        return $this->gateway->call('GET', '/v1/devices/{device}/rules', get_defined_vars());
    }

    /**
     * See which automatic answer a text would get, and why the others stay quiet. Nothing goes to WhatsApp.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $text What somebody would write.
     * @param bool|NotGiven $group As if it was written in a group.
     * @return list<Tried>
     */
    public function test(string $device, string $text, bool|NotGiven $group = NotGiven::Value, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/rules/test', get_defined_vars());
    }

    /**
     * Change a rule. Only the fields you send change.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $id
     * @param 'direct'|'groups'|'everywhere'|NotGiven $chats Where the rule counts: `direct` for chats with one person, `groups` or `everywhere`.
     * @param int|null|NotGiven $cooldown_seconds The same person sets this rule off once in this time. 60 when left out, so two robots cannot chat for ever.
     * @param bool|NotGiven $first_only Only the first message a person ever sends, for a welcome.
     * @param string|null|NotGiven $follow_up Start this follow-up for the person. Nothing changes for somebody who is in the middle of it.
     * @param string|null|NotGiven $forward_to A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
     * @param list<string>|NotGiven $from Only messages from these people.
     * @param bool|NotGiven $go_on Try the rules after this one too.
     * @param array{days?: list<int>, from: string, outside?: bool, timezone: string, until: string}|null|NotGiven $hours Opening hours on the clock of a place.
     * @param list<string>|NotGiven $kinds Only messages of these kinds, such as `voice` or `image`. Every kind when left out.
     * @param string|null|NotGiven $label Put this label on the chat.
     * @param bool|NotGiven $mark_read The message is marked as read.
     * @param 'starts_with'|'contains'|'exact'|'pattern'|NotGiven $match `contains` one of the words, is `exact` one of them, `starts_with` one, or fits a `pattern`, a regular expression.
     * @param int|null|NotGiven $most_answers_per_hour So many automatic answers one chat gets in an hour, and three times as many in a day. After that the rule is quiet there, because another robot is probably answering it. 20 when left out, 0 means no limit.
     * @param string|NotGiven $name What you call the rule in lists.
     * @param bool|NotGiven $paused The rule stays and does nothing.
     * @param bool|NotGiven $quote Quote the message in the reply.
     * @param string|null|NotGiven $react An emoji the message gets.
     * @param array{link_preview?: bool, text: string, type: 'text'}|array{description?: string|null, picture?: array{base64?: string|null, id?: string|null, mime?: string|null, name?: string|null, url?: string|null}|null, text?: string|null, title?: string|null, type: 'link', url: string}|array{caption?: string|null, compress?: bool, file: array{base64?: string|null, id?: string|null, mime?: string|null, name?: string|null, url?: string|null}, type: 'image', view_once?: bool}|array{caption?: string|null, compress?: bool, file: array{base64?: string|null, id?: string|null, mime?: string|null, name?: string|null, url?: string|null}, type: 'video', view_once?: bool}|array{caption?: string|null, file: array{base64?: string|null, id?: string|null, mime?: string|null, name?: string|null, url?: string|null}, type: 'gif'}|array{file: array{base64?: string|null, id?: string|null, mime?: string|null, name?: string|null, url?: string|null}, type: 'video_note'}|array{file: array{base64?: string|null, id?: string|null, mime?: string|null, name?: string|null, url?: string|null}, type: 'voice', view_once?: bool}|array{file: array{base64?: string|null, id?: string|null, mime?: string|null, name?: string|null, url?: string|null}, type: 'audio'}|array{caption?: string|null, file: array{base64?: string|null, id?: string|null, mime?: string|null, name?: string|null, url?: string|null}, type: 'document'}|array{file: array{base64?: string|null, id?: string|null, mime?: string|null, name?: string|null, url?: string|null}, type: 'sticker'}|array{address?: string|null, latitude: float, longitude: float, name?: string|null, picture?: array{base64?: string|null, id?: string|null, mime?: string|null, name?: string|null, url?: string|null}|null, type: 'location', url?: string|null}|array{accuracy_meters?: int|null, caption?: string|null, heading?: int|null, latitude: float, longitude: float, picture?: array{base64?: string|null, id?: string|null, mime?: string|null, name?: string|null, url?: string|null}|null, sequence?: int, speed?: float|null, type: 'live_location'}|array{contacts: list<array{email?: string|null, name: string, organization?: string|null, phone?: string|null, url?: string|null, vcard?: string|null}>, type: 'contacts'}|array{choices?: int, ends_at?: int|null, hidden_voters?: bool, options: list<string>, question: string, type: 'poll'}|array{correct: string, options: list<string>, question: string, type: 'quiz'}|array{canceled?: bool, description?: string|null, ends_at?: int|null, extra_guests?: bool, join_link?: string|null, name: string, place?: array{address?: string|null, latitude: float, longitude: float, name?: string|null}|null, starts_at: int, type: 'event'}|array{button: string, footer?: string|null, sections: list<array{rows: list<array{description?: string|null, id: string, title: string}>, title?: string}>, text: string, title?: string|null, type: 'list'}|array{buttons: list<array{id: string, text: string, type: 'reply'}|array{text: string, type: 'url', url: string}|array{phone: string, text: string, type: 'call'}|array{code: string, text: string, type: 'copy'}|array{key: string, key_type: 'cpf'|'cnpj'|'email'|'phone'|'random', name: string, type: 'pix'}|array{name: string, params: mixed, type: 'other'}>, file?: array{base64?: string|null, id?: string|null, mime?: string|null, name?: string|null, url?: string|null}|null, footer?: string|null, text: string, title?: string|null, type: 'buttons'}|array{cards: list<array{buttons: list<array{id: string, text: string, type: 'reply'}|array{text: string, type: 'url', url: string}|array{phone: string, text: string, type: 'call'}|array{code: string, text: string, type: 'copy'}|array{key: string, key_type: 'cpf'|'cnpj'|'email'|'phone'|'random', name: string, type: 'pix'}|array{name: string, params: mixed, type: 'other'}>, file: array{base64?: string|null, id?: string|null, mime?: string|null, name?: string|null, url?: string|null}, footer?: string|null, text: string, title?: string}>, footer?: string|null, text: string, type: 'carousel'}|array{currency?: string|null, description?: string|null, file?: array{base64?: string|null, id?: string|null, mime?: string|null, name?: string|null, url?: string|null}|null, footer?: string|null, owner: string, price?: float|null, product_id: string, sale_price?: float|null, text?: string|null, title: string, type: 'product', url?: string|null}|array{button: string, footer?: string|null, owner: string, sections: list<array{products: list<string>, title?: string}>, text: string, title?: string|null, type: 'products'}|array{description?: string|null, file?: array{base64?: string|null, id?: string|null, mime?: string|null, name?: string|null, url?: string|null}|null, footer?: string|null, owner: string, text?: string|null, title: string, type: 'catalog'}|array{currency?: string|null, items?: int|null, order: string, seller?: string|null, text?: string|null, title?: string|null, token: string, total_1000?: int|null, type: 'order'}|array{bill: array{currency: string, digital?: bool, discount?: float|null, items: list<array{code?: string|null, name: string, price: float, quantity?: int, sale_price?: float|null}>, pay?: list<array{key: string, key_type: 'cpf'|'cnpj'|'email'|'phone'|'random', name: string, type: 'pix'}|array{code: string, key: string, key_type: 'cpf'|'cnpj'|'email'|'phone'|'random', name: string, type: 'pix_code'}|array{type: 'link', url: string}|array{number: string, type: 'boleto'}|array{settings: mixed, type: 'other'}>, reference: string, shipping?: float|null, tax?: float|null}, file?: array{base64?: string|null, id?: string|null, mime?: string|null, name?: string|null, url?: string|null}|null, footer?: string|null, text: string, type: 'bill'}|array{footer?: string|null, note?: string|null, reference: string, status: 'pending'|'processing'|'partially_shipped'|'shipped'|'completed'|'canceled', text: string, type: 'order_status'}|array{file: array{base64?: string|null, id?: string|null, mime?: string|null, name?: string|null, url?: string|null}, note?: string|null, token?: string|null, type: 'invoice'}|array{amount: float, currency: string, expires_at?: int|null, note?: string|null, type: 'payment_request'}|array{canceled?: bool, starts_at: int, title: string, type: 'scheduled_call', video?: bool}|array{caption?: string|null, channel: string, name: string, picture?: array{base64?: string|null, id?: string|null, mime?: string|null, name?: string|null, url?: string|null}|null, type: 'channel_invite'}|array{message: mixed, type: 'raw'}|array{caption?: string|null, code: string, expires_at?: int|null, group: string, name: string, type: 'group_invite'}|array{caption?: string|null, channel: string, expires_at?: int|null, name: string, type: 'channel_admin_invite'}|array{items: list<array{caption?: string|null, file: array{base64?: string|null, id?: string|null, mime?: string|null, name?: string|null, url?: string|null}}>, type: 'album'}|array{type: 'phone_request'}|array{footer?: string|null, text: string, type: 'location_request'}|array{components?: list<mixed>, language: string, name: string, type: 'template'}|array{button: string, data?: mixed, draft?: bool, flow: string, footer?: string|null, screen?: string|null, text: string, title?: string|null, token?: string|null, type: 'flow'}|array{kind: string, text?: string|null, type: 'other'}|array{reason: string, type: 'unreadable'}|array{description?: string|null, from?: string, id: string, text: string, type: 'choice'}|null|NotGiven $reply `{{name}}`, `{{phone}}` and `{{text}}` are filled in.
     * @param int|NotGiven $typing_seconds Show "typing" for this long before the reply. At most 30.
     * @param list<string>|NotGiven $words Upper and lower case count as the same. Empty means every message.
     * @return Rule
     */
    public function update(string $device, string $id, string|NotGiven $chats = NotGiven::Value, int|null|NotGiven $cooldown_seconds = NotGiven::Value, bool|NotGiven $first_only = NotGiven::Value, string|null|NotGiven $follow_up = NotGiven::Value, string|null|NotGiven $forward_to = NotGiven::Value, array|NotGiven $from = NotGiven::Value, bool|NotGiven $go_on = NotGiven::Value, array|null|NotGiven $hours = NotGiven::Value, array|NotGiven $kinds = NotGiven::Value, string|null|NotGiven $label = NotGiven::Value, bool|NotGiven $mark_read = NotGiven::Value, string|NotGiven $match = NotGiven::Value, int|null|NotGiven $most_answers_per_hour = NotGiven::Value, string|NotGiven $name = NotGiven::Value, bool|NotGiven $paused = NotGiven::Value, bool|NotGiven $quote = NotGiven::Value, string|null|NotGiven $react = NotGiven::Value, array|null|NotGiven $reply = NotGiven::Value, int|NotGiven $typing_seconds = NotGiven::Value, array|NotGiven $words = NotGiven::Value, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('PATCH', '/v1/devices/{device}/rules/{id}', get_defined_vars());
    }
}
