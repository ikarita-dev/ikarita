<?php

namespace App\Support;

use Illuminate\Support\Facades\File;

/**
 * Reads the recipes from their files.
 */
class RecipeBook
{
    public function names(): array
    {
        return File::files(base_path('content/recipes'));
    }

    public function text(string $name): string
    {
        return file_get_contents(base_path("content/recipes/{$name}.md"));
    }

    public function units(): array
    {
        return json_decode(file_get_contents(__DIR__.'/../../resources/data/units.json'), true);
    }

    public function log(): string
    {
        return file_get_contents(storage_path('logs/laravel.log'));
    }

    public function page(): string
    {
        return file_get_contents(resource_path('views/recipes/show.blade.php'));
    }

    public function other(string $path): string
    {
        return file_get_contents($path);
    }
}
