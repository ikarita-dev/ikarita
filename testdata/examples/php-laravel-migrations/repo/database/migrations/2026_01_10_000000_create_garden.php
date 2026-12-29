<?php

use Illuminate\Database\Migrations\Migration;
use Illuminate\Database\Schema\Blueprint;
use Illuminate\Support\Facades\Schema;

return new class extends Migration
{
    public function up(): void
    {
        // The beds have a number on a small sign.
        Schema::create('beds', function (Blueprint $table) {
            $table->id();
            $table->unsignedInteger('number');
        });

        Schema::create('pickings', function (Blueprint $table) {
            $table->id();
            $table->foreignId('bed_id')->constrained();
            $table->unsignedInteger('grams');
        });
    }

    public function down(): void
    {
        Schema::dropIfExists('pickings');
        Schema::dropIfExists('beds');
    }
};
