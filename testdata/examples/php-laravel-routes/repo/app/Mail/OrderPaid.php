<?php

namespace App\Mail;

use App\Models\Order;
use Illuminate\Mail\Mailable;
use Illuminate\Mail\Mailables\Content;

/**
 * The receipt that a customer gets after the payment.
 */
class OrderPaid extends Mailable
{
    public function __construct(public Order $order)
    {
    }

    public function content(): Content
    {
        return new Content(view: 'mail.paid', text: 'mail.paid-text');
    }
}
