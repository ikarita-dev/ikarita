package store

// Water asks the rows of the waterings.
func Water(d Driver) error {
	_, err := d.DB().Exec("INSERT INTO waterings (bed_id) VALUES (1)")
	return err
}
