<?php

namespace App\MessageHandler;

use App\Message\CountBikes;
use Symfony\Component\Messenger\Attribute\AsMessageHandler;

#[AsMessageHandler]
final class CountBikesHandler
{
    public function __invoke(CountBikes $message): void
    {
    }
}
