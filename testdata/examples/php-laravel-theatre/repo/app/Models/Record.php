<?php

namespace App\Models;

use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\MorphMany;

/**
 * What each thing of the theatre has: a history.
 */
abstract class Record extends Model
{
    public function entries(): MorphMany
    {
        $entries = $this->morphMany(LogEntry::class, 'record');

        return $this->newestFirst($entries);
    }

    public function log(string $what): void
    {
        $this->entries()->create(['what' => $what]);
        $this->touch();
    }

    private function newestFirst(MorphMany $query): MorphMany
    {
        return $query->orderByDesc('id');
    }
}
