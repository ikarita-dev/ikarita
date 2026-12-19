ActiveSupport::Inflector.inflections(:en) do |inflect|
  inflect.uncountable "staff"
  inflect.acronym "API"
  inflect.plural(/^(ox)$/i, '\1en')
end
