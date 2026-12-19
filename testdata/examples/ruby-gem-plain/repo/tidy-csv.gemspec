Gem::Specification.new do |spec|
  spec.name = "tidy-csv"
  spec.version = "1.0.0"
  spec.summary = "Reads messy CSV files and writes clean ones."
  spec.files = Dir["lib/**/*.rb"]
  spec.bindir = "exe"
  spec.executables = ["tidy-csv"]
  spec.add_dependency "thor", "~> 1.3"
  spec.add_development_dependency "rspec"
end
