<?php
// Made by clients/make.mjs from /v1/openapi.json. Do not change it by hand.

namespace WavePost\Api;

use WavePost\{File, Gateway, NotGiven, Types};

/**
 * @phpstan-import-type Done from Types
 * @phpstan-import-type Message from Types
 * @phpstan-import-type Template from Types
 */
final class Templates
{
    public function __construct(private readonly Gateway $gateway)
    {
    }

    /**
     * Delete a template.
     *
     * @param string $id The id of the template. You choose it when you save one.
     * @return Done
     */
    public function delete(string $id, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('DELETE', '/v1/templates/{id}', get_defined_vars());
    }

    /**
     * Read one template.
     *
     * @param string $id The id of the template. You choose it when you save one.
     * @return Template
     */
    public function get(string $id): array
    {
        return $this->gateway->call('GET', '/v1/templates/{id}', get_defined_vars());
    }

    /**
     * List the templates.
     *
     * @return list<Template>
     */
    public function list(): array
    {
        return $this->gateway->call('GET', '/v1/templates', get_defined_vars());
    }

    /**
     * Keep a message with places to fill in, such as `Hi {{name}}`.
     *
     * @param string $id Your own name for it, such as `welcome`.
     * @param array{link_preview?: bool, text: string, type: 'text'}|array{description?: string|null, picture?: array{base64?: string|null, id?: string|null, mime?: string|null, name?: string|null, url?: string|null}|null, text?: string|null, title?: string|null, type: 'link', url: string}|array{caption?: string|null, compress?: bool, file: array{base64?: string|null, id?: string|null, mime?: string|null, name?: string|null, url?: string|null}, type: 'image', view_once?: bool}|array{caption?: string|null, compress?: bool, file: array{base64?: string|null, id?: string|null, mime?: string|null, name?: string|null, url?: string|null}, type: 'video', view_once?: bool}|array{caption?: string|null, file: array{base64?: string|null, id?: string|null, mime?: string|null, name?: string|null, url?: string|null}, type: 'gif'}|array{file: array{base64?: string|null, id?: string|null, mime?: string|null, name?: string|null, url?: string|null}, type: 'video_note'}|array{file: array{base64?: string|null, id?: string|null, mime?: string|null, name?: string|null, url?: string|null}, type: 'voice', view_once?: bool}|array{file: array{base64?: string|null, id?: string|null, mime?: string|null, name?: string|null, url?: string|null}, type: 'audio'}|array{caption?: string|null, file: array{base64?: string|null, id?: string|null, mime?: string|null, name?: string|null, url?: string|null}, type: 'document'}|array{file: array{base64?: string|null, id?: string|null, mime?: string|null, name?: string|null, url?: string|null}, type: 'sticker'}|array{address?: string|null, latitude: float, longitude: float, name?: string|null, picture?: array{base64?: string|null, id?: string|null, mime?: string|null, name?: string|null, url?: string|null}|null, type: 'location', url?: string|null}|array{accuracy_meters?: int|null, caption?: string|null, heading?: int|null, latitude: float, longitude: float, picture?: array{base64?: string|null, id?: string|null, mime?: string|null, name?: string|null, url?: string|null}|null, sequence?: int, speed?: float|null, type: 'live_location'}|array{contacts: list<array{email?: string|null, name: string, organization?: string|null, phone?: string|null, url?: string|null, vcard?: string|null}>, type: 'contacts'}|array{choices?: int, ends_at?: int|null, hidden_voters?: bool, options: list<string>, question: string, type: 'poll'}|array{correct: string, options: list<string>, question: string, type: 'quiz'}|array{canceled?: bool, description?: string|null, ends_at?: int|null, extra_guests?: bool, join_link?: string|null, name: string, place?: array{address?: string|null, latitude: float, longitude: float, name?: string|null}|null, starts_at: int, type: 'event'}|array{button: string, footer?: string|null, sections: list<array{rows: list<array{description?: string|null, id: string, title: string}>, title?: string}>, text: string, title?: string|null, type: 'list'}|array{buttons: list<array{id: string, text: string, type: 'reply'}|array{text: string, type: 'url', url: string}|array{phone: string, text: string, type: 'call'}|array{code: string, text: string, type: 'copy'}|array{key: string, key_type: 'cpf'|'cnpj'|'email'|'phone'|'random', name: string, type: 'pix'}|array{name: string, params: mixed, type: 'other'}>, file?: array{base64?: string|null, id?: string|null, mime?: string|null, name?: string|null, url?: string|null}|null, footer?: string|null, text: string, title?: string|null, type: 'buttons'}|array{cards: list<array{buttons: list<array{id: string, text: string, type: 'reply'}|array{text: string, type: 'url', url: string}|array{phone: string, text: string, type: 'call'}|array{code: string, text: string, type: 'copy'}|array{key: string, key_type: 'cpf'|'cnpj'|'email'|'phone'|'random', name: string, type: 'pix'}|array{name: string, params: mixed, type: 'other'}>, file: array{base64?: string|null, id?: string|null, mime?: string|null, name?: string|null, url?: string|null}, footer?: string|null, text: string, title?: string}>, footer?: string|null, text: string, type: 'carousel'}|array{currency?: string|null, description?: string|null, file?: array{base64?: string|null, id?: string|null, mime?: string|null, name?: string|null, url?: string|null}|null, footer?: string|null, owner: string, price?: float|null, product_id: string, sale_price?: float|null, text?: string|null, title: string, type: 'product', url?: string|null}|array{button: string, footer?: string|null, owner: string, sections: list<array{products: list<string>, title?: string}>, text: string, title?: string|null, type: 'products'}|array{description?: string|null, file?: array{base64?: string|null, id?: string|null, mime?: string|null, name?: string|null, url?: string|null}|null, footer?: string|null, owner: string, text?: string|null, title: string, type: 'catalog'}|array{currency?: string|null, items?: int|null, order: string, seller?: string|null, text?: string|null, title?: string|null, token: string, total_1000?: int|null, type: 'order'}|array{bill: array{currency: string, digital?: bool, discount?: float|null, items: list<array{code?: string|null, name: string, price: float, quantity?: int, sale_price?: float|null}>, pay?: list<array{key: string, key_type: 'cpf'|'cnpj'|'email'|'phone'|'random', name: string, type: 'pix'}|array{code: string, key: string, key_type: 'cpf'|'cnpj'|'email'|'phone'|'random', name: string, type: 'pix_code'}|array{type: 'link', url: string}|array{number: string, type: 'boleto'}|array{settings: mixed, type: 'other'}>, reference: string, shipping?: float|null, tax?: float|null}, file?: array{base64?: string|null, id?: string|null, mime?: string|null, name?: string|null, url?: string|null}|null, footer?: string|null, text: string, type: 'bill'}|array{footer?: string|null, note?: string|null, reference: string, status: 'pending'|'processing'|'partially_shipped'|'shipped'|'completed'|'canceled', text: string, type: 'order_status'}|array{file: array{base64?: string|null, id?: string|null, mime?: string|null, name?: string|null, url?: string|null}, note?: string|null, token?: string|null, type: 'invoice'}|array{amount: float, currency: string, expires_at?: int|null, note?: string|null, type: 'payment_request'}|array{canceled?: bool, starts_at: int, title: string, type: 'scheduled_call', video?: bool}|array{caption?: string|null, channel: string, name: string, picture?: array{base64?: string|null, id?: string|null, mime?: string|null, name?: string|null, url?: string|null}|null, type: 'channel_invite'}|array{message: mixed, type: 'raw'}|array{caption?: string|null, code: string, expires_at?: int|null, group: string, name: string, type: 'group_invite'}|array{caption?: string|null, channel: string, expires_at?: int|null, name: string, type: 'channel_admin_invite'}|array{items: list<array{caption?: string|null, file: array{base64?: string|null, id?: string|null, mime?: string|null, name?: string|null, url?: string|null}}>, type: 'album'}|array{type: 'phone_request'}|array{footer?: string|null, text: string, type: 'location_request'}|array{components?: list<mixed>, language: string, name: string, type: 'template'}|array{button: string, data?: mixed, draft?: bool, flow: string, footer?: string|null, screen?: string|null, text: string, title?: string|null, token?: string|null, type: 'flow'}|array{kind: string, text?: string|null, type: 'other'}|array{reason: string, type: 'unreadable'}|array{description?: string|null, from?: string, id: string, text: string, type: 'choice'} $content Any kind of message. Its texts may hold places such as `{{name}}`.
     * @return Template
     */
    public function save(string $id, array $content, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('PUT', '/v1/templates/{id}', get_defined_vars());
    }

    /**
     * Send a template with its places filled in.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $template The id of the template.
     * @param string $to Who gets a message: a phone number with country code, a username such as `@demo`, or the address of a group or channel.
     * @param mixed|NotGiven $metadata Your own data about the message.
     * @param int|null|NotGiven $send_at Unix time in seconds. Sent now when left out.
     * @param array<string, string>|NotGiven $variables What stands in its open places, each by its name.
     * @return Message
     */
    public function send(string $device, string $template, string $to, mixed $metadata = NotGiven::Value, int|null|NotGiven $send_at = NotGiven::Value, array|NotGiven $variables = NotGiven::Value, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/templates/{template}/send', get_defined_vars(), maps: ['variables']);
    }
}
