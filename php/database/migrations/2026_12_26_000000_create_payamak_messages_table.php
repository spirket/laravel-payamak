<?php

use Illuminate\Database\Migrations\Migration;
use Illuminate\Database\Schema\Blueprint;
use Illuminate\Support\Facades\Schema;

return new class extends Migration
{
    public function up(): void
    {
        Schema::create('payamak_messages', function (Blueprint $table) {
            $table->id();
            $table->string('to');
            $table->text('text')->nullable();
            $table->string('template')->nullable();
            $table->text('vars')->nullable();
            $table->string('status');
            $table->string('provider')->nullable();
            $table->string('provider_id')->nullable();
            $table->text('error')->nullable();
            $table->timestamp('created_at')->index();
        });
    }

    public function down(): void
    {
        Schema::dropIfExists('payamak_messages');
    }
};
