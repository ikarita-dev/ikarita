package store

// AddPlant asks the rows of the seeds.
func AddPlant(d Driver, at string) error {
	Sow(d)
	_, err := d.DB().Exec("INSERT INTO plants (name) VALUES (1)")
	return err
}
