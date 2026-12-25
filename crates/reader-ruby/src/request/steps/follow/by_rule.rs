//! The calls that name a file by a rule of Rails or of a gem (33h):
//! `render @repairs` and `authorize @repair`.

use ikarita_model::Stop;

use super::super::classes::Role;
use super::{Follow, Form, Here, Out};
use crate::index::underscore;
use crate::parse::Link;
use crate::request::views::{format, in_format};

impl<'f> Follow<'f> {
    /// The calls that name a file by a rule: `render @repairs` shows
    /// `repairs/_repair`, and `authorize @repair` asks `RepairPolicy`.
    pub(super) fn special(&self, here: &Here<'_>, link: &Link, out: Out<'_>) {
        let is_policy = matches!(link.name.as_str(), "authorize" | "policy" | "policy_scope");
        if !is_policy && link.name != "render" {
            return;
        }
        let Some(argument) = &link.argument else {
            // `authorize :custom_emoji, :index?`.
            if let (true, [record, rest @ ..]) = (is_policy, link.words.as_slice()) {
                let record = self.context.rules[self.at].camel(record);
                self.policy(here, &record, rest.first(), true, out);
            }
            return;
        };
        let Some(value) = self.value(here, argument, &mut |_, _| {}) else {
            return;
        };
        let class = self.classes.get(value.path);
        let Some(decl) = class.and_then(|class| class.file.decls.first()) else {
            return;
        };
        if is_policy {
            self.policy(here, &decl.name, link.words.first(), value.sure, out);
        } else if class.is_some_and(|class| class.role == Role::Model) && value.form != Form::Class
        {
            let rules = &self.context.rules[self.at];
            let names: Vec<String> = decl.name.split("::").map(underscore).collect();
            let last = names.last().map_or("", String::as_str);
            let above = &names[..names.len().saturating_sub(1)];
            let mut folder = above.to_vec();
            folder.push(rules.plural(last));
            let view = format!("{}/_{last}", folder.join("/"));
            // A page of `admin/` looks in `admin/` first.
            let own = self.pages.views.label(here.path);
            let mut above = own.split('/').rev().skip(2).collect::<Vec<_>>();
            above.reverse();
            let near = format!("{}/{view}", above.join("/"));
            let near = if here.view && !above.is_empty() {
                self.pages.views.named(&near)
            } else {
                &[]
            };
            let views = if near.is_empty() {
                self.pages.views.named(&view)
            } else {
                near
            };
            let views = if here.view {
                in_format(views, format(here.path))
            } else {
                views.to_vec()
            };
            for path in views {
                out(Stop::file(path), value.sure);
            }
        }
    }

    /// The policy of a record, and its method for the action.
    pub(super) fn policy(
        &self,
        here: &Here<'_>,
        record: &str,
        query: Option<&String>,
        sure: bool,
        out: Out<'_>,
    ) {
        let Some(path) = self.classes.exact(&format!("{record}Policy")) else {
            return;
        };
        out(Stop::member(path, ""), sure);
        let query = query.cloned();
        let query = query.unwrap_or_else(|| format!("{}?", here.member.name));
        if let Some((owner, _)) = self.classes.method(path, &query) {
            out(Stop::member(owner, &query), sure);
        }
    }
}
