<?php

use App\Models\Setting;

function setting(string $name): ?string
{
    return Setting::query()->where('name', $name)->value('text');
}
