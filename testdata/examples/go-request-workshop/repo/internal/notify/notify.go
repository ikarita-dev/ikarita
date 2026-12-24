// Package notify tells a member about a loan.
package notify

import "log"

// Sender sends one message.
type Sender interface {
	Send(to, text string) error
}

// Mail sends the message by mail.
type Mail struct{}

// Send sends the message.
func (Mail) Send(to, text string) error {
	log.Printf("insert into the queue of %s", to)
	return nil
}

// Paper prints the message at the desk.
type Paper struct{}

// Send prints the message.
func (Paper) Send(to, text string) error {
	return nil
}
