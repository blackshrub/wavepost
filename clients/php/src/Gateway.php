<?php

namespace WavePost;

/** The connection. It stays open, because opening a new one for every request takes time. */
final class Gateway
{
    private readonly string $url;
    private readonly \CurlHandle $line;

    public function __construct(string $url, private readonly string $key, private readonly int $timeout)
    {
        $this->url = rtrim($url, '/');
        $this->line = curl_init();
    }

    /**
     * @param array<string, mixed> $given
     * @param list<string> $maps The fields with names and values. Empty, they are sent as {} and not as [].
     */
    public function call(string $verb, string $path, array $given, bool $file = false, array $maps = []): mixed
    {
        $fields = array_filter($given, fn ($value) => $value !== NotGiven::Value);
        $key = $fields['idempotencyKey'] ?? null;
        unset($fields['idempotencyKey']);
        if ($path === '/v1/media' && $fields['file'] instanceof File) {
            return $this->upload($fields['file']);
        }
        $path = preg_replace_callback('/\{(\w+)\}/', function ($name) use (&$fields) {
            $value = $fields[$name[1]];
            unset($fields[$name[1]]);

            return rawurlencode((string) $value);
        }, $path);
        $headers = $key === null ? [] : ["Idempotency-Key: $key"];
        if ($verb === 'GET' || $verb === 'DELETE') {
            return $this->send($verb, $path . self::query($fields), null, $headers, $file);
        }
        foreach ($maps as $name) {
            if (($fields[$name] ?? null) === []) {
                $fields[$name] = new \stdClass();
            }
        }
        $headers[] = 'Content-Type: application/json';
        $body = json_encode((object) $this->stored($fields), JSON_THROW_ON_ERROR | JSON_UNESCAPED_UNICODE | JSON_PRESERVE_ZERO_FRACTION);

        return $this->send($verb, $path, $body, $headers, $file);
    }

    /** @param array<string, mixed> $fields */
    public static function query(array $fields): string
    {
        $word = fn ($value) => is_bool($value) ? ($value ? 'true' : 'false') : (string) $value;
        $asked = array_map(fn ($value) => is_array($value) ? implode(',', array_map($word, $value)) : $word($value), array_filter($fields, fn ($value) => $value !== null));

        return $asked ? '?' . http_build_query($asked) : '';
    }

    /** A connection for one request, with everything but what happens to the answer. @param list<string> $headers */
    public function prepare(\CurlHandle $line, string $verb, string $path, array $headers, int $timeout): void
    {
        curl_reset($line);
        curl_setopt_array($line, [
            CURLOPT_URL => $this->url . $path,
            CURLOPT_CUSTOMREQUEST => $verb,
            CURLOPT_HTTPHEADER => [...$headers, "Authorization: Bearer {$this->key}", 'Expect:'],
            CURLOPT_CONNECTTIMEOUT => $timeout,
            // So many seconds without a byte is a dead connection. A long upload or download may take longer.
            CURLOPT_LOW_SPEED_LIMIT => 1,
            CURLOPT_LOW_SPEED_TIME => $timeout,
        ]);
    }

    public static function error(int $status, string $content): WavePostError
    {
        $error = json_decode($content, true)['error'] ?? null;
        if (isset($error['code'], $error['message'])) {
            return new WavePostError($status, $error['code'], $error['message']);
        }

        // A proxy in front of the gateway answers with a page of its own.
        return new WavePostError($status, "HTTP_$status", substr($content, 0, 200) ?: "The answer was $status without a word");
    }

    /** Uploads every file in the input and puts its id in its place. */
    private function stored(mixed $value): mixed
    {
        if ($value instanceof File) {
            $stored = ['id' => $this->upload($value)['id']];

            return $value->path === null ? $stored : [...$stored, 'name' => basename($value->path)];
        }

        return is_array($value) ? array_map($this->stored(...), $value) : $value;
    }

    private function upload(File $file): mixed
    {
        $part = $file->path === null ? new \CURLStringFile($file->content, 'file') : new \CURLFile($file->path, null, 'file');

        return $this->send('POST', '/v1/media', ['file' => $part], [], false);
    }

    /**
     * @param string|array<string, mixed>|null $body
     * @param list<string> $headers
     */
    private function send(string $verb, string $path, string|array|null $body, array $headers, bool $file): mixed
    {
        $this->prepare($this->line, $verb, $path, $headers, $this->timeout);
        if ($body !== null) {
            curl_setopt($this->line, CURLOPT_POSTFIELDS, $body);
        }
        $stream = $file ? fopen('php://temp', 'w+') : null;
        curl_setopt($this->line, $file ? CURLOPT_FILE : CURLOPT_RETURNTRANSFER, $stream ?? true);
        $content = curl_exec($this->line);
        if ($content === false) {
            throw new \RuntimeException('No answer from the gateway: ' . curl_error($this->line));
        }
        $status = curl_getinfo($this->line, CURLINFO_RESPONSE_CODE);
        if ($stream) {
            rewind($stream);
        }
        if ($status >= 300) {
            throw self::error($status, $stream ? stream_get_contents($stream) : $content);
        }

        return $stream ?? json_decode($content, true, flags: JSON_THROW_ON_ERROR);
    }
}
