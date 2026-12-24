"""Starts the scheduler and keeps it running."""
from apscheduler.schedulers.blocking import BlockingScheduler
from apscheduler.triggers.cron import CronTrigger

from garden import light, water

scheduler = BlockingScheduler()
scheduler.add_job(water.water_all, "cron", hour=6, minute=30, id="morning-water")
scheduler.add_job(water.water_all, "cron", hour=20, id="evening-water")
scheduler.add_job(light.switch_on, CronTrigger.from_crontab("0 21 * * *", timezone="Europe/Lisbon"))
scheduler.add_job(water.fill_tank, "date", run_date="2027-01-01")


@scheduler.scheduled_job("interval", minutes=10)
def look_at_the_tank():
    pass


for name in water.beds():
    scheduler.add_job(water.water_bed, "interval", hours=2, args=[name])

scheduler.start()
