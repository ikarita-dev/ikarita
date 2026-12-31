package store

// Harvest asks the rows of the harvests.
func Harvest(d Driver) error {
	_, err := d.DB().Exec("SELECT id FROM harvests")
	return err
}
