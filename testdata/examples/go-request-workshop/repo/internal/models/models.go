// Package models has the tables of the kiosk.
package models

import "gorm.io/gorm"

// Booking is one booking; AutoMigrate makes its table.
type Booking struct {
	ID    uint
	Desk  Desk
	Notes []BookingNote
}

// BookingNote is a note of a booking.
type BookingNote struct {
	ID        uint
	BookingID uint
}

// Desk is a place in the workshop.
type Desk struct {
	ID uint
}

// TableName is the name of the table of the desks.
func (Desk) TableName() string { return "workbench" }

// Lamp has no table that the code proves.
type Lamp struct {
	ID uint
}

// Migrate makes the tables.
func Migrate(db *gorm.DB) error {
	return db.AutoMigrate(&Booking{}, &BookingNote{})
}
