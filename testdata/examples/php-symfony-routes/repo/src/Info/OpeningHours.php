<?php

namespace App\Info;

use Symfony\Component\HttpFoundation\JsonResponse;

/**
 * Says when the library is open.
 */
final class OpeningHours
{
    public function day(int $day): JsonResponse
    {
        return new JsonResponse(['day' => $day]);
    }

    public function check(): JsonResponse
    {
        return new JsonResponse([]);
    }
}
