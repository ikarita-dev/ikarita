<?php

namespace App\Models;

use Illuminate\Database\Eloquent\Relations\BelongsTo;

/**
 * One seat that a person paid for.
 */
class Ticket extends Record
{
    public function show(): BelongsTo
    {
        return $this->belongsTo(Show::class);
    }
}
