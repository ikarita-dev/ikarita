<?php

namespace App\Models;

use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\BelongsTo;

class Seat extends Model
{
    public function stage(): BelongsTo
    {
        return $this->belongsTo(Stage::class);
    }
}
