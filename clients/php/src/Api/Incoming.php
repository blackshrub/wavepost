<?php
// Made by clients/make.mjs from /v1/openapi.json. Do not change it by hand.

namespace WavePost\Api;

use WavePost\{File, Gateway, NotGiven, Types};

/**
 * @phpstan-import-type Content from Types
 * @phpstan-import-type Done from Types
 * @phpstan-import-type Incoming from Types
 * @phpstan-import-type IncomingTried from Types
 */
final class Incoming
{
    public function __construct(private readonly Gateway $gateway)
    {
    }

    /**
     * Get an address that a shop, a form or a monitor calls. What it sends, as JSON or a form, becomes a message.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param Content $content The message, with places in any of its texts.
     * @param string $to Who gets the message: a phone number, a group, or a place such as `{{customer.phone}}`. A place gives a phone number with its country code, and never a group.
     * @param bool|NotGiven $important It cannot wait, such as a login code: it goes out at night too, and another way while the number is restricted.
     * @param string|null|NotGiven $name What you call it in lists.
     * @param string|null|NotGiven $once_by What tells one call from another, such as `{{id}}`. The same value sends once, as long as its message is kept.
     * @param array<string, string>|NotGiven $only_when Sends only when each of these fields has this value, such as `{"status": "paid"}`.
     * @param string|null|NotGiven $secret Refuses every call that is not signed with it: HMAC-SHA256 of the body, in hex or base64. A secret that starts with `whsec_` or `v1,whsec_` needs no header, because Supabase, Clerk and others all sign the same way with it.
     * @param string|null|NotGiven $signature_header The header with the signature, such as `X-Shopify-Hmac-Sha256`, `X-WC-Webhook-Signature` or `X-Hub-Signature-256`.
     * @return Incoming
     */
    public function create(string $device, array $content, string $to, bool|NotGiven $important = NotGiven::Value, string|null|NotGiven $name = NotGiven::Value, string|null|NotGiven $once_by = NotGiven::Value, array|NotGiven $only_when = NotGiven::Value, string|null|NotGiven $secret = NotGiven::Value, string|null|NotGiven $signature_header = NotGiven::Value, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/incoming', get_defined_vars(), maps: ['only_when']);
    }

    /**
     * Remove an incoming webhook. Its address stops working.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $id The id of the incoming webhook, from `incoming.list`.
     * @return Done
     */
    public function delete(string $device, string $id, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('DELETE', '/v1/devices/{device}/incoming/{id}', get_defined_vars());
    }

    /**
     * Read one incoming webhook, with its newest 10 calls and the fields they brought.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $id The id of the incoming webhook, from `incoming.list`.
     * @return Incoming
     */
    public function get(string $device, string $id): array
    {
        return $this->gateway->call('GET', '/v1/devices/{device}/incoming/{id}', get_defined_vars());
    }

    /**
     * List the addresses that turn a call into a message.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @return list<Incoming>
     */
    public function list(string $device): array
    {
        return $this->gateway->call('GET', '/v1/devices/{device}/incoming', get_defined_vars());
    }

    /**
     * Get a new address for an incoming webhook. The old one stops at once.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $id The id of the incoming webhook, from `incoming.list`.
     * @return Incoming
     */
    public function renew(string $device, string $id, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/incoming/{id}/address', get_defined_vars());
    }

    /**
     * Try an incoming webhook with fields of your choice. It sends a real message.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $id The id of the incoming webhook, from `incoming.list`.
     * @param array<string, mixed> $fields What the other program would send, such as `{"phone": "447700900123", "id": 7}`.
     * @return IncomingTried
     */
    public function test(string $device, string $id, array $fields, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/incoming/{id}/test', get_defined_vars(), maps: ['fields']);
    }

    /**
     * Change an incoming webhook. Its address stays, and only the fields you send change.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $id
     * @param array{link_preview?: bool, text: string, type: 'text'}|array{description?: string|null, picture?: array{base64?: string|null, id?: string|null, mime?: string|null, name?: string|null, url?: string|null}|null, text?: string|null, title?: string|null, type: 'link', url: string}|array{caption?: string|null, compress?: bool, file: array{base64?: string|null, id?: string|null, mime?: string|null, name?: string|null, url?: string|null}, type: 'image', view_once?: bool}|array{caption?: string|null, compress?: bool, file: array{base64?: string|null, id?: string|null, mime?: string|null, name?: string|null, url?: string|null}, type: 'video', view_once?: bool}|array{caption?: string|null, file: array{base64?: string|null, id?: string|null, mime?: string|null, name?: string|null, url?: string|null}, type: 'gif'}|array{file: array{base64?: string|null, id?: string|null, mime?: string|null, name?: string|null, url?: string|null}, type: 'video_note'}|array{file: array{base64?: string|null, id?: string|null, mime?: string|null, name?: string|null, url?: string|null}, type: 'voice', view_once?: bool}|array{file: array{base64?: string|null, id?: string|null, mime?: string|null, name?: string|null, url?: string|null}, type: 'audio'}|array{caption?: string|null, file: array{base64?: string|null, id?: string|null, mime?: string|null, name?: string|null, url?: string|null}, type: 'document'}|array{file: array{base64?: string|null, id?: string|null, mime?: string|null, name?: string|null, url?: string|null}, type: 'sticker'}|array{address?: string|null, latitude: float, longitude: float, name?: string|null, picture?: array{base64?: string|null, id?: string|null, mime?: string|null, name?: string|null, url?: string|null}|null, type: 'location', url?: string|null}|array{accuracy_meters?: int|null, caption?: string|null, heading?: int|null, latitude: float, longitude: float, picture?: array{base64?: string|null, id?: string|null, mime?: string|null, name?: string|null, url?: string|null}|null, sequence?: int, speed?: float|null, type: 'live_location'}|array{contacts: list<array{email?: string|null, name: string, organization?: string|null, phone?: string|null, url?: string|null, vcard?: string|null}>, type: 'contacts'}|array{choices?: int, ends_at?: int|null, hidden_voters?: bool, options: list<string>, question: string, type: 'poll'}|array{correct: string, options: list<string>, question: string, type: 'quiz'}|array{canceled?: bool, description?: string|null, ends_at?: int|null, extra_guests?: bool, join_link?: string|null, name: string, place?: array{address?: string|null, latitude: float, longitude: float, name?: string|null}|null, starts_at: int, type: 'event'}|array{button: string, footer?: string|null, sections: list<array{rows: list<array{description?: string|null, id: string, title: string}>, title?: string}>, text: string, title?: string|null, type: 'list'}|array{buttons: list<array{id: string, text: string, type: 'reply'}|array{text: string, type: 'url', url: string}|array{phone: string, text: string, type: 'call'}|array{code: string, text: string, type: 'copy'}|array{key: string, key_type: 'cpf'|'cnpj'|'email'|'phone'|'random', name: string, type: 'pix'}|array{name: string, params: mixed, type: 'other'}>, file?: array{base64?: string|null, id?: string|null, mime?: string|null, name?: string|null, url?: string|null}|null, footer?: string|null, text: string, title?: string|null, type: 'buttons'}|array{cards: list<array{buttons: list<array{id: string, text: string, type: 'reply'}|array{text: string, type: 'url', url: string}|array{phone: string, text: string, type: 'call'}|array{code: string, text: string, type: 'copy'}|array{key: string, key_type: 'cpf'|'cnpj'|'email'|'phone'|'random', name: string, type: 'pix'}|array{name: string, params: mixed, type: 'other'}>, file: array{base64?: string|null, id?: string|null, mime?: string|null, name?: string|null, url?: string|null}, footer?: string|null, text: string, title?: string}>, footer?: string|null, text: string, type: 'carousel'}|array{currency?: string|null, description?: string|null, file?: array{base64?: string|null, id?: string|null, mime?: string|null, name?: string|null, url?: string|null}|null, footer?: string|null, owner: string, price?: float|null, product_id: string, sale_price?: float|null, text?: string|null, title: string, type: 'product', url?: string|null}|array{button: string, footer?: string|null, owner: string, sections: list<array{products: list<string>, title?: string}>, text: string, title?: string|null, type: 'products'}|array{description?: string|null, file?: array{base64?: string|null, id?: string|null, mime?: string|null, name?: string|null, url?: string|null}|null, footer?: string|null, owner: string, text?: string|null, title: string, type: 'catalog'}|array{currency?: string|null, items?: int|null, order: string, seller?: string|null, text?: string|null, title?: string|null, token: string, total_1000?: int|null, type: 'order'}|array{bill: array{currency: string, digital?: bool, discount?: float|null, items: list<array{code?: string|null, name: string, price: float, quantity?: int, sale_price?: float|null}>, pay?: list<array{key: string, key_type: 'cpf'|'cnpj'|'email'|'phone'|'random', name: string, type: 'pix'}|array{code: string, key: string, key_type: 'cpf'|'cnpj'|'email'|'phone'|'random', name: string, type: 'pix_code'}|array{type: 'link', url: string}|array{number: string, type: 'boleto'}|array{settings: mixed, type: 'other'}>, reference: string, shipping?: float|null, tax?: float|null}, file?: array{base64?: string|null, id?: string|null, mime?: string|null, name?: string|null, url?: string|null}|null, footer?: string|null, text: string, type: 'bill'}|array{footer?: string|null, note?: string|null, reference: string, status: 'pending'|'processing'|'partially_shipped'|'shipped'|'completed'|'canceled', text: string, type: 'order_status'}|array{file: array{base64?: string|null, id?: string|null, mime?: string|null, name?: string|null, url?: string|null}, note?: string|null, token?: string|null, type: 'invoice'}|array{amount: float, currency: string, expires_at?: int|null, note?: string|null, type: 'payment_request'}|array{canceled?: bool, starts_at: int, title: string, type: 'scheduled_call', video?: bool}|array{caption?: string|null, channel: string, name: string, picture?: array{base64?: string|null, id?: string|null, mime?: string|null, name?: string|null, url?: string|null}|null, type: 'channel_invite'}|array{message: mixed, type: 'raw'}|array{caption?: string|null, code: string, expires_at?: int|null, group: string, name: string, type: 'group_invite'}|array{caption?: string|null, channel: string, expires_at?: int|null, name: string, type: 'channel_admin_invite'}|array{items: list<array{caption?: string|null, file: array{base64?: string|null, id?: string|null, mime?: string|null, name?: string|null, url?: string|null}}>, type: 'album'}|array{type: 'phone_request'}|array{footer?: string|null, text: string, type: 'location_request'}|array{components?: list<mixed>, language: string, name: string, type: 'template'}|array{button: string, data?: mixed, draft?: bool, flow: string, footer?: string|null, screen?: string|null, text: string, title?: string|null, token?: string|null, type: 'flow'}|array{kind: string, text?: string|null, type: 'other'}|array{reason: string, type: 'unreadable'}|array{description?: string|null, from?: string, id: string, text: string, type: 'choice'}|NotGiven $content The message, with places in any of its texts.
     * @param bool|NotGiven $important It cannot wait, such as a login code: it goes out at night too, and another way while the number is restricted.
     * @param string|null|NotGiven $name What you call it in lists.
     * @param string|null|NotGiven $once_by What tells one call from another, such as `{{id}}`. The same value sends once, as long as its message is kept.
     * @param array<string, string>|NotGiven $only_when Sends only when each of these fields has this value, such as `{"status": "paid"}`.
     * @param string|null|NotGiven $secret Refuses every call that is not signed with it: HMAC-SHA256 of the body, in hex or base64. A secret that starts with `whsec_` or `v1,whsec_` needs no header, because Supabase, Clerk and others all sign the same way with it.
     * @param string|null|NotGiven $signature_header The header with the signature, such as `X-Shopify-Hmac-Sha256`, `X-WC-Webhook-Signature` or `X-Hub-Signature-256`.
     * @param string|NotGiven $to Who gets the message: a phone number, a group, or a place such as `{{customer.phone}}`. A place gives a phone number with its country code, and never a group.
     * @return Incoming
     */
    public function update(string $device, string $id, array|NotGiven $content = NotGiven::Value, bool|NotGiven $important = NotGiven::Value, string|null|NotGiven $name = NotGiven::Value, string|null|NotGiven $once_by = NotGiven::Value, array|NotGiven $only_when = NotGiven::Value, string|null|NotGiven $secret = NotGiven::Value, string|null|NotGiven $signature_header = NotGiven::Value, string|NotGiven $to = NotGiven::Value, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('PATCH', '/v1/devices/{device}/incoming/{id}', get_defined_vars(), maps: ['only_when']);
    }
}
