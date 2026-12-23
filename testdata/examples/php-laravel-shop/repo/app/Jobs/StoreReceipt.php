<?php

namespace App\Jobs;

use Aws\S3\S3Client;
use Illuminate\Contracts\Queue\ShouldQueue;

/**
 * Keeps the PDF of a receipt in the object storage.
 */
class StoreReceipt implements ShouldQueue
{
    public function handle(S3Client $storage): void
    {
        $storage->putObject([]);
    }
}
