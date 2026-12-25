---
type: Part
title: "templates app/views/layouts"
description: "Templates: files `2 .erb`."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [Rails app `.`](../../../@root.md) › [folder `app`](../../app.md) › [templates `app/views`](../views.md) › templates `app/views/layouts`

# templates `app/views/layouts`

- Kind: templates
- Code: [`app/views/layouts/`](../../../../../../app/views/layouts/)

## What it does

- Files: `2 .erb`

## Entry points and pages

None.

## Uses

- [browser code `app/javascript`](../javascript.md) · exact · loads `application.js` · [`app/views/layouts/application.html.erb:10`](../../../../../../app/views/layouts/application.html.erb#L10)
- [static folder `app/assets`](../assets.md) · exact · loads `stylesheets/application.css` · [`app/views/layouts/application.html.erb:9`](../../../../../../app/views/layouts/application.html.erb#L9)
- [static folder `public`](../../public.md) · exact · loads `icon.svg` · [`app/views/layouts/application.html.erb:8`](../../../../../../app/views/layouts/application.html.erb#L8)
- [templates `app/views/shared`](shared.md) · exact · includes `shared/_navigation.html.erb` · [`app/views/layouts/application.html.erb:13`](../../../../../../app/views/layouts/application.html.erb#L13)

## Used by

- [templates `app/views/bikes`](bikes.md) · exact · includes `layouts/application.html.erb` · [`app/views/bikes/edit.html.erb`](../../../../../../app/views/bikes/edit.html.erb)
- [templates `app/views/customers`](customers.md) · exact · includes `layouts/application.html.erb` · [`app/views/customers/edit.html.erb`](../../../../../../app/views/customers/edit.html.erb)
- [templates `app/views/invoice_mailer`](invoice_mailer.md) · exact · includes `layouts/mailer.html.erb` · [`app/views/invoice_mailer/issued.html.erb`](../../../../../../app/views/invoice_mailer/issued.html.erb)
- [templates `app/views/invoices`](invoices.md) · exact · includes `layouts/application.html.erb` · [`app/views/invoices/index.html.erb`](../../../../../../app/views/invoices/index.html.erb)
- [templates `app/views/parts`](parts.md) · exact · includes `layouts/application.html.erb` · [`app/views/parts/edit.html.erb`](../../../../../../app/views/parts/edit.html.erb)
- [templates `app/views/repair_mailer`](repair_mailer.md) · exact · includes `layouts/mailer.html.erb` · [`app/views/repair_mailer/ready.html.erb`](../../../../../../app/views/repair_mailer/ready.html.erb)
- [templates `app/views/repairs`](repairs.md) · exact · includes `layouts/application.html.erb` · [`app/views/repairs/edit.html.erb`](../../../../../../app/views/repairs/edit.html.erb)
- [templates `app/views/sessions`](sessions.md) · exact · includes `layouts/application.html.erb` · [`app/views/sessions/new.html.erb`](../../../../../../app/views/sessions/new.html.erb)

Indirect: 2 more parts, through the parts above.

## Addresses to check

- `application.html.erb`: More than 16 routes
- `mailer.html.erb`: `/repairs/:id/finish`, `/repairs/:repair_id/invoice`

## Neighbours

This part has too many neighbours for a picture on this page. Run `ikarita open` to see them in the interactive page.
