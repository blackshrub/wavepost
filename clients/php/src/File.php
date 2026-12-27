<?php

namespace WavePost;

/** A file that is uploaded by itself. Give it wherever a file is asked for. */
final class File
{
    private function __construct(public readonly ?string $path, public readonly string $content)
    {
    }

    public static function path(string $path): self
    {
        return new self($path, '');
    }

    public static function content(string $content): self
    {
        return new self(null, $content);
    }
}
