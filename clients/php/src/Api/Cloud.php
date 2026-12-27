<?php
// Made by clients/make.mjs from /v1/openapi.json. Do not change it by hand.

namespace WavePost\Api;

use WavePost\{File, Gateway, NotGiven, Types};

/**
 * @phpstan-import-type CloudAccount from Types
 * @phpstan-import-type CloudFlow from Types
 * @phpstan-import-type CloudFlowPage from Types
 * @phpstan-import-type CloudMade from Types
 * @phpstan-import-type CloudMedia from Types
 * @phpstan-import-type CloudNumberPage from Types
 * @phpstan-import-type CloudQrCode from Types
 * @phpstan-import-type CloudQrCodePage from Types
 * @phpstan-import-type CloudShop from Types
 * @phpstan-import-type CloudTemplate from Types
 * @phpstan-import-type CloudTemplatePage from Types
 * @phpstan-import-type CloudToken from Types
 * @phpstan-import-type CodeBy from Types
 * @phpstan-import-type Done from Types
 * @phpstan-import-type FlowEndpoint from Types
 * @phpstan-import-type GraphVerb from Types
 * @phpstan-import-type Media from Types
 */
final class Cloud
{
    public function __construct(private readonly Gateway $gateway)
    {
    }

    /**
     * Read what Meta counted for the official account: messages, conversations, costs or templates.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param 'messages'|'conversations'|'pricing'|'templates' $about What to count: messages, conversations or templates.
     * @param int $end Unix time in seconds.
     * @param int $start Unix time in seconds.
     * @param string|null|NotGiven $granularity `DAY` when left out. Messages also know `HALF_HOUR` and `MONTH`, the others `HALF_HOUR`, `DAILY` and `MONTHLY`.
     * @param list<string>|NotGiven $templates Meta's ids of the templates to count, at most 10.
     * @return mixed
     */
    public function analytics(string $device, string $about, int $end, int $start, string|null|NotGiven $granularity = NotGiven::Value, array|NotGiven $templates = NotGiven::Value): mixed
    {
        return $this->gateway->call('GET', '/v1/devices/{device}/cloud/analytics', get_defined_vars());
    }

    /**
     * Change the name, the categories or the endpoint of a form.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $flow Meta's id of the flow, from `cloud.flows`.
     * @param list<string>|null|NotGiven $categories The new kinds of the flow, such as `SIGN_UP` or `SURVEY`.
     * @param string|null|NotGiven $endpoint_uri Where phones ask for the next screen.
     * @param string|null|NotGiven $name The new name of the flow.
     * @return Done
     */
    public function changeFlow(string $device, string $flow, array|null|NotGiven $categories = NotGiven::Value, string|null|NotGiven $endpoint_uri = NotGiven::Value, string|null|NotGiven $name = NotGiven::Value, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('PATCH', '/v1/devices/{device}/cloud/flows/{flow}', get_defined_vars());
    }

    /**
     * Change the text behind a QR code. What is printed already goes on working.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $code The code, from `cloud.qr_codes`.
     * @param string $text The new text. The printed code goes on working.
     * @return CloudQrCode
     */
    public function changeQrCode(string $device, string $code, string $text, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('PATCH', '/v1/devices/{device}/cloud/qr-codes/{code}', get_defined_vars());
    }

    /**
     * Show or hide the catalog and the cart of an official number.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param bool|null|NotGiven $is_cart_enabled People can put products into a cart.
     * @param bool|null|NotGiven $is_catalog_visible People see the catalog on the profile.
     * @return Done
     */
    public function changeShop(string $device, bool|null|NotGiven $is_cart_enabled = NotGiven::Value, bool|null|NotGiven $is_catalog_visible = NotGiven::Value, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('PATCH', '/v1/devices/{device}/cloud/shop', get_defined_vars());
    }

    /**
     * Change a message template at Meta. It has to be approved again.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $template Meta's id of the template, from `cloud.templates`.
     * @param string|null|NotGiven $category `MARKETING`, `UTILITY` or `AUTHENTICATION`.
     * @param list<mixed>|null|NotGiven $components All its parts, also those that stay the same.
     * @return Done
     */
    public function changeTemplate(string $device, string $template, string|null|NotGiven $category = NotGiven::Value, array|null|NotGiven $components = NotGiven::Value, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('PATCH', '/v1/devices/{device}/cloud/templates/{template}', get_defined_vars());
    }

    /**
     * Put a device on the official WhatsApp API of Meta in place of a linked phone. Sending, webhooks, bots and Chatwoot stay the same.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $account_id The id of the WhatsApp Business account that the number belongs to.
     * @param string $app_secret The secret of your app at Meta. It proves that a webhook really comes from Meta.
     * @param string $phone_number_id Meta's id of the phone number, a long number that is not the phone number itself.
     * @param string $token The access token of a system user, with the rights `whatsapp_business_messaging` and `whatsapp_business_management`. Nothing shows it again.
     * @param string|null|NotGiven $catalog_id The id of the catalog whose products this number shows.
     * @param string|null|NotGiven $gateway Where Meta reaches this gateway, such as `https://whatsapp.example.com`. With it, WavePost points the webhook of the number here by itself, and you change nothing in Meta's dashboard.
     * @param string|null|NotGiven $server Another address for Meta's API, for a proxy of your own or for tests.
     * @param string|null|NotGiven $version The version of Meta's API, such as `v27.0`. The newest one that this WavePost knows when left out.
     * @return CloudAccount
     */
    public function connect(string $device, string $account_id, string $app_secret, string $phone_number_id, string $token, string|null|NotGiven $catalog_id = NotGiven::Value, string|null|NotGiven $gateway = NotGiven::Value, string|null|NotGiven $server = NotGiven::Value, string|null|NotGiven $version = NotGiven::Value, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('PUT', '/v1/devices/{device}/cloud', get_defined_vars());
    }

    /**
     * Copy forms from another official account of the same business into this one.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $from_account The account that has them now.
     * @param list<string>|NotGiven $names The names of the flows. All of them when left out.
     * @return mixed
     */
    public function copyFlows(string $device, string $from_account, array|NotGiven $names = NotGiven::Value, ?string $idempotencyKey = null): mixed
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/cloud/flows/copy', get_defined_vars());
    }

    /**
     * Make a new form, empty, with its screens, or as a copy of another one.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param list<string> $categories Such as `SIGN_UP`, `APPOINTMENT_BOOKING`, `CONTACT_US`, `SURVEY` or `OTHER`.
     * @param string $name What you call the flow. Customers do not see it.
     * @param string|null|NotGiven $copy_of Begin with a copy of this flow.
     * @param string|null|NotGiven $endpoint_uri Where phones ask for the next screen. `cloud.flow_endpoint` shows the address of WavePost for it.
     * @param mixed|NotGiven $json Its screens, in Meta's Flow JSON. They can come later, with `cloud.set_flow_json`.
     * @param bool|NotGiven $publish Publish it at once. Its screens have to be free of errors for that.
     * @return CloudMade
     */
    public function createFlow(string $device, array $categories, string $name, string|null|NotGiven $copy_of = NotGiven::Value, string|null|NotGiven $endpoint_uri = NotGiven::Value, mixed $json = NotGiven::Value, bool|NotGiven $publish = NotGiven::Value, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/cloud/flows', get_defined_vars());
    }

    /**
     * Make a QR code and a link that open a chat with an official number, with a text already written.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $text What stands in the chat before the person sends it.
     * @param string|null|NotGiven $picture Also give a picture: `PNG` or `SVG`. `PNG` when left out.
     * @return CloudQrCode
     */
    public function createQrCode(string $device, string $text, string|null|NotGiven $picture = NotGiven::Value, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/cloud/qr-codes', get_defined_vars());
    }

    /**
     * Hand a new message template to Meta for approval. The event `cloud.news` tells the outcome.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $category `MARKETING`, `UTILITY` or `AUTHENTICATION`.
     * @param list<mixed> $components Its parts, in Meta's own form: `[{"type": "BODY", "text": "Hi {{1}}", "example": {"body_text": [["Budi"]]}}]`.
     * @param string $language Such as `id` or `en_US`.
     * @param string $name Small letters, digits and `_`.
     * @param bool|NotGiven $allow_category_change Let Meta put it into another category in place of refusing it.
     * @param string|null|NotGiven $parameter_format `NAMED` when the fields have names, such as `{{order}}`. Numbers, such as `{{1}}`, when left out.
     * @return CloudMade
     */
    public function createTemplate(string $device, string $category, array $components, string $language, string $name, bool|NotGiven $allow_category_change = NotGiven::Value, string|null|NotGiven $parameter_format = NotGiven::Value, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/cloud/templates', get_defined_vars());
    }

    /**
     * Delete a form that was never published.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $flow Meta's id of the flow, from `cloud.flows`.
     * @return Done
     */
    public function deleteFlow(string $device, string $flow, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('DELETE', '/v1/devices/{device}/cloud/flows/{flow}', get_defined_vars());
    }

    /**
     * Delete a file at Meta before its 30 days are over.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $media Meta's id of the file.
     * @return Done
     */
    public function deleteMedia(string $device, string $media, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('DELETE', '/v1/devices/{device}/cloud/media/{media}', get_defined_vars());
    }

    /**
     * Delete a QR code of an official number. The printed code stops working.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $code The code, from `cloud.qr_codes`.
     * @return Done
     */
    public function deleteQrCode(string $device, string $code, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('DELETE', '/v1/devices/{device}/cloud/qr-codes/{code}', get_defined_vars());
    }

    /**
     * Delete a message template at Meta, in one language or in all.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $name The name of the template. It goes in every language, unless you name one with `template`.
     * @param string|null|NotGiven $template Meta's id of the one language to delete.
     * @return Done
     */
    public function deleteTemplate(string $device, string $name, string|null|NotGiven $template = NotGiven::Value, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('DELETE', '/v1/devices/{device}/cloud/templates', get_defined_vars());
    }

    /**
     * Take the number off the official API at Meta, to use it in the WhatsApp app again.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @return Done
     */
    public function deregister(string $device, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/cloud/deregister', get_defined_vars());
    }

    /**
     * Take a device off the official API. Its chats stay, and it can be linked to a phone afterwards.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @return Done
     */
    public function disconnect(string $device, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('DELETE', '/v1/devices/{device}/cloud', get_defined_vars());
    }

    /**
     * Read one form, what is wrong with it, and a link that shows it in a browser.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $flow Meta's id of the flow, from `cloud.flows`.
     * @return CloudFlow
     */
    public function flow(string $device, string $flow): array
    {
        return $this->gateway->call('GET', '/v1/devices/{device}/cloud/flows/{flow}', get_defined_vars());
    }

    /**
     * Read the address where phones ask for the next screen of a form, and whether Meta has the key for it.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @return FlowEndpoint
     */
    public function flowEndpoint(string $device): array
    {
        return $this->gateway->call('GET', '/v1/devices/{device}/cloud/flow-endpoint', get_defined_vars());
    }

    /**
     * Read the screens of a form, in Meta's Flow JSON.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $flow Meta's id of the flow, from `cloud.flows`.
     * @return mixed
     */
    public function flowJson(string $device, string $flow): mixed
    {
        return $this->gateway->call('GET', '/v1/devices/{device}/cloud/flows/{flow}/json', get_defined_vars());
    }

    /**
     * Read how the endpoint of a form does: requests, errors and how long an answer takes.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $flow Meta's id of the flow, from `cloud.flows`.
     * @param 'request_count'|'request_error'|'request_error_rate'|'request_latency_seconds_ceil'|'availability' $metric Which figure to read.
     * @param string $since The first day, as `2026-12-01`.
     * @param string $until The last day, as `2026-12-31`.
     * @param string|null|NotGiven $granularity `DAY` when left out, or `HOUR` or `LIFETIME`.
     * @return mixed
     */
    public function flowMetrics(string $device, string $flow, string $metric, string $since, string $until, string|null|NotGiven $granularity = NotGiven::Value): mixed
    {
        return $this->gateway->call('GET', '/v1/devices/{device}/cloud/flows/{flow}/metrics', get_defined_vars());
    }

    /**
     * List the forms (WhatsApp Flows) of the official account.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string|null|NotGiven $after Goes on after an earlier page.
     * @param int|null|NotGiven $limit At most this many, 100 when left out.
     * @return CloudFlowPage
     */
    public function flows(string $device, string|null|NotGiven $after = NotGiven::Value, int|null|NotGiven $limit = NotGiven::Value): array
    {
        return $this->gateway->call('GET', '/v1/devices/{device}/cloud/flows', get_defined_vars());
    }

    /**
     * Read the official account of a device: the number as Meta sees it, its quality, and what is still to be done.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @return CloudAccount
     */
    public function get(string $device): array
    {
        return $this->gateway->call('GET', '/v1/devices/{device}/cloud', get_defined_vars());
    }

    /**
     * Ask Meta's API anything else with the token of a device: users, credit lines, business details, and what is new there.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param GraphVerb $method The verb of the request.
     * @param string $path The path below the version. `{number}`, `{account}` and `{catalog}` stand for the ids of this device, as in `{account}/assigned_users`.
     * @param mixed|NotGiven $body The JSON to send.
     * @param array<string, string>|NotGiven $query What stands behind the question mark.
     * @return mixed
     */
    public function graph(string $device, string $method, string $path, mixed $body = NotGiven::Value, array|NotGiven $query = NotGiven::Value, ?string $idempotencyKey = null): mixed
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/cloud/graph', get_defined_vars(), maps: ['query']);
    }

    /**
     * Read what Meta knows about a file it keeps.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $media Meta's id of the file.
     * @return CloudMedia
     */
    public function media(string $device, string $media): array
    {
        return $this->gateway->call('GET', '/v1/devices/{device}/cloud/media/{media}', get_defined_vars());
    }

    /**
     * Download a file that Meta keeps. The files of messages are here already.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $media Meta's id of the file.
     * @return resource An open stream with the file
     */
    public function mediaFile(string $device, string $media)
    {
        return $this->gateway->call('GET', '/v1/devices/{device}/cloud/media/{media}/file', get_defined_vars(), file: true);
    }

    /**
     * List all phone numbers of the official account.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string|null|NotGiven $after Goes on after an earlier page.
     * @param int|null|NotGiven $limit At most this many, 100 when left out.
     * @return CloudNumberPage
     */
    public function numbers(string $device, string|null|NotGiven $after = NotGiven::Value, int|null|NotGiven $limit = NotGiven::Value): array
    {
        return $this->gateway->call('GET', '/v1/devices/{device}/cloud/numbers', get_defined_vars());
    }

    /**
     * Publish a form, so that it can be sent. Its screens cannot be changed afterwards.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $flow Meta's id of the flow, from `cloud.flows`.
     * @return Done
     */
    public function publishFlow(string $device, string $flow, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/cloud/flows/{flow}/publish', get_defined_vars());
    }

    /**
     * Read one QR code of an official number.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $code The code, from `cloud.qr_codes`.
     * @return CloudQrCode
     */
    public function qrCode(string $device, string $code): array
    {
        return $this->gateway->call('GET', '/v1/devices/{device}/cloud/qr-codes/{code}', get_defined_vars());
    }

    /**
     * List the QR codes of an official number that open a chat with a text already written.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string|null|NotGiven $after Goes on after an earlier page.
     * @param int|null|NotGiven $limit At most this many, 100 when left out.
     * @return CloudQrCodePage
     */
    public function qrCodes(string $device, string|null|NotGiven $after = NotGiven::Value, int|null|NotGiven $limit = NotGiven::Value): array
    {
        return $this->gateway->call('GET', '/v1/devices/{device}/cloud/qr-codes', get_defined_vars());
    }

    /**
     * Register the number for the official API, or once more after it was moved. Without this, it cannot send.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $pin 6 digits. Meta asks for them whenever this number is registered again.
     * @return Done
     */
    public function register(string $device, string $pin, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/cloud/register', get_defined_vars());
    }

    /**
     * Let Meta send a code to the number, by SMS or by voice, to prove that it is yours.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param CodeBy $by Whether the code comes by SMS or in a call.
     * @param string $language The language of the message or the voice, such as `id` or `en_US`.
     * @return Done
     */
    public function requestCode(string $device, string $by, string $language, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/cloud/request-code', get_defined_vars());
    }

    /**
     * Retire a published form for good. Forms that were sent already cannot be opened any more.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $flow Meta's id of the flow, from `cloud.flows`.
     * @return Done
     */
    public function retireFlow(string $device, string $flow, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/cloud/flows/{flow}/retire', get_defined_vars());
    }

    /**
     * Let WavePost open the sealed questions of forms and ask your own address for the next screen. It makes the key and gives it to Meta.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string|null|NotGiven $forward_url Your address that says which screen comes next. It gets what the person filled in as JSON, and answers with `{"screen": "...", "data": {...}}`. Without it, this only answers Meta's checks.
     * @param string|null|NotGiven $private_key Your own RSA key of 2048 bits or more, as `openssl genpkey` writes it. One is made here when left out, and then it never leaves this server.
     * @return FlowEndpoint
     */
    public function setFlowEndpoint(string $device, string|null|NotGiven $forward_url = NotGiven::Value, string|null|NotGiven $private_key = NotGiven::Value, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('PUT', '/v1/devices/{device}/cloud/flow-endpoint', get_defined_vars());
    }

    /**
     * Replace the screens of a form that is not published. The answer lists what is wrong with them.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $flow Meta's id of the flow, from `cloud.flows`.
     * @param mixed $json All its screens, in Meta's Flow JSON.
     * @return CloudMade
     */
    public function setFlowJson(string $device, string $flow, mixed $json, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('PUT', '/v1/devices/{device}/cloud/flows/{flow}/json', get_defined_vars());
    }

    /**
     * Set the PIN that Meta asks for when this number is registered again.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $pin 6 digits. Meta asks for them whenever this number is registered again.
     * @return Done
     */
    public function setPin(string $device, string $pin, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('PUT', '/v1/devices/{device}/cloud/pin', get_defined_vars());
    }

    /**
     * Read whether people see the catalog and the cart of an official number.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @return CloudShop
     */
    public function shop(string $device): array
    {
        return $this->gateway->call('GET', '/v1/devices/{device}/cloud/shop', get_defined_vars());
    }

    /**
     * Turn the code of Meta's sign-up window (Embedded Signup) into a token for `cloud.connect`.
     *
     * @param string $app_id The id of your app at Meta.
     * @param string $app_secret The secret of your app at Meta.
     * @param string $code The code that the sign-up window of Meta gave to your page. It works for 30 seconds.
     * @param string|null|NotGiven $server Another address for Meta's API, for a proxy of your own or for tests.
     * @return CloudToken
     */
    public function signUp(string $app_id, string $app_secret, string $code, string|null|NotGiven $server = NotGiven::Value, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/cloud/sign-up', get_defined_vars());
    }

    /**
     * Read one message template at Meta.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $template Meta's id of the template, from `cloud.templates`.
     * @return CloudTemplate
     */
    public function template(string $device, string $template): array
    {
        return $this->gateway->call('GET', '/v1/devices/{device}/cloud/templates/{template}', get_defined_vars());
    }

    /**
     * List the message templates at Meta and whether they are approved.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string|null|NotGiven $after Goes on after an earlier page.
     * @param string|null|NotGiven $category `MARKETING`, `UTILITY` or `AUTHENTICATION`.
     * @param string|null|NotGiven $language Such as `id` or `en_US`.
     * @param int|null|NotGiven $limit At most this many, 100 when left out.
     * @param string|null|NotGiven $name Only the templates of this name.
     * @param string|null|NotGiven $status Such as `APPROVED`, `PENDING` or `REJECTED`.
     * @return CloudTemplatePage
     */
    public function templates(string $device, string|null|NotGiven $after = NotGiven::Value, string|null|NotGiven $category = NotGiven::Value, string|null|NotGiven $language = NotGiven::Value, int|null|NotGiven $limit = NotGiven::Value, string|null|NotGiven $name = NotGiven::Value, string|null|NotGiven $status = NotGiven::Value): array
    {
        return $this->gateway->call('GET', '/v1/devices/{device}/cloud/templates', get_defined_vars());
    }

    /**
     * Ask Meta what the token of a device may do and until when it works.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @return mixed
     */
    public function token(string $device): mixed
    {
        return $this->gateway->call('GET', '/v1/devices/{device}/cloud/token', get_defined_vars());
    }

    /**
     * Put a file with Meta for 30 days, to name it in a template by its id. Other messages upload their files by themselves.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param Media $file
     * @return CloudMedia
     */
    public function uploadMedia(string $device, array|File $file, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/cloud/media', get_defined_vars());
    }

    /**
     * Prove that the number is yours with the code that came by SMS or by voice.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $code The digits that came by SMS or by voice.
     * @return Done
     */
    public function verifyCode(string $device, string $code, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/cloud/verify-code', get_defined_vars());
    }
}
