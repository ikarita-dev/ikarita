//! Rails.

use super::{Files, SIZE, add, after, each, ends_with, others};

#[test]
fn classes_routes_and_partials_that_use_each_other_in_rails() {
    let mut files = Files::new();
    add(
        &mut files,
        "Gemfile",
        "source \"https://rubygems.org\"\ngem \"rails\", \"~> 8.0\"\n",
    );
    add(&mut files, "bin/rails", "#!/usr/bin/env ruby\n");
    add(
        &mut files,
        "config/application.rb",
        "require \"rails/all\"\nmodule Shop; class Application < Rails::Application; end; end\n",
    );
    add(
        &mut files,
        "config/routes.rb",
        format!(
            "Rails.application.routes.draw do\n{}end\n",
            each(|own| {
                let (near, far) = (after(own, 1), after(own, 2));
                format!(
                    "concern :k{own} do\n  concerns :k{near}, :k{far}\n  resources :m{own}s\nend\nresources :m{own}s, concerns: [:k{own}]\ndraw(:r{own})\n"
                )
            })
        ),
    );
    for own in 0..SIZE {
        rails_of(&mut files, own);
    }
    ends_with("rails", &files, "/m1s");
}

fn rails_of(files: &mut Files, own: usize) {
    let next = after(own, 1);
    add(
        files,
        format!("config/routes/r{own}.rb"),
        each(|other| format!("draw(:r{other})\n"))
            + &format!("get \"/r{own}\", to: \"m{own}s#index\"\n"),
    );
    let methods = each(|other| {
        let (near, far) = (after(other, 1), after(other, 2));
        let from = others(other, " || ", |field| format!("@p{field}"));
        format!(
            "  delegate :d{other}, to: :d{near}\n  delegate :e{other}, to: :m{other}\n  belongs_to :m{other}\n  scope :s{other}, -> {{ M{other}.s{far} }}\n  def h{other}\n    a = h{near}\n    b = a.h{far}\n    c = b.m{other}.h{far}\n    c.d1.e1.save\n    c\n  end\n  def g{other}\n    @p{other} = {from}\n    g{near}\n    g{far}\n  end\n"
        )
    });
    add(
        files,
        format!("app/models/m{own}.rb"),
        format!("class M{own} < M{next}\n  include K{own}\n{methods}end\n"),
    );
    add(
        files,
        format!("app/models/concerns/k{own}.rb"),
        format!(
            "module K{own}\n  include K{next}\n  include K{}\n  def z{own} = z{next}\nend\n",
            after(own, 2)
        ),
    );
    let callbacks = each(|other| {
        let (near, far) = (after(other, 1), after(other, 2));
        let from = others(other, " || ", |field| format!("@p{field}"));
        format!(
            "  before_action :b{other}\n  def b{other}\n    @p{other} = {from}\n    @q{other} = @q{near}.m{other} || @q{far}.h1 || M{other}.find(1).h{other}\n    b{near}\n    help{other}(@q{other}).save\n  end\n"
        )
    });
    add(
        files,
        format!("app/controllers/m{own}s_controller.rb"),
        format!(
            "class M{own}sController < M{next}sController\n{callbacks}  def index\n    @x = M{own}.s1\n    M{own}.new.h1\n    M{own}.new.g1\n  end\nend\n"
        ),
    );
    let helpers = each(|other| {
        let (near, far) = (after(other, 1), after(other, 2));
        format!(
            "  def help{other}(x)\n    y = help{near}(x) || help{far}(x)\n    y.m{other} || help{far}(y)\n  end\n"
        )
    });
    add(
        files,
        format!("app/helpers/m{own}s_helper.rb"),
        format!("module M{own}sHelper\n{helpers}end\n"),
    );
    let renders = each(|other| {
        format!("<%= render \"shared/e{other}\" %>\n<%= help{other}(@q{other}).m1.d2 %>\n")
    });
    add(
        files,
        format!("app/views/m{own}s/index.html.erb"),
        renders.clone(),
    );
    add(files, format!("app/views/shared/_e{own}.html.erb"), renders);
}
