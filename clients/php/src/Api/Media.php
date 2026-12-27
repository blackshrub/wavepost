<?php
// Made by clients/make.mjs from /v1/openapi.json. Do not change it by hand.

namespace WavePost\Api;

use WavePost\{File, Gateway, NotGiven, Types};

/**
 * @phpstan-import-type Done from Types
 * @phpstan-import-type Fit from Types
 * @phpstan-import-type Media from Types
 * @phpstan-import-type Ready from Types
 * @phpstan-import-type Stored from Types
 */
final class Media
{
    public function __construct(private readonly Gateway $gateway)
    {
    }

    /**
     * Make a file fit for WhatsApp without sending it, such as any sound into a voice message. `server.info` says whether sound and video work here.
     *
     * @param Media $file
     * @param Fit $to
     * @return Ready
     */
    public function convert(array|File $file, string $to, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/media/convert', get_defined_vars());
    }

    /**
     * Delete a stored file for good. The messages that hold it stay, without it.
     *
     * @param string $id The id of the stored file, from `media.upload` or from a message.
     * @return Done
     */
    public function delete(string $id, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('DELETE', '/v1/media/{id}', get_defined_vars());
    }

    /**
     * Download a stored file.
     *
     * @param string $id The id of the stored file, from `media.upload` or from a message.
     * @return resource An open stream with the file
     */
    public function get(string $id)
    {
        return $this->gateway->call('GET', '/v1/media/{id}', get_defined_vars(), file: true);
    }

    /**
     * Store a file once and use its id in later requests.
     *
     * @param Media $file
     * @return Stored
     */
    public function upload(array|File $file, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/media', get_defined_vars());
    }
}
