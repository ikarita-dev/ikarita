// The way of an address in an app with Django (33m), with the local server:
// the tables by the folder that makes them, and the table between two models.

const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const { test, expect } = require('../support/test');
const { ScratchRepo } = require('../support/repo');
const { serve, stop, watch } = require('../support/serve');

test.use({ offline: false, viewport: { width: 1440, height: 900 } });

// A page that reads eight tables. Django makes the one of `Group`.
const REPORT = `"""Counts all that the garden has."""
from django.contrib.auth.models import Group
from django.http import HttpResponse

from people.models import Badge, Member
from seeds.models import Kind, Packet, Stock

from .models import Note, Plot


def report(request):
    found = Group.objects.count() + Badge.objects.count() + Member.objects.count()
    found += Kind.objects.count() + Packet.objects.count() + Stock.objects.count()
    found += Plot.objects.count() + Note.objects.count()
    return HttpResponse(found)
`;

test('the card of an address in a Django app has its tables by the folder that makes them', async ({ page }) => {
  const scratch = fs.realpathSync(fs.mkdtempSync(path.join(os.tmpdir(), 'django-')));
  const repo = ScratchRepo.ofExample(scratch, 'garden', 'python-request-django', 'garden');
  fs.writeFileSync(path.join(repo.root, 'plots/report.py'), REPORT);
  fs.appendFileSync(path.join(repo.root, 'plots/urls.py'), '\nfrom .report import report\n\nurlpatterns += [path("report/", report)]\n');
  repo.commitAll();
  const server = await serve(repo, ['open']);
  const problems = await watch(page);
  const step = (words) => page.locator('.card .way-step', { hasText: words });
  const at = async (address) => {
    await page.goto('about:blank');
    await page.goto(`${server.url}#follow=${encodeURIComponent(address)}`);
    await expect(page.locator('.card h2')).toHaveText(address.replace(/^ANY /, ''));
  };
  try {
    await at('ANY /plots/report/');
    await expect(step('It can read')).toContainText('It can read 8 tables.');
    // `plot` has a name of its own, and plots/ makes it. The first tables
    // are in the card, and the others below "more tables".
    const rows = step('It can read').locator('.way-tables li');
    for (const row of ['people/: people_badge and people_member', 'plots/: plot and plots_note', 'other tables: auth_group']) {
      await expect(rows.filter({ hasText: row })).toHaveCount(1);
    }
    await expect(rows.filter({ hasText: 'other tables' })).not.toContainText('plot');
    // The address has the method, so the name of the class is enough.
    await at('POST /plots/<int:pk>/edit/');
    await expect(step('answers it.')).toContainText('PlotEdit answers it.');
    await at('POST /plots/<int:pk>/help/');
    // The sign after the name of a table stays on the line of the name.
    await expect(step('It can write').locator('.table-word').last()).toHaveText(/\.$/);
    // No class of the code has the name of the table between the two.
    await step('It can write').getByRole('button', { name: 'plot_helpers' }).click();
    const card = page.locator('.card .table-card');
    await expect(card).toContainText('It joins people_member and plot');
    await expect(card).not.toContainText('no comment');
    expect(await problems()).toEqual([]);
  } finally {
    if (server.child.exitCode === null && server.child.signalCode === null) await stop(server);
    fs.rmSync(scratch, { recursive: true, force: true });
  }
});
