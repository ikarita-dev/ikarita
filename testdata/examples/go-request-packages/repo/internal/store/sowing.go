package store

// Sow adds a sowing.
func Sow(d Driver) error {
	_, err := d.DB().Exec("INSERT INTO sowings (plant_id) VALUES (1)")
	return err
}
