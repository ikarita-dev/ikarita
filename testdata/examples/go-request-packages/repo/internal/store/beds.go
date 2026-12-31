package store

// Bed asks the rows of the beds.
func Bed(d Driver, id string) error {
	Water(d)
	_, err := d.DB().Exec("SELECT id FROM beds JOIN plots ON plots.bed_id = beds.id")
	return err
}
