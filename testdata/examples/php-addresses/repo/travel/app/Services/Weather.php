<?php

namespace App\Services;

class Weather
{
    public function __construct(private string $region)
    {
    }

    public function today(): string|false
    {
        $call = curl_init();
        curl_setopt($call, CURLOPT_URL, 'https://weather.acme.io/today');
        curl_exec($call);

        return file_get_contents('https://'.$this->region.'.acme.io/now');
    }

    public function guide(): string|false
    {
        return file_get_contents(env('GUIDE_URL', 'http://127.0.0.1:4100/guide'));
    }
}
