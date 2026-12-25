<?php

namespace App\Models;

use Illuminate\Database\Eloquent\Relations\HasMany;
use Illuminate\Foundation\Auth\User as Authenticatable;

class User extends Authenticatable
{
    public function tickets(): HasMany
    {
        return $this->hasMany(Ticket::class);
    }
}
