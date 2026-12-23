<?php

namespace App;

/** Keeps the positions of the ships for one minute. */
final class Cache
{
    public function __construct(private \Redis $redis, #[Autowire(env: 'REDIS_URL')] private string $url)
    {
    }
}
