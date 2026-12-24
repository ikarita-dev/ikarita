<?php

namespace Desk;

use GuzzleHttp\Client;

/**
 * Asks the bank if a trip is paid.
 */
final class Pay
{
    private Client $client;

    public function __construct()
    {
        $this->client = new Client(['base_uri' => 'https://api.stripe.com/v1/']);
    }

    public function paid(string $id): bool
    {
        return $this->client->get('charges/'.$id)->getStatusCode() === 200;
    }
}
