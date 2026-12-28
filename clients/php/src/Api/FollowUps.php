<?php
// Made by clients/make.mjs from /v1/openapi.json. Do not change it by hand.

namespace WavePost\Api;

use WavePost\{File, Gateway, NotGiven, Types};

/**
 * @phpstan-import-type Done from Types
 * @phpstan-import-type Ended from Types
 * @phpstan-import-type FollowUp from Types
 * @phpstan-import-type FollowUpPerson from Types
 * @phpstan-import-type FollowUpStarted from Types
 * @phpstan-import-type FollowUpStep from Types
 */
final class FollowUps
{
    public function __construct(private readonly Gateway $gateway)
    {
    }

    /**
     * Write a follow-up: a few messages that go out one after the other until the person answers.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $name What you call the follow-up in lists.
     * @param list<FollowUpStep> $steps 1 to 20 messages, in their order.
     * @return FollowUp
     */
    public function create(string $device, string $name, array $steps, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/follow-ups', get_defined_vars());
    }

    /**
     * Delete a follow-up. Nobody gets the rest of it.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $id The id of the follow-up, from `follow_ups.list`.
     * @return Done
     */
    public function delete(string $device, string $id, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('DELETE', '/v1/devices/{device}/follow-ups/{id}', get_defined_vars());
    }

    /**
     * Read one follow-up.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $id The id of the follow-up, from `follow_ups.list`.
     * @return FollowUp
     */
    public function get(string $device, string $id): array
    {
        return $this->gateway->call('GET', '/v1/devices/{device}/follow-ups/{id}', get_defined_vars());
    }

    /**
     * List the follow-ups with how many people answered.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @return list<FollowUp>
     */
    public function list(string $device): array
    {
        return $this->gateway->call('GET', '/v1/devices/{device}/follow-ups', get_defined_vars());
    }

    /**
     * List the people of a follow-up and where each one stands, newest first.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $id The id of the follow-up, from `follow_ups.list`.
     * @param int|null|NotGiven $before The `n` of the last one you have, for the next page.
     * @param int|null|NotGiven $limit 1 to 500, 100 when left out.
     * @param string|null|NotGiven $status Only people in this state: `waiting`, `answered`, `completed`, `stopped`, `opted_out` or `failed`.
     * @return list<FollowUpPerson>
     */
    public function people(string $device, string $id, int|null|NotGiven $before = NotGiven::Value, int|null|NotGiven $limit = NotGiven::Value, string|null|NotGiven $status = NotGiven::Value): array
    {
        return $this->gateway->call('GET', '/v1/devices/{device}/follow-ups/{id}/people', get_defined_vars());
    }

    /**
     * Start a follow-up for one or more people. It ends for each as soon as they answer.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $id The id of the follow-up, from `follow_ups.list`.
     * @param list<array{to: string, variables?: array<string, string>}> $people 1 to 10,000 people. `{{name}}` is filled in by itself for somebody you know by name.
     * @return FollowUpStarted
     */
    public function start(string $device, string $id, array $people, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/follow-ups/{id}/start', get_defined_vars());
    }

    /**
     * End a follow-up for some people, or for everyone who still waits.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $id The id of the follow-up, from `follow_ups.list`.
     * @param list<string>|null|NotGiven $to The people it ends for. Everyone who still waits when left out.
     * @return Ended
     */
    public function stop(string $device, string $id, array|null|NotGiven $to = NotGiven::Value, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/follow-ups/{id}/stop', get_defined_vars());
    }

    /**
     * Change a follow-up. People in the middle of it go on with the new messages.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $id
     * @param string|NotGiven $name What you call the follow-up in lists.
     * @param list<array{after_seconds: int, content: array{link_preview?: bool, text: string, type: 'text'}|array{description?: string|null, picture?: array{base64?: string|null, id?: string|null, mime?: string|null, name?: string|null, url?: string|null}|null, text?: string|null, title?: string|null, type: 'link', url: string}|array{caption?: string|null, compress?: bool, file: array{base64?: string|null, id?: string|null, mime?: string|null, name?: string|null, url?: string|null}, type: 'image', view_once?: bool}|array{caption?: string|null, compress?: bool, file: array{base64?: string|null, id?: string|null, mime?: string|null, name?: string|null, url?: string|null}, type: 'video', view_once?: bool}|array{caption?: string|null, file: array{base64?: string|null, id?: string|null, mime?: string|null, name?: string|null, url?: string|null}, type: 'gif'}|array{file: array{base64?: string|null, id?: string|null, mime?: string|null, name?: string|null, url?: string|null}, type: 'video_note'}|array{file: array{base64?: string|null, id?: string|null, mime?: string|null, name?: string|null, url?: string|null}, type: 'voice', view_once?: bool}|array{file: array{base64?: string|null, id?: string|null, mime?: string|null, name?: string|null, url?: string|null}, type: 'audio'}|array{caption?: string|null, file: array{base64?: string|null, id?: string|null, mime?: string|null, name?: string|null, url?: string|null}, type: 'document'}|array{file: array{base64?: string|null, id?: string|null, mime?: string|null, name?: string|null, url?: string|null}, type: 'sticker'}|array{address?: string|null, latitude: float, longitude: float, name?: string|null, picture?: array{base64?: string|null, id?: string|null, mime?: string|null, name?: string|null, url?: string|null}|null, type: 'location', url?: string|null}|array{accuracy_meters?: int|null, caption?: string|null, heading?: int|null, latitude: float, longitude: float, picture?: array{base64?: string|null, id?: string|null, mime?: string|null, name?: string|null, url?: string|null}|null, sequence?: int, speed?: float|null, type: 'live_location'}|array{contacts: list<array{email?: string|null, name: string, organization?: string|null, phone?: string|null, url?: string|null, vcard?: string|null}>, type: 'contacts'}|array{choices?: int, ends_at?: int|null, hidden_voters?: bool, options: list<string>, question: string, type: 'poll'}|array{correct: string, options: list<string>, question: string, type: 'quiz'}|array{canceled?: bool, description?: string|null, ends_at?: int|null, extra_guests?: bool, join_link?: string|null, name: string, place?: array{address?: string|null, latitude: float, longitude: float, name?: string|null}|null, starts_at: int, type: 'event'}|array{button: string, footer?: string|null, sections: list<array{rows: list<array{description?: string|null, id: string, title: string}>, title?: string}>, text: string, title?: string|null, type: 'list'}|array{buttons: list<array{id: string, text: string, type: 'reply'}|array{text: string, type: 'url', url: string}|array{phone: string, text: string, type: 'call'}|array{code: string, text: string, type: 'copy'}|array{key: string, key_type: 'cpf'|'cnpj'|'email'|'phone'|'random', name: string, type: 'pix'}|array{name: string, params: mixed, type: 'other'}>, file?: array{base64?: string|null, id?: string|null, mime?: string|null, name?: string|null, url?: string|null}|null, footer?: string|null, text: string, title?: string|null, type: 'buttons'}|array{cards: list<array{buttons: list<array{id: string, text: string, type: 'reply'}|array{text: string, type: 'url', url: string}|array{phone: string, text: string, type: 'call'}|array{code: string, text: string, type: 'copy'}|array{key: string, key_type: 'cpf'|'cnpj'|'email'|'phone'|'random', name: string, type: 'pix'}|array{name: string, params: mixed, type: 'other'}>, file: array{base64?: string|null, id?: string|null, mime?: string|null, name?: string|null, url?: string|null}, footer?: string|null, text: string, title?: string}>, footer?: string|null, text: string, type: 'carousel'}|array{currency?: string|null, description?: string|null, file?: array{base64?: string|null, id?: string|null, mime?: string|null, name?: string|null, url?: string|null}|null, footer?: string|null, owner: string, price?: float|null, product_id: string, sale_price?: float|null, text?: string|null, title: string, type: 'product', url?: string|null}|array{button: string, footer?: string|null, owner: string, sections: list<array{products: list<string>, title?: string}>, text: string, title?: string|null, type: 'products'}|array{description?: string|null, file?: array{base64?: string|null, id?: string|null, mime?: string|null, name?: string|null, url?: string|null}|null, footer?: string|null, owner: string, text?: string|null, title: string, type: 'catalog'}|array{currency?: string|null, items?: int|null, order: string, seller?: string|null, text?: string|null, title?: string|null, token: string, total_1000?: int|null, type: 'order'}|array{bill: array{currency: string, digital?: bool, discount?: float|null, items: list<array{code?: string|null, name: string, price: float, quantity?: int, sale_price?: float|null}>, pay?: list<array{key: string, key_type: 'cpf'|'cnpj'|'email'|'phone'|'random', name: string, type: 'pix'}|array{code: string, key: string, key_type: 'cpf'|'cnpj'|'email'|'phone'|'random', name: string, type: 'pix_code'}|array{type: 'link', url: string}|array{number: string, type: 'boleto'}|array{settings: mixed, type: 'other'}>, reference: string, shipping?: float|null, tax?: float|null}, file?: array{base64?: string|null, id?: string|null, mime?: string|null, name?: string|null, url?: string|null}|null, footer?: string|null, text: string, type: 'bill'}|array{footer?: string|null, note?: string|null, reference: string, status: 'pending'|'processing'|'partially_shipped'|'shipped'|'completed'|'canceled', text: string, type: 'order_status'}|array{file: array{base64?: string|null, id?: string|null, mime?: string|null, name?: string|null, url?: string|null}, note?: string|null, token?: string|null, type: 'invoice'}|array{amount: float, currency: string, expires_at?: int|null, note?: string|null, type: 'payment_request'}|array{canceled?: bool, starts_at: int, title: string, type: 'scheduled_call', video?: bool}|array{caption?: string|null, channel: string, name: string, picture?: array{base64?: string|null, id?: string|null, mime?: string|null, name?: string|null, url?: string|null}|null, type: 'channel_invite'}|array{message: mixed, type: 'raw'}|array{caption?: string|null, code: string, expires_at?: int|null, group: string, name: string, type: 'group_invite'}|array{caption?: string|null, channel: string, expires_at?: int|null, name: string, type: 'channel_admin_invite'}|array{items: list<array{caption?: string|null, file: array{base64?: string|null, id?: string|null, mime?: string|null, name?: string|null, url?: string|null}}>, type: 'album'}|array{type: 'phone_request'}|array{footer?: string|null, text: string, type: 'location_request'}|array{components?: list<mixed>, language: string, name: string, type: 'template'}|array{button: string, data?: mixed, draft?: bool, flow: string, footer?: string|null, screen?: string|null, text: string, title?: string|null, token?: string|null, type: 'flow'}|array{kind: string, text?: string|null, type: 'other'}|array{reason: string, type: 'unreadable'}|array{description?: string|null, from?: string, id: string, text: string, type: 'choice'}}>|NotGiven $steps 1 to 20 messages, in their order.
     * @return FollowUp
     */
    public function update(string $device, string $id, string|NotGiven $name = NotGiven::Value, array|NotGiven $steps = NotGiven::Value, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('PATCH', '/v1/devices/{device}/follow-ups/{id}', get_defined_vars());
    }
}
