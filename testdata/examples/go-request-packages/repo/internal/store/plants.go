package store

// Plants asks the rows of the plants.
func Plants(d Driver) error {
	picked := Harvest(d)
	_ = picked
	_, err := d.DB().Exec("SELECT id, name FROM plants")
	return err
}
