<?php

namespace App;

use App\Message\CountBikes;
use Symfony\Component\Messenger\Message\RedispatchMessage;
use Symfony\Component\Scheduler\Attribute\AsSchedule;
use Symfony\Component\Scheduler\RecurringMessage;
use Symfony\Component\Scheduler\Schedule;
use Symfony\Component\Scheduler\ScheduleProviderInterface;

#[AsSchedule]
final class MainSchedule implements ScheduleProviderInterface
{
    public function __construct(private string $often)
    {
    }

    public function getSchedule(): Schedule
    {
        return (new Schedule())->add(
            RecurringMessage::every('10 minutes', new CountBikes()),
            RecurringMessage::cron('0 5 * * 1', new RedispatchMessage(new CountBikes(), 'async')),
            RecurringMessage::every($this->often, new CountBikes()),
        );
    }
}
