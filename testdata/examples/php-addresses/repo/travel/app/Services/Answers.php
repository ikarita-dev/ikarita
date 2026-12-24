<?php

namespace App\Services;

use Illuminate\Support\Facades\Http;

/**
 * Answers the questions of a traveller with a model.
 */
class Answers
{
    private const BASE = 'https://api.openai.com/v1';

    public function ask(string $question): string
    {
        return Http::withToken('x')
            ->post(self::BASE.'/responses', ['input' => $question])
            ->body();
    }

    public function help(): string
    {
        return 'https://platform.openai.com/docs';
    }
}
