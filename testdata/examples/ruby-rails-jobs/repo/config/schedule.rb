# The tasks of the server, with whenever.
every 1.day, at: "4:30 am" do
  runner "Plant.archive_dead"
end
