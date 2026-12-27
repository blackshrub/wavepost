<?php

namespace WavePost;

/** The gateway refused or failed. `code` is a fixed word such as `DEVICE_NOT_FOUND`. */
final class WavePostError extends \RuntimeException
{
    /** @var string */
    public $code;

    public function __construct(public readonly int $status, string $code, string $message)
    {
        parent::__construct($message);
        $this->code = $code;
    }
}
