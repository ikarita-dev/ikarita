<?php

namespace App;

use Aws\Sqs\SqsClient;
use Mailgun\Mailgun;

/** Takes the orders from the queue. */
final class Worker
{
    public function __construct(private SqsClient $queue)
    {
    }
}
